use crate::money::parse_price;
use crate::page::{self, Page};
use crate::shops::Country;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, Response};

#[derive(Clone, Copy, PartialEq)]
pub enum Fail {
    Network,
    Key,
}

#[derive(Clone, PartialEq)]
pub struct Offer {
    pub title: String,
    pub shop: String,
    pub url: String,
    pub image: String,
    pub price: f64,
    pub currency: String,
}

async fn send(url: &str, headers: &[(&str, &str)], body: Option<String>) -> Result<String, Fail> {
    let go = async {
        let init = RequestInit::new();
        if let Some(b) = body {
            init.set_method("POST");
            init.set_body(&b.into());
        }
        let request = Request::new_with_str_and_init(url, &init)?;
        for (k, v) in headers {
            request.headers().set(k, v)?;
        }
        let window = web_sys::window().ok_or(JsValue::NULL)?;
        let reply: Response = JsFuture::from(window.fetch_with_request(&request)).await?.dyn_into()?;
        let status = reply.status();
        let text = JsFuture::from(reply.text()?).await?.as_string().unwrap_or_default();
        Ok::<_, JsValue>((status, text))
    };
    match go.await {
        Ok((200..=299, text)) => Ok(text),
        Ok((400 | 401 | 402 | 403, _)) => Err(Fail::Key),
        _ => Err(Fail::Network),
    }
}

/// Browsers cannot read other sites directly, so Jina Reader fetches the page.
pub async fn page(url: &str) -> Result<Page, Fail> {
    let url = url.split('#').next().unwrap_or(url);
    let html = send(&format!("https://r.jina.ai/{url}"), &[("X-Return-Format", "html")], None).await;
    html.map(|h| page::parse(&h)).map_err(|_| Fail::Network)
}

/// Google Shopping through Serper, with the user's own key.
pub async fn offers(query: &str, country: &Country, key: &str) -> Result<Vec<Offer>, Fail> {
    let body = json!({ "q": query, "gl": country.code.to_lowercase(), "hl": country.language, "num": 20 });
    let headers = [("X-API-KEY", key), ("Content-Type", "application/json")];
    let text = send("https://google.serper.dev/shopping", &headers, Some(body.to_string())).await?;
    let reply: Value = serde_json::from_str(&text).map_err(|_| Fail::Network)?;
    let field = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let list = reply["shopping"].as_array().cloned().unwrap_or_default();
    Ok(list
        .iter()
        .filter_map(|v| {
            let (price, currency) = parse_price(v["price"].as_str()?)?;
            Some(Offer {
                title: field(v, "title"),
                shop: field(v, "source"),
                url: crate::item::safe_url(&field(v, "link"), 1200),
                image: crate::item::safe_url(&field(v, "imageUrl"), 600),
                price,
                currency: currency.unwrap_or(country.currency).into(),
            })
        })
        .collect())
}

/// Units per one euro.
pub async fn rates() -> BTreeMap<String, f64> {
    let url = format!("https://api.frankfurter.dev/v2/rates?base=EUR&quotes={}", crate::money::CURRENCIES[1..].join(","));
    let text = send(&url, &[], None).await.unwrap_or_default();
    let reply: Vec<Value> = serde_json::from_str(&text).unwrap_or_default();
    reply.iter().filter_map(|r| Some((r["quote"].as_str()?.to_string(), r["rate"].as_f64()?))).collect()
}

pub async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = JsFuture::from(promise).await;
}
