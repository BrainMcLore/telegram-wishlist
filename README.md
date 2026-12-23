<div align="center">
  <img src="web/icon.svg" alt="Telegram Wishlist" width="112" height="112">
  <h1>Telegram Wishlist</h1>
  <p><strong>Вишлист для себя и на двоих, прямо в Telegram</strong></p>
  <p>Без сервера · Без рекламы · Без регистрации</p>
  <p>
    <a href="https://brainmclore.github.io/telegram-wishlist/"><img src="https://img.shields.io/badge/Mini%20App-GitHub%20Pages-f4c93f?style=flat-square" alt="GitHub Pages"></a>
    <a href="https://t.me/W1shl1st1bot"><img src="https://img.shields.io/badge/Telegram-%40W1shl1st1bot-26A5E4?style=flat-square" alt="Telegram: @W1shl1st1bot"></a>
    <img src="https://img.shields.io/badge/Rust-WebAssembly-ce7b4f?style=flat-square" alt="Rust, WebAssembly">
    <img src="https://img.shields.io/badge/languages-RU%20%C2%B7%20EN%20%C2%B7%20UK-5865F2?style=flat-square" alt="RU / EN / UK">
  </p>
  <p><a href="https://t.me/W1shl1st1bot"><strong>🎁 Открыть в Telegram</strong></a> · <a href="https://brainmclore.github.io/telegram-wishlist/">🌐 В браузере</a> · <a href="CHANGELOG.md">📋 Что нового</a> · <a href="https://donatello.to/loxire">🧡 Поддержать проект</a></p>
</div>

---

**Русский** | [English](README.en.md) | [Українська](README.uk.md)

Мини-приложение для Telegram: сохраняй желания, узнавай цены и веди общий вишлист с партнёром. Написано на Rust и работает как обычная страница на GitHub Pages, платить за хостинг не нужно.

<p align="center"><img src="docs/list.png" alt="Список желаний с ценами" width="300"> <img src="docs/group.jpg" alt="Общий вишлист на двоих: у каждого свой цвет" width="300"></p>

## 🎁 Что умеет

- Вставь ссылку на товар, и название, фото и цена появятся сами.
- Или заполни сам: своя ссылка, цена и фото из галереи.
- Поиск по названию в магазинах Польши, Франции, Португалии, Испании, Германии и Украины.
- Желаемая цена и история: видно, насколько подешевело, и когда пора покупать.
- Основная валюта на выбор: злотый, доллар, гривна или евро. На ценнике цена магазина, рядом пересчёт по курсу [Frankfurter](https://frankfurter.dev).
- Общий вишлист для пары: видно, кто что хочет, и можно тайно забронировать подарок.
- Отправка списка обычной ссылкой, даже тем, у кого нет Telegram.

## 🏷️ Откуда берётся цена

- **По ссылке.** Страницу читает [Jina Reader](https://jina.ai/reader/). Проверено: x-kom, IKEA (Польша, Франция, Португалия), Steam.
- **По названию, без настройки.** Цены IKEA (кроме Украины) и Steam видны сразу.
- **По названию во всех магазинах.** Один раз нужен бесплатный ключ [Serper](https://serper.dev): вставь его в настройках или прямо в поиск. Ключом можно поделиться с участниками «Вместе», тогда им ничего настраивать не нужно.
- **Без ключа.** Кнопки открывают поиск в магазинах, оттуда копируешь ссылку на товар.

**🇵🇱** Ceneo, Allegro, Amazon.pl, x-kom, Media Expert, RTV Euro AGD, Empik  
**🇫🇷** Idealo, leDénicheur, Amazon.fr, Fnac, Darty, Boulanger, Cdiscount

Media Expert, Ceneo, Fnac, Darty и Boulanger закрывают страницы от автоматического чтения. По их ссылкам приложение заполнит, что сможет, а цену нужно вписать самому.

## 💛 Вишлист на двоих

1. Открой **«Вместе» → «Создать или вступить»**.
2. Нажми **«Пригласить»** и отправь ссылку партнёру. Если она не открылась в Telegram, пусть вставит её в приложении: **«Вместе» → «Создать или вступить»**.
3. У каждого свой цвет: сразу видно, кто что хочет и на какую сумму. Нажми **«Подарю»** у желания партнёра: твоя бронь у него не показывается.

Бронь скрыта в интерфейсе, но это не защита: человек с техническими навыками сможет её прочитать. По той же ссылке можно позвать и друзей или семью. Исключить участника нельзя, вместо этого создай новый список.

## 🤖 Подключить к своему боту

1. В [@BotFather](https://t.me/BotFather) отправь `/newbot` и придумай имя.
2. `/mybots` → бот → **Bot Settings → Configure Mini App → Enable**.
3. Вставь адрес, заменив `ИМЯ_БОТА`: `https://brainmclore.github.io/telegram-wishlist/?bot=ИМЯ_БОТА`. С именем приглашения открываются внутри Telegram.
4. Тот же адрес укажи в **Bot Settings → Menu Button**.

<details>
<summary><b>Настроить кнопку и описание одной командой</b></summary>

```powershell
cargo run --release -p setup
```

Программа на Rust спросит токен и поставит аватарку, кнопку меню и описания на трёх языках. Токен уходит только в Telegram, не сохраняется и не выводится. Шаг **Configure Mini App** всё равно делается вручную.

</details>

## 🔒 Где лежат данные

- Желания и ключ Serper хранятся в твоём облаке Telegram (CloudStorage), а в обычном браузере на самом устройстве.
- Общие вишлисты синхронизируются через открытые релеи [Nostr](https://nostr.com). Записи зашифрованы (XChaCha20-Poly1305), ключ есть только в приглашении. Релеи видят IP-адрес и размер записи. Срок хранения они не гарантируют, поэтому приложение сохраняет запись заново при каждом запуске.
- Любой, у кого есть приглашение, может войти в общий вишлист.
- Адреса товаров получает Jina Reader, поисковые запросы получают IKEA и Steam, а также Serper, если задан ключ.
- Без сервера нет фоновых уведомлений: цены обновляются кнопкой **«Обновить цены»**.

## ⚙️ Исходный код

<details>
<summary><b>Сборка из исходников</b></summary>

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version =0.2.130 --locked
cargo test --workspace
.\Build-Site.ps1
```

Готовый сайт появится в `dist`. `-Publish` отправляет его в ветку `gh-pages`. Интерфейс написан на [Yew](https://yew.rs).

</details>

Дизайн прошёл проверку по правилам [unslop](https://github.com/heydamir/unslop) (Damir Sokolovsky, CC BY 4.0).

👤 Автор и контрибьютор: **Volodymyr Alieksieiev** · [@BrainMcLore](https://github.com/BrainMcLore)
