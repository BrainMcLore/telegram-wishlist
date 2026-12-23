//! Telegram Mini App for wishlists. Runs entirely in the client:
//! lists live in Telegram CloudStorage, the page itself is static.

pub mod group;
pub mod i18n;
pub mod item;
pub mod money;
pub mod page;
pub mod search;
pub mod share;
pub mod shops;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod net;
#[cfg(target_arch = "wasm32")]
mod photo;
#[cfg(target_arch = "wasm32")]
mod relay;
#[cfg(target_arch = "wasm32")]
mod tg;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    yew::Renderer::<app::App>::new().render();
}
