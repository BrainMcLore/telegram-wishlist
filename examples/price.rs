//! Shows what the app reads from a saved shop page: `cargo run --example price page.html`
fn main() {
    for path in std::env::args().skip(1) {
        let html = std::fs::read(&path).unwrap_or_default();
        println!("{path}: {:?}", telegram_wishlist::page::parse(&String::from_utf8_lossy(&html)));
    }
}
