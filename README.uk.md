<div align="center">
  <img src="web/icon.svg" alt="Telegram Wishlist" width="112" height="112">
  <h1>Telegram Wishlist</h1>
  <p><strong>Вішліст для себе і на двох, просто в Telegram</strong></p>
  <p>Без сервера · Без реклами · Без реєстрації</p>
  <p>
    <a href="https://brainmclore.github.io/telegram-wishlist/"><img src="https://img.shields.io/badge/Mini%20App-GitHub%20Pages-f4c93f?style=flat-square" alt="GitHub Pages"></a>
    <a href="https://t.me/W1shl1st1bot"><img src="https://img.shields.io/badge/Telegram-%40W1shl1st1bot-26A5E4?style=flat-square" alt="Telegram: @W1shl1st1bot"></a>
    <img src="https://img.shields.io/badge/Rust-WebAssembly-ce7b4f?style=flat-square" alt="Rust, WebAssembly">
    <img src="https://img.shields.io/badge/languages-RU%20%C2%B7%20EN%20%C2%B7%20UK-5865F2?style=flat-square" alt="RU / EN / UK">
  </p>
  <p><a href="https://t.me/W1shl1st1bot"><strong>🎁 Відкрити в Telegram</strong></a> · <a href="https://brainmclore.github.io/telegram-wishlist/">🌐 У браузері</a> · <a href="CHANGELOG.md">📋 Що нового</a> · <a href="https://donatello.to/loxire">🧡 Підтримати проєкт</a></p>
</div>

---

[Русский](README.md) | [English](README.en.md) | **Українська**

Мінізастосунок для Telegram: зберігай бажання, дізнавайся ціни й веди спільний вішліст із партнером. Написаний на Rust і працює як звичайна сторінка на GitHub Pages, платити за хостинг не потрібно.

<p align="center"><img src="docs/list.png" alt="Список бажань із цінами" width="300"> <img src="docs/group.jpg" alt="Спільний вішліст на двох: у кожного свій колір" width="300"></p>

## 🎁 Що вміє

- Встав посилання на товар, і назва, фото й ціна з'являться самі.
- Або заповни сам: своє посилання, ціна та фото з галереї.
- Пошук за назвою в магазинах Польщі, Франції, Португалії, Іспанії, Німеччини та України.
- Бажана ціна й історія: видно, наскільки подешевшало і коли час купувати.
- Основна валюта на вибір: злотий, долар, гривня або євро. На ціннику ціна магазину, поруч перерахунок за курсом [Frankfurter](https://frankfurter.dev).
- Спільний вішліст для пари: видно, хто що хоче, і можна таємно забронювати подарунок.
- Надсилання списку звичайним посиланням, навіть тим, хто не має Telegram.

## 🏷️ Звідки береться ціна

- **За посиланням.** Сторінку читає [Jina Reader](https://jina.ai/reader/). Перевірено: x-kom, IKEA (Польща, Франція, Португалія), Steam.
- **За назвою, без налаштувань.** Ціни IKEA (крім України) та Steam видно одразу.
- **За назвою в усіх магазинах.** Один раз потрібен безкоштовний ключ [Serper](https://serper.dev): встав його в налаштуваннях або просто в пошук. Ключем можна поділитися з учасниками «Разом», тоді їм нічого налаштовувати не треба.
- **Без ключа.** Кнопки відкривають пошук у магазинах, звідти копіюєш посилання на товар.

**🇵🇱** Ceneo, Allegro, Amazon.pl, x-kom, Media Expert, RTV Euro AGD, Empik  
**🇫🇷** Idealo, leDénicheur, Amazon.fr, Fnac, Darty, Boulanger, Cdiscount

Media Expert, Ceneo, Fnac, Darty і Boulanger закривають сторінки від автоматичного читання. За їхніми посиланнями застосунок заповнить, що зможе, а ціну треба вписати самому.

## 💛 Вішліст на двох

1. Відкрий **«Разом» → «Створити або приєднатися»**.
2. Натисни **«Запросити»** і надішли посилання партнеру. Якщо воно не відкрилося в Telegram, хай вставить його в застосунку: **«Разом» → «Створити або приєднатися»**.
3. У кожного свій колір: одразу видно, хто що хоче і на яку суму. Біля бажання партнера натисни **«Подарую»**: він твого бронювання не побачить.

Бронювання приховане в інтерфейсі, але це не захист: технічно обізнана людина зможе його прочитати. За тим самим посиланням можна запросити друзів чи родину. Вилучити учасника не можна, натомість створи новий список.

## 🤖 Підключити до свого бота

1. У [@BotFather](https://t.me/BotFather) надішли `/newbot` і вигадай назву.
2. `/mybots` → бот → **Bot Settings → Configure Mini App → Enable**.
3. Встав адресу, замінивши `ІМ'Я_БОТА`: `https://brainmclore.github.io/telegram-wishlist/?bot=ІМ'Я_БОТА`. З іменем запрошення відкриваються всередині Telegram.
4. Ту саму адресу вкажи в **Bot Settings → Menu Button**.

<details>
<summary><b>Налаштувати кнопку й опис однією командою</b></summary>

```powershell
cargo run --release -p setup
```

Програма на Rust запитає токен і встановить аватарку, кнопку меню та описи трьома мовами. Токен надсилається лише до Telegram, не зберігається й не виводиться. Крок **Configure Mini App** усе одно робиться вручну.

</details>

## 🔒 Де лежать дані

- Бажання та ключ Serper зберігаються у твоїй хмарі Telegram (CloudStorage), а у звичайному браузері на самому пристрої.
- Спільні вішлісти синхронізуються через відкриті релеї [Nostr](https://nostr.com). Записи зашифровані (XChaCha20-Poly1305), ключ є лише в запрошенні. Релеї бачать IP-адресу та розмір запису. Термін зберігання вони не гарантують, тому застосунок зберігає запис знову під час кожного запуску.
- Кожен, хто має запрошення, може увійти до спільного вішліста.
- Адреси товарів отримує Jina Reader, пошукові запити отримують IKEA та Steam, а також Serper, якщо задано ключ.
- Без сервера немає фонових сповіщень: ціни оновлюються кнопкою **«Оновити ціни»**.

## ⚙️ Вихідний код

<details>
<summary><b>Збірка з вихідного коду</b></summary>

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version =0.2.130 --locked
cargo test --workspace
.\Build-Site.ps1
```

Готовий сайт з'явиться в `dist`. `-Publish` надсилає його в гілку `gh-pages`. Інтерфейс написано на [Yew](https://yew.rs).

</details>

Дизайн перевірено за правилами [unslop](https://github.com/heydamir/unslop) (Damir Sokolovsky, CC BY 4.0).

👤 Автор і контриб'ютор: **Volodymyr Alieksieiev** · [@BrainMcLore](https://github.com/BrainMcLore)
