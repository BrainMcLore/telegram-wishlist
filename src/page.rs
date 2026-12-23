//! Finds the product name, price and picture in a shop page.

use crate::item::safe_url;
use crate::money::parse_price;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub title: String,
    pub image: String,
    pub price: Option<f64>,
    pub currency: Option<String>,
}

pub fn parse(html: &str) -> Page {
    let mut page = Page::default();
    for json in scripts(html) {
        if let Ok(v) = serde_json::from_str::<Value>(json.trim()) {
            product(&v, &mut page);
        }
    }
    let metas: Vec<_> = tags(html).collect();
    let meta = |names: &[&str]| {
        names.iter().find_map(|n| {
            metas.iter().find_map(|t| {
                let key = attr(t, "property").or_else(|| attr(t, "name")).or_else(|| attr(t, "itemprop"))?;
                (key == *n).then(|| attr(t, "content")).flatten().filter(|c| !c.trim().is_empty())
            })
        })
    };
    if page.title.is_empty() {
        page.title = meta(&["og:title", "twitter:title"]).or_else(|| title(html)).unwrap_or_default().trim().into();
    }
    if page.image.is_empty() {
        page.image = safe_url(&meta(&["og:image:secure_url", "og:image", "twitter:image"]).unwrap_or_default(), 600);
    }
    if page.price.is_none() {
        let text = meta(&["product:sale_price:amount", "product:price:amount", "og:price:amount", "price"]);
        if let Some((price, currency)) = text.as_deref().and_then(parse_price) {
            page.price = Some(price);
            page.currency = meta(&["product:sale_price:currency", "product:price:currency", "og:price:currency", "priceCurrency"])
                .or(currency.map(Into::into));
        }
    }
    // A "you are a robot" page is not a product.
    let low = page.title.to_lowercase();
    let refused = ["access denied", "just a moment", "attention required", "captcha", "forbidden", "robot"];
    if page.price.is_none() && refused.iter().any(|r| low.contains(r)) {
        return Page::default();
    }
    page.currency = page.currency.map(|c| c.trim().to_uppercase()).filter(|c| c.len() == 3);
    page
}

/// Contents of every JSON-LD block.
fn scripts(html: &str) -> impl Iterator<Item = &str> {
    html.split("<script").skip(1).filter_map(|s| {
        let (head, body) = s.split_once('>')?;
        head.contains("application/ld+json").then(|| body.split("</script").next()).flatten()
    })
}

/// Tags that can carry `content`: `<meta>` and microdata elements.
fn tags(html: &str) -> impl Iterator<Item = &str> {
    html.split('<').skip(1).filter_map(|s| {
        let tag = s.split('>').next()?;
        (tag.contains("content=") && (tag.starts_with("meta") || tag.contains("itemprop="))).then_some(tag)
    })
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(i) = rest.find(name) {
        let boundary = rest[..i].ends_with(char::is_whitespace);
        let after = &rest[i + name.len()..];
        if let (true, Some(value)) = (boundary, after.strip_prefix('=')) {
            let quote = value.chars().next()?;
            let value = match quote {
                '"' | '\'' => value[1..].split(quote).next()?,
                _ => value.split_whitespace().next()?,
            };
            return Some(unescape(value));
        }
        rest = after;
    }
    None
}

fn title(html: &str) -> Option<String> {
    let after = html.split("<title").nth(1)?.split_once('>')?.1;
    Some(unescape(after.split("</title").next()?))
}

fn unescape(s: &str) -> String {
    [("&quot;", "\""), ("&#39;", "'"), ("&#x27;", "'"), ("&apos;", "'"), ("&nbsp;", " "), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")]
        .iter()
        .fold(s.to_string(), |s, (from, to)| s.replace(from, to))
}

/// "https://shop.fr/Casque-audio-Sony/a168" -> "Casque audio Sony", for shops that do not let us read the page.
pub fn title_from_url(url: &str) -> Option<String> {
    let path = url.split_once("://")?.1.split(['?', '#']).next()?;
    let words = |s: &str| -> Vec<String> {
        let s = s.trim_end_matches(".html").trim_end_matches(".htm");
        s.split(['-', '_', '+']).filter(|w| !w.is_empty() && !w.contains('%')).map(Into::into).collect()
    };
    let best = path.split('/').skip(1).map(words).max_by_key(|w| w.len()).filter(|w| w.len() > 1)?;
    let text = best.join(" ");
    let mut chars = text.chars();
    Some(chars.next()?.to_uppercase().chain(chars).collect())
}

fn is_product(v: &Value) -> bool {
    let named = |t: &Value| t.as_str().is_some_and(|t| t.ends_with("Product") || t.ends_with("ProductGroup"));
    match &v["@type"] {
        Value::Array(types) => types.iter().any(named),
        t => named(t),
    }
}

/// Walks the JSON-LD tree. The first product with a price wins.
fn product(v: &Value, page: &mut Page) {
    if page.price.is_some() {
        return;
    }
    match v {
        Value::Array(list) => list.iter().for_each(|v| product(v, page)),
        Value::Object(map) => {
            if is_product(v) {
                if page.title.is_empty() {
                    page.title = unescape(v["name"].as_str().unwrap_or_default());
                }
                if page.image.is_empty() {
                    page.image = safe_url(first_text(&v["image"]).unwrap_or_default(), 600);
                }
                if let Some((price, currency)) = offer(&v["offers"]) {
                    page.price = Some(price);
                    page.currency = currency;
                    return;
                }
            }
            map.values().for_each(|v| product(v, page));
        }
        _ => {}
    }
}

fn first_text(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => Some(s),
        Value::Array(list) => list.iter().find_map(first_text),
        Value::Object(_) => first_text(&v["url"]).or_else(|| first_text(&v["contentUrl"])),
        _ => None,
    }
}

fn offer(v: &Value) -> Option<(f64, Option<String>)> {
    if let Value::Array(list) = v {
        return list.iter().find_map(offer);
    }
    let amount = |v: &Value| match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => parse_price(s).map(|p| p.0),
        _ => None,
    };
    let currency = |v: &Value| v["priceCurrency"].as_str().map(Into::into);
    let own = amount(&v["price"]).or_else(|| amount(&v["lowPrice"])).filter(|p| *p > 0.0);
    if let Some(price) = own {
        return Some((price, currency(v)));
    }
    let spec = match &v["priceSpecification"] {
        Value::Array(list) => list.first()?,
        s => s,
    };
    match amount(&spec["price"]) {
        Some(price) if price > 0.0 => Some((price, currency(spec).or_else(|| currency(v)))),
        _ => v.get("offers").and_then(offer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_product_in_graph() {
        let p = parse(r#"<title>x</title><script type="application/ld+json">{"@graph":[{"@type":"WebSite","name":"Shop"},
            {"@type":["Product"],"name":"Lampa &amp; stół","image":[{"url":"https://s.pl/a.jpg"}],
             "offers":{"@type":"AggregateOffer","lowPrice":"1299,90","priceCurrency":"PLN"}}]}</script>"#);
        assert_eq!(p, Page { title: "Lampa & stół".into(), image: "https://s.pl/a.jpg".into(), price: Some(1299.9), currency: Some("PLN".into()) });
    }

    #[test]
    fn meta_tags_and_broken_json() {
        let p = parse(r#"<script type="application/ld+json">{oops</script><meta content='Casque' property='og:title'>
            <meta property="og:image" content="https://f.fr/i.png"><meta property="product:price:amount" content="249,99">
            <meta property="product:price:currency" content="eur">"#);
        assert_eq!((p.title.as_str(), p.price, p.currency.as_deref()), ("Casque", Some(249.99), Some("EUR")));
    }

    #[test]
    fn name_from_link() {
        let name = |u| title_from_url(u);
        assert_eq!(name("https://www.fnac.com/Casque-Sony-Noir/a16864769/w-4").as_deref(), Some("Casque Sony Noir"));
        assert_eq!(name("https://www.darty.com/nav/achat/casque_arceau/sony_wh1000xm5l_ce7.html?x=1-2-3-4").as_deref(), Some("Sony wh1000xm5l ce7"));
        assert_eq!(name("https://www.boulanger.com/ref/1178789"), None);
    }

    #[test]
    fn microdata() {
        let p = parse(r#"<title>Hades</title><meta itemprop="priceCurrency" content="EUR"><meta itemprop="price" content="24,50">"#);
        assert_eq!((p.title.as_str(), p.price, p.currency.as_deref()), ("Hades", Some(24.5), Some("EUR")));
    }

    #[test]
    fn nested_price_specification() {
        let p = parse(r#"<script type="application/ld+json">[{"@type":"Product","name":"A","offers":[{"priceSpecification":[{"price":10,"priceCurrency":"EUR"}]}]}]</script>"#);
        assert_eq!((p.price, p.currency.as_deref()), (Some(10.0), Some("EUR")));
    }

    #[test]
    fn page_without_price() {
        assert_eq!(parse("<title>Access denied</title>"), Page::default());
        assert_eq!(parse("<title>Sofa</title>").title, "Sofa");
        assert_eq!(parse(""), Page::default());
    }
}
