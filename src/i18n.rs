/// Texts in the order RU, EN, UK.
pub type Text = [&'static str; 3];

pub const LANGS: [&str; 3] = ["ru", "en", "uk"];

pub fn index(code: &str) -> usize {
    LANGS.iter().position(|l| code.starts_with(l)).unwrap_or(1)
}

pub const TITLE: Text = ["Мой вишлист", "My wishlist", "Мій вішліст"];
pub const LEFT: Text = ["Осталось исполнить на", "Still to get, in total", "Залишилося здійснити на"];
pub const WANT: Text = ["Хочу", "Want", "Хочу"];
pub const DONE: Text = ["Получено", "Got it", "Отримано"];
pub const ADD: Text = ["Добавить желание", "Add a wish", "Додати бажання"];
pub const EDIT: Text = ["Изменить", "Edit", "Змінити"];
pub const EMPTY: Text = ["Здесь пока пусто", "Nothing here yet", "Тут поки порожньо"];
pub const EMPTY_HINT: Text = [
    "Вставь ссылку на товар или напиши название, цену найдём вместе",
    "Paste a product link or type a name and find its price",
    "Встав посилання на товар або напиши назву, ціну знайдемо разом",
];
pub const EMPTY_DONE: Text = ["Полученные желания появятся здесь", "Wishes you got will appear here", "Отримані бажання з'являться тут"];
pub const QUERY: Text = ["Ссылка или название", "Link or name", "Посилання або назва"];
pub const FIND: Text = ["Найти", "Find", "Знайти"];
pub const SEARCHING: Text = ["Ищу цену…", "Looking for the price…", "Шукаю ціну…"];
pub const SHOPS: Text = ["Искать в магазинах", "Search in shops", "Шукати в магазинах"];
pub const SHOPS_HINT: Text = [
    "Открой магазин, скопируй ссылку на товар и вставь её сюда, цена подтянется сама",
    "Open a shop, copy the product link and paste it here to fetch the price",
    "Відкрий магазин, скопіюй посилання на товар і встав його сюди, ціна підтягнеться сама",
];
pub const NO_PRICE: Text = [
    "Магазин не отдал цену. Впиши её сам.",
    "The shop did not provide a price. Enter it yourself.",
    "Магазин не віддав ціну. Впиши її сам.",
];
pub const NO_NET: Text = [
    "Не получилось загрузить. Проверь интернет и попробуй через минуту.",
    "Could not load. Check your connection and try again in a minute.",
    "Не вдалося завантажити. Перевір інтернет і спробуй за хвилину.",
];
pub const BAD_KEY: Text = ["Serper не принял ключ или закончились запросы", "Serper rejected the key or the quota is used up", "Serper не прийняв ключ або закінчилися запити"];
pub const NO_RESULTS: Text = ["Ничего не нашлось. Попробуй короче.", "Nothing found. Try a shorter name.", "Нічого не знайшлося. Спробуй коротше."];
pub const NAME: Text = ["Название", "Name", "Назва"];
pub const LINK: Text = ["Ссылка", "Link", "Посилання"];
pub const PRICE: Text = ["Цена", "Price", "Ціна"];
pub const GOAL: Text = ["Купить, когда будет", "Buy when it costs", "Купити, коли буде"];
pub const NOTE: Text = ["Заметка: размер, цвет…", "Note: size, colour…", "Нотатка: розмір, колір…"];
pub const FAVOURITE: Text = ["Очень хочу", "Really want it", "Дуже хочу"];
pub const SAVE: Text = ["Сохранить", "Save", "Зберегти"];
pub const DELETE: Text = ["Удалить", "Delete", "Видалити"];
pub const DELETE_SURE: Text = ["Точно удалить?", "Delete for good?", "Точно видалити?"];
pub const CLOSE: Text = ["Закрыть", "Close", "Закрити"];
pub const OPEN: Text = ["Открыть", "Open", "Відкрити"];
pub const MARK_DONE: Text = ["Получил", "Got it", "Отримав"];
pub const MARK_WANT: Text = ["Вернуть", "Put back", "Повернути"];
pub const REFRESH: Text = ["Обновить цены", "Update prices", "Оновити ціни"];
pub const REFRESHED: Text = ["Цены обновлены", "Prices updated", "Ціни оновлено"];
pub const SKIPPED: Text = ["не ответили", "did not respond", "не відповіли"];
pub const GOAL_HIT: Text = ["Пора покупать", "Time to buy", "Час купувати"];
pub const SHARE: Text = ["Отправить список", "Send the list", "Надіслати список"];
pub const SHARE_TEXT: Text = ["Мой вишлист", "My wishlist", "Мій вішліст"];
pub const TOO_LONG: Text = [
    "Список слишком длинный для ссылки. Отметь часть как полученное или сократи заметки.",
    "The list is too long for a link. Mark some as received or shorten the notes.",
    "Список задовгий для посилання. Познач частину як отримане або скороти нотатки.",
];
pub const COPIED: Text = ["Ссылка скопирована", "Link copied", "Посилання скопійовано"];
pub const SETTINGS: Text = ["Настройки", "Settings", "Налаштування"];
pub const COUNTRY: Text = ["Где ищем", "Where to search", "Де шукаємо"];
pub const COUNTRY_NAMES: [Text; 6] = [
    ["Польша", "Poland", "Польща"],
    ["Франция", "France", "Франція"],
    ["Португалия", "Portugal", "Португалія"],
    ["Испания", "Spain", "Іспанія"],
    ["Германия", "Germany", "Німеччина"],
    ["Украина", "Ukraine", "Україна"],
];
pub const LANGUAGE: Text = ["Язык", "Language", "Мова"];
pub const KEY: Text = ["Ключ Serper для поиска цен", "Serper key for price search", "Ключ Serper для пошуку цін"];
pub const KEY_HINT: Text = [
    "С ключом цены из Google Shopping видны прямо здесь. Ключ хранится в твоём облаке Telegram и уходит только в Serper, а участникам «Вместе», если ты сам включишь.",
    "With a key, Google Shopping prices appear right here. It is stored in your Telegram cloud and sent only to Serper, and to members of Together if you turn that on.",
    "З ключем ціни з Google Shopping видно просто тут. Ключ зберігається у твоїй хмарі Telegram і надсилається лише до Serper, а учасникам «Разом», якщо ти сам увімкнеш.",
];
pub const GET_KEY: Text = ["Получить ключ", "Get a key", "Отримати ключ"];
pub const PRIVACY: Text = [
    "Ссылки на товары читает сервис Jina Reader. Свой сервер приложение не использует.",
    "Product links are read by Jina Reader. The app has no server of its own.",
    "Посилання на товари читає сервіс Jina Reader. Власного сервера застосунок не має.",
];
pub const SAVE_FAILED: Text = ["Telegram не сохранил запись. Попробуй ещё раз.", "Telegram did not save it. Try again.", "Telegram не зберіг запис. Спробуй ще раз."];
pub const SHARED_BY: Text = ["Вишлист", "Wishlist", "Вішліст"];
pub const SHARED_NOTE: Text = [
    "Снимок списка, новые желания в нём не появятся",
    "A snapshot, new wishes will not appear here",
    "Знімок списку, нові бажання в ньому не з'являться",
];
pub const GROUPS: Text = ["Вместе", "Together", "Разом"];
pub const GROUPS_EMPTY: Text = ["Вишлист на двоих", "A wishlist for two", "Вішліст на двох"];
pub const GROUPS_HINT: Text = ["Пригласи партнёра: у каждого свой цвет, видно, кто что хочет, а подарок можно тайно забронировать", "Invite your partner: each of you has a colour, you see who wants what and can secretly reserve a gift", "Запроси партнера: у кожного свій колір, видно, хто що хоче, а подарунок можна таємно забронювати"];
pub const NEW_GROUP: Text = ["Создать общий вишлист", "Create a shared wishlist", "Створити спільний вішліст"];
pub const JOIN: Text = ["Вступить", "Join", "Приєднатися"];
pub const GROUP_NAME: Text = ["Название, например «Мы»", "Name, for example Us", "Назва, наприклад «Ми»"];
pub const MY_NAME: Text = ["Твоё имя", "Your name", "Твоє ім'я"];
pub const JOIN_NOTE: Text = [
    "Участники увидят твои желания, цены и заметки. Войти сможет любой, у кого есть приглашение.",
    "Members will see your wishes, prices and notes. Anyone with the invite can join.",
    "Учасники побачать твої бажання, ціни та нотатки. Увійти зможе кожен, хто має запрошення.",
];
pub const INVITE: Text = ["Пригласить", "Invite", "Запросити"];
pub const INVITE_TEXT: Text = ["Давай вести вишлист вместе", "Let's keep a wishlist together", "Ведімо вішліст разом"];
pub const BACK: Text = ["Назад", "Back", "Назад"];
pub const LEAVE: Text = ["Выйти", "Leave", "Вийти"];
pub const LEAVE_SURE: Text = ["Точно выйти?", "Leave for good?", "Точно вийти?"];
pub const GIVE: Text = ["Подарю", "I'll give it", "Подарую"];
pub const UNGIVE: Text = ["Передумал", "Changed my mind", "Передумав"];
pub const YOU_GIVE: Text = ["Даришь ты", "You are giving this", "Даруєш ти"];
pub const GIVES: Text = ["Дарит", "Given by", "Дарує"];
pub const SURPRISE: Text = [
    "Кто что дарит тебе, приложение не показывает",
    "The app does not show who is giving you what",
    "Хто що дарує тобі, застосунок не показує",
];
pub const ALONE: Text = ["Пока здесь только ты, отправь приглашение партнёру", "Only you so far, send your partner an invite", "Поки тут лише ти, надішли запрошення партнеру"];
pub const NO_WISHES: Text = ["Желаний пока нет", "No wishes yet", "Бажань поки немає"];
pub const SYNCING: Text = ["Загружаю", "Loading", "Завантажую"];
pub const NO_SYNC: Text = ["Общий вишлист не обновился, проверь интернет", "The shared wishlist did not update, check your connection", "Спільний вішліст не оновився, перевір інтернет"];
pub const WAS: Text = ["было", "was", "було"];
pub const YOU: Text = ["Ты", "You", "Ти"];
pub const YOU_WANT: Text = ["Ты хочешь", "You want", "Ти хочеш"];
pub const WANTS: Text = ["хочет", "wants", "хоче"];
pub const MANUAL: Text = ["Заполнить самому", "Fill in by hand", "Заповнити самому"];
pub const PHOTO: Text = ["Добавить фото", "Add a photo", "Додати фото"];
pub const PHOTO_CHANGE: Text = ["Заменить фото", "Change photo", "Замінити фото"];
pub const PHOTO_REMOVE: Text = ["Убрать фото", "Remove photo", "Прибрати фото"];
pub const PHOTO_FAILED: Text = ["Не получилось открыть фото, попробуй другое", "Could not open the photo, try another one", "Не вдалося відкрити фото, спробуй інше"];
pub const CURRENCY: Text = ["Основная валюта", "Main currency", "Основна валюта"];
pub const GROUP_ADD: Text = ["Создать или вступить", "Create or join", "Створити або приєднатися"];
pub const PASTE_INVITE: Text = ["Есть приглашение? Вставь его сюда", "Have an invite? Paste it here", "Маєш запрошення? Встав його сюди"];
pub const OR_NEW: Text = ["Или создай новый список", "Or create a new list", "Або створи новий список"];
pub const BAD_INVITE: Text = ["Это не похоже на приглашение, скопируй сообщение целиком", "This is not an invite, copy the whole message", "Це не схоже на запрошення, скопіюй повідомлення повністю"];
pub const NO_FREE_RESULTS: Text = ["В IKEA и Steam такого нет, выбери магазин ниже", "Not found at IKEA or Steam, choose a shop below", "В IKEA та Steam такого немає, обери магазин нижче"];
pub const FREE_SEARCH: Text = ["Сейчас цены ищутся в IKEA и Steam. Остальные магазины подключаются один раз бесплатным ключом", "Prices now come from IKEA and Steam. A free key adds the other shops, once and for all", "Зараз ціни шукаються в IKEA та Steam. Решта магазинів підключається один раз безкоштовним ключем"];
pub const CONNECT: Text = ["Подключить", "Connect", "Підключити"];
pub const NOT_A_KEY: Text = ["Это не ключ Serper, скопируй его целиком", "This is not a Serper key, copy all of it", "Це не ключ Serper, скопіюй його повністю"];
pub const KEY_WORKS: Text = ["Ключ работает, ищу во всех магазинах", "The key works, searching all shops", "Ключ працює, шукаю в усіх магазинах"];
pub const KEY_SHARED: Text = ["Ничего настраивать не нужно, ключом поделились с тобой в списке «Вместе»", "Nothing to set up, a key is shared with you in Together", "Нічого налаштовувати не треба, ключем поділилися з тобою у списку «Разом»"];
pub const SHARE_KEY: Text = ["Поделиться ключом с участниками «Вместе»", "Share the key with members of Together", "Поділитися ключем з учасниками «Разом»"];
pub const KEY_STEPS: [Text; 3] = [
    ["Нажми «Получить ключ» и зарегистрируйся", "Press Get a key and sign up", "Натисни «Отримати ключ» і зареєструйся"],
    ["Скопируй ключ в разделе API Keys", "Copy the key from API Keys", "Скопіюй ключ у розділі API Keys"],
    ["Вставь его сюда или прямо в поиск", "Paste it here or right into the search field", "Встав його сюди або просто в пошук"],
];
