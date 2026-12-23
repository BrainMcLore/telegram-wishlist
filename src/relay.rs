//! Talks to several public Nostr relays at once, so one of them being down does not matter.

use crate::group::KIND;
use serde_json::{json, Value};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{future_to_promise, JsFuture};
use web_sys::{MessageEvent, WebSocket};

/// Keep in step with connect-src in web/index.html.
const RELAYS: [&str; 5] = ["wss://relay.damus.io", "wss://nos.lol", "wss://relay.primal.net", "wss://nostr.mom", "wss://offchain.pub"];
const TIMEOUT: i32 = 5_000;

#[derive(Default)]
pub struct Reply {
    pub events: Vec<Value>,
    /// Relays that answered the question.
    pub answered: usize,
    /// Relays that saved our record.
    pub saved: usize,
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let crypto = web_sys::window().and_then(|w| w.crypto().ok()).expect("no secure random source");
    crypto.get_random_values_with_u8_array(&mut bytes).expect("no secure random source");
    bytes
}

async fn ask(url: &str, topic: &str, event: Option<Value>, reply: Rc<RefCell<Reply>>) {
    let Ok(socket) = WebSocket::new(url) else { return };
    let mut finish = None;
    let finished = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, TIMEOUT);
        }
        finish = Some(resolve);
    });
    let Some(finish) = finish else { return };
    let done = move || drop(finish.call0(&JsValue::NULL));

    let ask = json!(["REQ", "w", { "kinds": [KIND], "#d": [topic], "limit": 200 }]).to_string();
    let publish = event.map(|e| json!(["EVENT", e]).to_string());
    // (answer complete, record confirmed)
    let mut state = (false, publish.is_none());
    let s = socket.clone();
    let onopen = Closure::<dyn FnMut()>::new(move || {
        for text in publish.iter().chain([&ask]) {
            let _ = s.send_with_str(text);
        }
    });
    let end = done.clone();
    let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
        let Some(mut m) = e.data().as_string().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
        match m[0].as_str() {
            Some("EVENT") => reply.borrow_mut().events.push(m[2].take()),
            Some("EOSE") => {
                reply.borrow_mut().answered += 1;
                state.0 = true;
            }
            Some("CLOSED") => state.0 = true,
            Some("OK") => {
                reply.borrow_mut().saved += (m[2] == true) as usize;
                state.1 = true;
            }
            _ => {}
        }
        if state == (true, true) {
            end();
        }
    });
    let onclose = Closure::<dyn FnMut()>::new(done);
    socket.set_onopen(Some(onopen.as_ref().unchecked_ref()));
    socket.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    socket.set_onclose(Some(onclose.as_ref().unchecked_ref()));
    let _ = JsFuture::from(finished).await;
    socket.set_onopen(None);
    socket.set_onmessage(None);
    socket.set_onclose(None);
    let _ = socket.close();
}

/// Saves our record, if there is one, and reads everybody's.
pub async fn exchange(topic: String, event: Option<Value>) -> Reply {
    let reply = Rc::new(RefCell::new(Reply::default()));
    let all = js_sys::Array::new();
    for url in RELAYS {
        let (topic, event, reply) = (topic.clone(), event.clone(), reply.clone());
        all.push(&future_to_promise(async move {
            ask(url, &topic, event, reply).await;
            Ok(JsValue::UNDEFINED)
        }));
    }
    let _ = JsFuture::from(js_sys::Promise::all(&all)).await;
    reply.take()
}
