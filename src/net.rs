use crate::page::{self, Page};
use crate::search::{self, Offer};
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

/// Google Shopping through Serper, needs a key.
pub async fn google(query: &str, country: &Country, key: &str) -> Result<Vec<Offer>, Fail> {
    let body = json!({ "q": query, "gl": country.code.to_lowercase(), "hl": country.language, "num": 20 });
    let headers = [("X-API-KEY", key), ("Content-Type", "application/json")];
    let text = send("https://google.serper.dev/shopping", &headers, Some(body.to_string())).await?;
    search::serper(&text, country.currency).ok_or(Fail::Network)
}

/// IKEA has no shop in Ukraine.
pub fn has_ikea(country: &Country) -> bool {
    country.code != "UA"
}

pub async fn ikea(query: &str, country: &Country) -> Result<Vec<Offer>, Fail> {
    let place = country.code.to_lowercase();
    let url = format!("https://sik.search.blue.cdtapps.com/{place}/{place}/search-result-page?size=12&types=PRODUCT&q={}", crate::shops::encode(query));
    search::ikea(&send(&url, &[], None).await?, query).ok_or(Fail::Network)
}

pub async fn steam(query: &str, country: &Country) -> Result<Vec<Offer>, Fail> {
    let url = format!("https://r.jina.ai/https://store.steampowered.com/api/storesearch/?term={}&cc={}&l=english", crate::shops::encode(query), country.code.to_lowercase());
    search::steam(&send(&url, &[("X-Return-Format", "text")], None).await?, query).ok_or(Fail::Network)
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
