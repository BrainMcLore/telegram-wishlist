//! Telegram.WebApp bridge. Outside Telegram the list is kept in localStorage.

use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

fn get(o: &JsValue, key: &str) -> JsValue {
    Reflect::get(o, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

fn webapp() -> JsValue {
    let window: JsValue = web_sys::window().unwrap().into();
    get(&get(&window, "Telegram"), "WebApp")
}

/// True inside a real Telegram client.
pub fn inside() -> bool {
    get(&webapp(), "initData").as_string().is_some_and(|d| !d.is_empty())
}

fn call(o: &JsValue, method: &str, args: &[JsValue]) -> JsValue {
    match get(o, method).dyn_into::<Function>() {
        Ok(f) => f.apply(o, &args.iter().collect::<Array>()).unwrap_or(JsValue::UNDEFINED),
        Err(_) => JsValue::UNDEFINED,
    }
}

pub fn ready() {
    if inside() {
        call(&webapp(), "ready", &[]);
        call(&webapp(), "expand", &[]);
    }
}

fn user(field: &str) -> Option<String> {
    get(&get(&get(&webapp(), "initDataUnsafe"), "user"), field).as_string()
}

pub fn first_name() -> String {
    user("first_name").unwrap_or_default()
}

pub fn language() -> String {
    user("language_code")
        .or_else(|| web_sys::window()?.navigator().language())
        .unwrap_or_default()
}

/// The part after `?startapp=` in a link to the bot.
pub fn start_param() -> String {
    get(&get(&webapp(), "initDataUnsafe"), "start_param").as_string().unwrap_or_default()
}

pub fn tap() {
    if inside() {
        call(&get(&webapp(), "HapticFeedback"), "impactOccurred", &["light".into()]);
    }
}

pub fn open(url: &str) {
    if inside() {
        let method = if url.starts_with("https://t.me/") { "openTelegramLink" } else { "openLink" };
        call(&webapp(), method, &[url.into()]);
    } else if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target_and_features(url, "_blank", "noopener");
    }
}

/// CloudStorage methods take a `(error, result)` callback last.
async fn cloud(method: &str, args: &[JsValue]) -> Result<JsValue, ()> {
    let storage = get(&webapp(), "CloudStorage");
    let promise = Promise::new(&mut |resolve, reject| {
        let fail = reject.clone();
        let done = Closure::once_into_js(move |error: JsValue, value: JsValue| {
            let _ = if error.is_falsy() { resolve.call1(&JsValue::NULL, &value) } else { reject.call1(&JsValue::NULL, &error) };
        });
        let mut args = args.to_vec();
        args.push(done);
        let sent = get(&storage, method).dyn_into::<Function>().and_then(|f| f.apply(&storage, &args.iter().collect::<Array>()));
        if let Err(e) = sent {
            let _ = fail.call1(&JsValue::NULL, &e); // Telegram is too old
        }
    });
    JsFuture::from(promise).await.map_err(|_| ())
}

fn local() -> Result<web_sys::Storage, ()> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten()).ok_or(())
}

pub async fn load() -> Result<Vec<(String, String)>, ()> {
    if !inside() {
        let s = local()?;
        let keys = (0..s.length().unwrap_or(0)).filter_map(|i| s.key(i).ok().flatten());
        return Ok(keys.filter_map(|k| { let v = s.get_item(&k).ok().flatten()?; Some((k, v)) }).collect());
    }
    let keys: Array = cloud("getKeys", &[]).await?.dyn_into().map_err(|_| ())?;
    if keys.length() == 0 {
        return Ok(Vec::new());
    }
    let values: Object = cloud("getItems", &[keys.into()]).await?.dyn_into().map_err(|_| ())?;
    let pair = |p: JsValue| { let p = Array::from(&p); Some((p.get(0).as_string()?, p.get(1).as_string()?)) };
    Ok(Object::entries(&values).iter().filter_map(pair).collect())
}

pub async fn set(key: String, value: String) -> Result<(), ()> {
    if inside() {
        cloud("setItem", &[key.into(), value.into()]).await.map(drop)
    } else {
        local()?.set_item(&key, &value).map_err(drop)
    }
}

pub async fn remove(key: String) -> Result<(), ()> {
    if inside() {
        cloud("removeItem", &[key.into()]).await.map(drop)
    } else {
        local()?.remove_item(&key).map_err(drop)
    }
}
