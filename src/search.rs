//! Reads search answers of shops into one list.

use crate::item::safe_url;
use crate::money::parse_price;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub title: String,
    pub shop: String,
    pub url: String,
    pub image: String,
    pub price: f64,
    pub currency: String,
}

/// Keys of serper.dev, so that one can be pasted right into the search field.
pub fn is_key(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Shops answer with "similar" goods when they have nothing: at least half of the words must match.
fn relevant(query: &str, text: &str) -> bool {
    let stem = |w: &str| w.to_lowercase().chars().take(4).collect::<String>();
    let words = |s: &str| s.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 1).map(stem).collect::<Vec<_>>();
    let (wanted, has) = (words(query), words(text));
    let found = wanted.iter().filter(|w| has.contains(w)).count();
    found > 0 && found * 2 >= wanted.len()
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().trim().to_string()
}

/// Google Shopping through Serper.
pub fn serper(json: &str, currency: &str) -> Option<Vec<Offer>> {
    let reply: Value = serde_json::from_str(json).ok()?;
    let offer = |v: &Value| {
        let (price, found) = parse_price(v["price"].as_str()?)?;
        Some(Offer {
            title: text(&v["title"]),
            shop: text(&v["source"]),
            url: safe_url(&text(&v["link"]), 1200),
            image: safe_url(&text(&v["imageUrl"]), 600),
            price,
            currency: found.unwrap_or(currency).into(),
        })
    };
    Some(reply["shopping"].as_array().map(|l| l.iter().filter_map(offer).collect()).unwrap_or_default())
}

pub fn ikea(json: &str, query: &str) -> Option<Vec<Offer>> {
    let reply: Value = serde_json::from_str(json).ok()?;
    let items = reply["searchResultPage"]["products"]["main"]["items"].as_array()?;
    let offer = |v: &Value| {
        let p = &v["product"];
        let parts = [text(&p["name"]), text(&p["typeName"]), text(&p["colors"][0]["name"]), text(&p["itemMeasureReferenceText"])];
        let title = parts.iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" ");
        relevant(query, &format!("{title} ikea")).then_some(())?;
        Some(Offer {
            title,
            shop: "IKEA".into(),
            url: safe_url(p["pipUrl"].as_str()?, 1200),
            image: safe_url(&text(&p["mainImageUrl"]), 600),
            price: p["salesPrice"]["numeral"].as_f64()?,
            currency: text(&p["salesPrice"]["currencyCode"]),
        })
    };
    Some(items.iter().filter_map(offer).take(6).collect())
}

pub fn steam(json: &str, query: &str) -> Option<Vec<Offer>> {
    let reply: Value = serde_json::from_str(json).ok()?;
    let offer = |v: &Value| {
        let title = text(&v["name"]);
        relevant(query, &format!("{title} steam")).then_some(())?;
        Some(Offer {
            title,
            shop: "Steam".into(),
            url: format!("https://store.steampowered.com/app/{}/", v["id"].as_u64()?),
            image: safe_url(&text(&v["tiny_image"]), 600),
            price: v["price"]["final"].as_f64()? / 100.0,
            currency: text(&v["price"]["currency"]),
        })
    };
    Some(reply["items"].as_array()?.iter().filter_map(offer).take(6).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_what_was_asked_for() {
        assert!(relevant("półka biała", "LACK Półka ścienna biały 30x190 cm"));
        assert!(relevant("hades", "Hades II"));
        assert!(!relevant("sony wh-1000xm5", "SÖDERHAMN Sofa modułowa, 3-osobowa"));
        assert!(!relevant("!", "Hades"));
    }

    #[test]
    fn reads_every_shop() {
        let i = r#"{"searchResultPage":{"products":{"main":{"items":[{"product":{"name":"LACK","typeName":"Stolik","itemMeasureReferenceText":"55x55 cm","colors":[{"name":"biały"}],"pipUrl":"https://www.ikea.com/pl/pl/p/1/","mainImageUrl":"https://www.ikea.com/1.jpg","salesPrice":{"currencyCode":"PLN","numeral":39.99}}},{"banner":1}]}}}}"#;
        let o = ikea(i, "lack stolik").unwrap();
        assert_eq!((o.len(), o[0].title.as_str(), o[0].price, o[0].currency.as_str()), (1, "LACK Stolik biały 55x55 cm", 39.99, "PLN"));
        let s = r#"{"total":2,"items":[{"name":"Hades","id":1145360,"price":{"currency":"PLN","final":2874},"tiny_image":"https://s.com/a.jpg"},{"name":"Hades Free","id":2}]}"#;
        let o = steam(s, "hades").unwrap();
        assert_eq!((o.len(), o[0].price, o[0].url.as_str()), (1, 28.74, "https://store.steampowered.com/app/1145360/"));
        let g = r#"{"shopping":[{"title":"Sony","source":"x-kom","link":"javascript:alert(1)","price":"1 299,00 zł"},{"title":"no price"}]}"#;
        let o = serper(g, "PLN").unwrap();
        assert_eq!((o.len(), o[0].price, o[0].url.as_str()), (1, 1299.0, ""));
        assert!(ikea("<html>", "a").is_none() && steam("", "a").is_none() && serper("{}", "PLN").unwrap().is_empty());
    }

    #[test]
    fn recognises_a_key() {
        assert!(is_key(&"a1".repeat(20)) && !is_key("sony") && !is_key(&"zz".repeat(20)));
    }
}
