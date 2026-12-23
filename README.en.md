<div align="center">
  <img src="web/icon.svg" alt="Telegram Wishlist" width="112" height="112">
  <h1>Telegram Wishlist</h1>
  <p><strong>A wishlist for you and for two, right in Telegram</strong></p>
  <p>No server · No ads · No sign-up</p>
  <p>
    <a href="https://brainmclore.github.io/telegram-wishlist/"><img src="https://img.shields.io/badge/Mini%20App-GitHub%20Pages-f4c93f?style=flat-square" alt="GitHub Pages"></a>
    <a href="https://t.me/W1shl1st1bot"><img src="https://img.shields.io/badge/Telegram-%40W1shl1st1bot-26A5E4?style=flat-square" alt="Telegram: @W1shl1st1bot"></a>
    <img src="https://img.shields.io/badge/Rust-WebAssembly-ce7b4f?style=flat-square" alt="Rust, WebAssembly">
    <img src="https://img.shields.io/badge/languages-RU%20%C2%B7%20EN%20%C2%B7%20UK-5865F2?style=flat-square" alt="RU / EN / UK">
  </p>
  <p><a href="https://t.me/W1shl1st1bot"><strong>🎁 Open in Telegram</strong></a> · <a href="https://brainmclore.github.io/telegram-wishlist/">🌐 In a browser</a> · <a href="CHANGELOG.md">📋 What's new</a> · <a href="https://donatello.to/loxire">🧡 Support the project</a></p>
</div>

---

[Русский](README.md) | **English** | [Українська](README.uk.md)

A Telegram Mini App: save wishes, find prices and keep a shared wishlist with your partner. It is written in Rust and runs as a plain page on GitHub Pages, so there is no hosting to pay for.

<p align="center"><img src="docs/list.png" alt="Wishlist with prices" width="300"> <img src="docs/group.jpg" alt="A shared wishlist for two, each with their own colour" width="300"></p>

## 🎁 Features

- Paste a product link and the name, photo and price fill in.
- Or fill it in by hand: your own link, price and a photo from the gallery.
- Search by name in shops of Poland, France, Portugal, Spain, Germany and Ukraine.
- Target price and history: see how far the price fell and when to buy.
- A main currency of your choice: złoty, dollar, hryvnia or euro. The tag shows the shop price, with the converted one next to it at the [Frankfurter](https://frankfurter.dev) rate.
- A shared wishlist for couples: see who wants what and secretly reserve a gift.
- Send the list as a link, even to people without Telegram.

## 🏷️ Where prices come from

- **By link.** [Jina Reader](https://jina.ai/reader/) reads the page. Checked with x-kom, IKEA (Poland, France, Portugal) and Steam.
- **By name, no setup.** IKEA (except Ukraine) and Steam prices show up right away.
- **By name in all shops.** Needs a free [Serper](https://serper.dev) key once: paste it in settings or right into the search field. You can share the key with members of Together, so they have nothing to set up.
- **Without a key.** Buttons open shop searches, and you copy the product link back.

**🇵🇱** Ceneo, Allegro, Amazon.pl, x-kom, Media Expert, RTV Euro AGD, Empik  
**🇫🇷** Idealo, leDénicheur, Amazon.fr, Fnac, Darty, Boulanger, Cdiscount

Media Expert, Ceneo, Fnac, Darty and Boulanger block automated reading. For their links the app fills in what it can and you type the price.

## 💛 A wishlist for two

1. Open **Together → Create or join**.
2. Press **Invite** and send the link to your partner. If it does not open in Telegram, they can paste it in the app: **Together → Create or join**.
3. Everyone has a colour, so it is clear who wants what and for how much. Press **I'll give it** on your partner's wish: they are not shown the reservation.

Reservations are hidden in the interface, not protected: a technical person could read them. The same link works for friends or family. Members cannot be removed, create a new list instead.

## 🤖 Connect your own bot

1. Send `/newbot` to [@BotFather](https://t.me/BotFather) and pick a name.
2. `/mybots` → your bot → **Bot Settings → Configure Mini App → Enable**.
3. Paste the address with your bot name: `https://brainmclore.github.io/telegram-wishlist/?bot=BOT_NAME`. The name makes invites open inside Telegram.
4. Set the same address in **Bot Settings → Menu Button**.

<details>
<summary><b>Set the button and descriptions with one command</b></summary>

```powershell
cargo run --release -p setup
```

A small Rust program asks for the token and sets the photo, menu button and descriptions in three languages. The token goes only to Telegram and is never stored or printed. **Configure Mini App** still has to be done by hand.

</details>

## 🔒 Where the data lives

- Wishes and the Serper key are kept in your Telegram cloud (CloudStorage), or on the device in a regular browser.
- Shared wishlists sync through public [Nostr](https://nostr.com) relays. Records are encrypted (XChaCha20-Poly1305) and only the invite holds the key. Relays see the IP address and record size. They do not promise to keep records, so the app saves yours again on every start.
- Anyone with the invite can join the shared wishlist.
- Jina Reader receives product addresses, IKEA and Steam receive searches, and so does Serper if a key is set.
- No server means no background alerts: prices update with the **Update prices** button.

## ⚙️ Source code

<details>
<summary><b>Build from source</b></summary>

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version =0.2.130 --locked
cargo test --workspace
.\Build-Site.ps1
```

The site is written to `dist`. `-Publish` pushes it to the `gh-pages` branch. The interface uses [Yew](https://yew.rs).

</details>

The design was reviewed against the [unslop](https://github.com/heydamir/unslop) (Damir Sokolovsky, CC BY 4.0) guidelines.

👤 Author and contributor: **Volodymyr Alieksieiev** · [@BrainMcLore](https://github.com/BrainMcLore)
