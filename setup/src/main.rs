//! One-time bot setup. The token is read from WISHLIST_BOT_TOKEN and is never stored or printed.

use serde_json::{json, Value};

const APP: &str = "https://brainmclore.github.io/telegram-wishlist/";

const TEXTS: [(&str, &str, &str); 3] = [
    ("", "Wishlist with prices, right in Telegram", "Keep the things you want in one place. Paste a product link and the price appears by itself. Tap the button below to open your wishlist."),
    ("ru", "Вишлист с ценами прямо в Telegram", "Всё, что хочется, в одном месте. Вставь ссылку на товар, и цена появится сама. Нажми кнопку внизу, чтобы открыть вишлист."),
    ("uk", "Вішліст із цінами просто в Telegram", "Усе, що хочеться, в одному місці. Встав посилання на товар, і ціна з'явиться сама. Натисни кнопку внизу, щоб відкрити вішліст."),
];

fn call(token: &str, method: &str, body: Value) -> Result<Value, String> {
    let reply = ureq::post(&format!("https://api.telegram.org/bot{token}/{method}")).send_json(body);
    let reply = match reply {
        Ok(r) | Err(ureq::Error::Status(_, r)) => r.into_json::<Value>().map_err(|_| format!("{method}: unreadable reply"))?,
        // The full error contains the URL, and the URL contains the token.
        Err(ureq::Error::Transport(e)) => return Err(format!("{method}: network error ({:?})", e.kind())),
    };
    if reply["ok"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(format!("{method}: {}", reply["description"].as_str().unwrap_or("unknown error")))
    }
}

fn run() -> Result<(), String> {
    let token = std::env::var("WISHLIST_BOT_TOKEN").map_err(|_| "Set WISHLIST_BOT_TOKEN to the token from @BotFather first.")?;
    let token = token.trim();
    let app = std::env::args().nth(1).unwrap_or_else(|| APP.into());
    if !app.starts_with("https://") {
        return Err("The app address must start with https://".into());
    }
    let me = call(token, "getMe", json!({}))?;
    let bot = me["username"].as_str().unwrap_or_default();
    // The app needs the bot name to build invites that open inside Telegram.
    let app = format!("{app}?bot={bot}");
    let button = json!({ "type": "web_app", "text": "Wishlist", "web_app": { "url": app } });
    call(token, "setChatMenuButton", json!({ "menu_button": button }))?;
    for (lang, short, long) in TEXTS {
        call(token, "setMyShortDescription", json!({ "short_description": short, "language_code": lang }))?;
        call(token, "setMyDescription", json!({ "description": long, "language_code": lang }))?;
    }
    println!("Done. Open https://t.me/{bot} and press the button next to the message field.");
    println!("For group invites: @BotFather > /mybots > @{bot} > Bot Settings > Configure Mini App > Enable, address:\n{app}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
