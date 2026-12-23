//! One-time bot setup. The token is asked for on screen (or read from WISHLIST_BOT_TOKEN),
//! goes only to api.telegram.org, and is never stored or printed.

use serde_json::{json, Value};

const APP: &str = "https://brainmclore.github.io/telegram-wishlist/";

const TEXTS: [(&str, &str, &str); 3] = [
    ("", "Wishlist with prices, right in Telegram", "Keep the things you want in one place. Paste a product link and the price appears by itself. Tap the button below to open your wishlist."),
    ("ru", "Вишлист с ценами прямо в Telegram", "Всё, что хочется, в одном месте. Вставь ссылку на товар, и цена появится сама. Нажми кнопку внизу, чтобы открыть вишлист."),
    ("uk", "Вішліст із цінами просто в Telegram", "Усе, що хочеться, в одному місці. Встав посилання на товар, і ціна з'явиться сама. Натисни кнопку внизу, щоб відкрити вішліст."),
];

const LOGO: &[u8] = include_bytes!("../logo.jpg");

fn post(token: &str, method: &str) -> ureq::Request {
    ureq::post(&format!("https://api.telegram.org/bot{token}/{method}")).timeout(std::time::Duration::from_secs(30))
}

fn call(token: &str, method: &str, body: Value) -> Result<Value, String> {
    read(method, post(token, method).send_json(body))
}

fn set_photo(token: &str) -> Result<Value, String> {
    let edge = "wishlist-logo-7f3a91c2";
    let photo = json!({ "type": "static", "photo": "attach://logo" });
    let mut body = format!("--{edge}\r\nContent-Disposition: form-data; name=\"photo\"\r\n\r\n{photo}\r\n--{edge}\r\nContent-Disposition: form-data; name=\"logo\"; filename=\"logo.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n").into_bytes();
    body.extend_from_slice(LOGO);
    body.extend_from_slice(format!("\r\n--{edge}--\r\n").as_bytes());
    let method = "setMyProfilePhoto";
    read(method, post(token, method).set("Content-Type", &format!("multipart/form-data; boundary={edge}")).send_bytes(&body))
}

fn read(method: &str, reply: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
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
    let token = match std::env::var("WISHLIST_BOT_TOKEN") {
        Ok(t) => t,
        Err(_) => {
            // println handles Cyrillic in any Windows console, the prompt of rpassword does not.
            println!("Вставь токен от @BotFather (его не будет видно) и нажми Enter\nPaste the bot token (it stays hidden) and press Enter");
            rpassword::prompt_password("> ").map_err(|e| e.to_string())?
        }
    };
    let token = token.trim();
    // Anything else must not end up in a URL.
    let valid = token.split_once(':').is_some_and(|(id, key)| {
        !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) && key.len() >= 30 && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    });
    if !valid {
        return Err("Это не похоже на токен бота / This does not look like a bot token".into());
    }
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
    println!("✓ Кнопка и описания / Button and descriptions");
    match set_photo(token) {
        Ok(_) => println!("✓ Аватарка / Profile photo"),
        Err(e) => println!("✗ Аватарка / Profile photo: {e}"),
    }
    println!("\nБот работает / The bot is ready: https://t.me/{bot}");
    if me["has_main_web_app"] != true {
        // The Bot API can only read this setting.
        println!("\nДля приглашений остался один шаг / One step left for invites:\n@BotFather > /mybots > @{bot} > Bot Settings > Configure Mini App > Enable\nАдрес / Address:\n{app}");
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
