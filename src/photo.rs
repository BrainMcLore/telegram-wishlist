//! Shrinks the user's photo to a thumbnail small enough for Telegram cloud storage.

use crate::item::MAX_PHOTO;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, File, HtmlCanvasElement, ImageBitmap};

pub async fn shrink(file: File) -> Option<String> {
    try_shrink(file).await.ok().flatten()
}

async fn try_shrink(file: File) -> Result<Option<String>, JsValue> {
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let bitmap: ImageBitmap = JsFuture::from(window.create_image_bitmap_with_blob(&file)?).await?.dyn_into()?;
    let (w, h) = (bitmap.width() as f64, bitmap.height() as f64);
    let canvas: HtmlCanvasElement = window.document().ok_or(JsValue::NULL)?.create_element("canvas")?.dyn_into()?;
    let context: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or(JsValue::NULL)?.dyn_into()?;
    for (side, quality) in [(240.0, 0.7), (200.0, 0.6), (160.0, 0.5), (120.0, 0.4)] {
        let scale = f64::min(side / w.max(h), 1.0);
        let (w, h) = ((w * scale).round().max(1.0), (h * scale).round().max(1.0));
        canvas.set_width(w as u32);
        canvas.set_height(h as u32);
        // JPEG has no transparency.
        context.set_fill_style_str("#fff");
        context.fill_rect(0.0, 0.0, w, h);
        context.draw_image_with_image_bitmap_and_dw_and_dh(&bitmap, 0.0, 0.0, w, h)?;
        let url = canvas.to_data_url_with_type_and_encoder_options("image/jpeg", &quality.into())?;
        if url.len() <= MAX_PHOTO {
            return Ok(Some(url));
        }
    }
    Ok(None)
}
