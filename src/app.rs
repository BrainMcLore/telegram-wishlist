use crate::group::{givers, Group, Member};
use crate::i18n::{self as tr, Text};
use crate::item::{photo_key, safe_url, sort, Item};
use crate::net::{self, Fail};
use crate::page::{title_from_url, Page};
use crate::relay::{self, Reply};
use crate::search::{is_key, Offer};
use crate::share::{self, Shared};
use crate::shops::{self, COUNTRIES};
use crate::{money, photo, tg};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

const DAY: f64 = 86_400_000.0;
/// Jina Reader allows 20 requests a minute without a key.
const PAUSE: i32 = 3_200;
/// How often an open group is read again.
const POLL: i32 = 15_000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    lang: String,
    country: String,
    /// Empty until chosen: then it follows the country.
    currency: String,
    key: String,
    /// Let the members of shared wishlists search with our key.
    share_key: bool,
    /// Shown to the members of groups.
    name: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Want,
    Done,
    Groups,
}

#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    Closed,
    Search,
    Form,
    Settings,
    Group,
}

pub enum Field {
    Title,
    Url,
    Price,
    Currency,
    Goal,
    Note,
}

pub enum Msg {
    Loaded(Result<Vec<(String, String)>, ()>),
    Rates(BTreeMap<String, f64>),
    Tab(Tab),
    Add,
    Edit(u64),
    OpenSettings,
    Close,
    Query(String),
    Find,
    Found(u32, Result<Page, Fail>),
    Offers(u32, Result<Vec<Offer>, Fail>),
    Pick(usize),
    /// Fill the form by hand, starting from what was typed.
    Manual,
    Photo(web_sys::File),
    PhotoReady(u32, Option<String>),
    PhotoRemove,
    Set(Field, String),
    Favourite,
    Save,
    Delete,
    Done(u64),
    Refresh,
    Refreshed(u64, Result<Page, Fail>),
    RefreshEnd,
    Country(String),
    Currency(String),
    Lang(String),
    Key(String),
    KeyChecked(Result<(), Fail>),
    ShareKey,
    Share,
    NewGroup,
    GroupName(String),
    PasteInvite(String),
    MyName(String),
    Join,
    OpenGroup(Option<String>),
    /// Show one member only, or everybody.
    Who(Option<String>),
    Invite,
    Leave,
    Give(String, u64),
    Push(u32),
    Poll(u32),
    Synced(String, bool, Reply),
    Toast(Text),
    HideToast(u32),
    Open(String),
}

pub struct App {
    settings: Settings,
    items: Vec<Item>,
    loaded: bool,
    rates: BTreeMap<String, f64>,
    tab: Tab,
    sheet: Sheet,
    query: String,
    /// The query shop links are shown for.
    asked: String,
    busy: bool,
    /// Drops answers to outdated searches.
    turn: u32,
    notice: Option<Text>,
    offers: Vec<Offer>,
    /// Shops that have not answered yet.
    pending: usize,
    draft: Item,
    price: String,
    goal: String,
    confirm: bool,
    /// (done, total, failed)
    refresh: Option<(usize, usize, usize)>,
    toast: Option<String>,
    toast_turn: u32,
    shared: Option<Shared>,
    /// Signs our records in groups, made when the first group appears.
    me: Option<[u8; 32]>,
    groups: Vec<Group>,
    /// Topic of the group on screen.
    open: Option<String>,
    members: BTreeMap<String, Vec<Member>>,
    who: Option<String>,
    /// The group being created or joined.
    invite: Option<Group>,
    group_name: String,
    push_turn: u32,
    poll_turn: u32,
    /// Time of our last record: a newer one must have a later time.
    stamp: u64,
}

fn now() -> f64 {
    js_sys::Date::now()
}

/// A value from the address, after `?` or `#`.
fn from_link(name: &str) -> Option<String> {
    let location = web_sys::window()?.location();
    let all = format!("{}&{}", location.search().ok()?.trim_start_matches('?'), location.hash().ok()?.trim_start_matches('#'));
    all.split('&').find_map(|p| Some(p.strip_prefix(name)?.strip_prefix('=')?.to_string()))
}

fn page_address() -> String {
    let location = web_sys::window().map(|w| w.location());
    location.map(|l| format!("{}{}", l.origin().unwrap_or_default(), l.pathname().unwrap_or_default())).unwrap_or_default()
}

/// Through the bot when its name is known, so the group opens inside Telegram.
fn invite_link(group: &Group) -> String {
    let bot = from_link("bot").filter(|b| b.len() <= 32 && !b.is_empty() && b.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
    match bot {
        Some(bot) => format!("https://t.me/{bot}?startapp=g{}", group.invite()),
        None => format!("{}#g={}", page_address(), group.invite()),
    }
}

fn plain(amount: Option<f64>) -> String {
    amount.map(|a| if a.fract() == 0.0 { format!("{a:.0}") } else { format!("{a:.2}") }).unwrap_or_default()
}

fn hide_broken(e: Event) {
    if let Some(img) = e.target_dyn_into::<web_sys::Element>() {
        let _ = img.set_attribute("hidden", "");
    }
}

impl App {
    fn lang(&self) -> usize {
        tr::index(&self.settings.lang)
    }

    fn t(&self, text: Text) -> &'static str {
        text[self.lang()]
    }

    fn country(&self) -> &'static shops::Country {
        shops::country(&self.settings.country)
    }

    /// Our own key or the one a member of a shared wishlist lets us use.
    fn key(&self) -> &str {
        let shared = || self.members.values().flatten().map(|m| m.key.as_str()).find(|k| !k.is_empty());
        if self.settings.key.is_empty() { shared().unwrap_or_default() } else { &self.settings.key }
    }

    fn currency(&self) -> &str {
        let chosen = self.settings.currency.as_str();
        if money::MAIN.contains(&chosen) { chosen } else { self.country().currency }
    }

    /// The same price in the main currency, when it differs.
    fn about(&self, price: f64, currency: &str) -> Html {
        match money::about(price, currency, self.currency(), &self.rates) {
            Some(text) => html! { <span class="about">{ text }</span> },
            None => html! {},
        }
    }

    /// The price as a punched shop tag, in the currency of the shop.
    fn price_tag(&self, i: &Item, quiet: bool) -> Html {
        let Some(p) = i.price else { return html! {} };
        html! { <><span class={classes!("tag", quiet.then_some("quiet"))}>{ money::format(p, &i.currency) }</span>{ self.about(p, &i.currency) }</> }
    }

    fn say(&mut self, ctx: &Context<Self>, text: String) {
        self.toast_turn += 1;
        self.toast = Some(text);
        let turn = self.toast_turn;
        ctx.link().send_future(async move {
            net::sleep(3500).await;
            Msg::HideToast(turn)
        });
    }

    fn write(&self, ctx: &Context<Self>, key: String, value: String) {
        let link = ctx.link().clone();
        spawn_local(async move {
            if tg::set(key, value).await.is_err() {
                link.send_message(Msg::Toast(tr::SAVE_FAILED));
            }
        });
    }

    fn write_item(&self, ctx: &Context<Self>, item: &Item) {
        self.write(ctx, format!("i{}", item.id), serde_json::to_string(&item.pack().0).unwrap_or_default());
    }

    fn write_settings(&self, ctx: &Context<Self>) {
        self.write(ctx, "s".into(), serde_json::to_string(&self.settings).unwrap_or_default());
    }

    fn open_form(&mut self, item: Item) {
        self.price = plain(item.price);
        self.goal = plain(item.goal);
        self.draft = item;
        self.confirm = false;
        self.turn += 1;
        self.busy = false;
        self.sheet = Sheet::Form;
    }

    fn send(&mut self, ctx: &Context<Self>, link: &str, text: Text) {
        if tg::inside() {
            tg::open(&format!("https://t.me/share/url?url={}&text={}", shops::encode(link), shops::encode(self.t(text))));
        } else if let Some(w) = web_sys::window() {
            let _ = w.navigator().clipboard().write_text(link);
            self.say(ctx, self.t(tr::COPIED).into());
        }
    }

    fn write_group(&self, ctx: &Context<Self>, group: &Group) {
        self.write(ctx, format!("g{}", &group.topic()[..16]), serde_json::to_string(group).unwrap_or_default());
    }

    /// Reads the group and, with `publish`, saves our record there first.
    fn sync(&mut self, ctx: &Context<Self>, group: &Group, publish: bool, leaving: bool) {
        let Some(me) = self.me.filter(|_| self.loaded) else { return };
        let event = if publish {
            self.stamp = (self.stamp + 1).max((now() / 1000.0) as u64);
            let record = (!leaving).then_some((self.settings.name.as_str(), &self.items[..], if self.settings.share_key { self.settings.key.as_str() } else { "" }));
            group.event(&me, record, self.stamp, relay::random())
        } else {
            None
        };
        let topic = group.topic();
        ctx.link().send_future(async move {
            let reply = relay::exchange(topic.clone(), event).await;
            Msg::Synced(topic, publish, reply)
        });
    }

    /// Our list changed: tell the groups, once the user stops changing it.
    fn touch(&mut self, ctx: &Context<Self>) {
        self.push_turn += 1;
        let turn = self.push_turn;
        if !self.groups.is_empty() {
            ctx.link().send_future(async move {
                net::sleep(1200).await;
                Msg::Push(turn)
            });
        }
    }

    fn poll(&mut self, ctx: &Context<Self>) {
        self.poll_turn += 1;
        let turn = self.poll_turn;
        ctx.link().send_future(async move {
            net::sleep(POLL).await;
            Msg::Poll(turn)
        });
    }

    fn opened(&self) -> Option<&Group> {
        let topic = self.open.as_ref()?;
        self.groups.iter().find(|g| g.topic() == *topic)
    }

    fn new_item(&self) -> Item {
        Item { currency: self.country().currency.into(), ..Default::default() }
    }
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        tg::ready();
        ctx.link().send_future(async { Msg::Loaded(tg::load().await) });
        ctx.link().send_future(async { Msg::Rates(net::rates().await) });
        let lang = tr::LANGS[tr::index(&tg::language())].to_string();
        Self {
            settings: Settings { lang, country: "PL".into(), currency: String::new(), key: String::new(), share_key: false, name: tg::first_name() },
            items: Vec::new(),
            loaded: false,
            rates: BTreeMap::new(),
            tab: Tab::Want,
            sheet: Sheet::Closed,
            query: String::new(),
            asked: String::new(),
            busy: false,
            turn: 0,
            notice: None,
            offers: Vec::new(),
            pending: 0,
            draft: Item::default(),
            price: String::new(),
            goal: String::new(),
            confirm: false,
            refresh: None,
            toast: None,
            toast_turn: 0,
            shared: from_link("w").and_then(|w| share::decode(&w)),
            me: None,
            groups: Vec::new(),
            open: None,
            members: BTreeMap::new(),
            who: None,
            invite: from_link("g").or_else(|| tg::start_param().strip_prefix('g').map(Into::into)).and_then(|c| Group::from_invite(&c)),
            group_name: String::new(),
            push_turn: 0,
            poll_turn: 0,
            stamp: 0,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Msg) -> bool {
        match msg {
            Msg::Loaded(Ok(pairs)) => {
                self.loaded = true;
                let photos: BTreeMap<String, String> = pairs.iter().filter(|(k, _)| k.starts_with('p')).cloned().collect();
                for (key, value) in pairs {
                    if key == "s" {
                        if let Ok(s) = serde_json::from_str::<Settings>(&value) {
                            self.settings = s;
                        }
                        if self.settings.name.is_empty() {
                            self.settings.name = tg::first_name();
                        }
                    } else if key == "m" {
                        self.me = serde_json::from_str(&value).ok();
                    } else if key.starts_with('g') {
                        self.groups.extend(serde_json::from_str::<Group>(&value));
                    } else if key.strip_prefix('i').is_some_and(|k| k.parse::<u64>().is_ok()) {
                        if let Ok(item) = serde_json::from_str::<Item>(&value) {
                            self.items.push(item.unpack(|k| photos.get(k)));
                        }
                    }
                }
                sort(&mut self.items);
                self.groups.sort_by_key(|g| g.name.to_lowercase());
                // Relays may drop old records, so ours is saved again on every start.
                for g in self.groups.clone() {
                    self.sync(ctx, &g, true, false);
                }
                if let Some(topic) = self.invite.as_ref().map(Group::topic) {
                    self.tab = Tab::Groups;
                    if self.groups.iter().any(|g| g.topic() == topic) {
                        self.invite = None;
                        self.open = Some(topic);
                        self.poll(ctx);
                    } else {
                        self.sheet = Sheet::Group;
                    }
                }
            }
            Msg::Loaded(Err(())) => {
                // Stay in the loading state: adding now could look like the old list is gone.
                self.say(ctx, self.t(tr::NO_NET).into());
            }
            Msg::Rates(r) => self.rates = r,
            Msg::Tab(t) => self.tab = t,
            Msg::Add => {
                self.sheet = Sheet::Search;
                self.query.clear();
                self.asked.clear();
                self.offers.clear();
                self.notice = None;
                self.busy = false;
                self.turn += 1;
            }
            Msg::Edit(id) => {
                if let Some(i) = self.items.iter().find(|i| i.id == id).cloned() {
                    self.notice = None;
                    self.open_form(i);
                }
            }
            Msg::OpenSettings => self.sheet = Sheet::Settings,
            Msg::Close => {
                self.sheet = Sheet::Closed;
                self.invite = None;
                self.turn += 1;
                self.busy = false;
            }
            Msg::Query(q) => self.query = q,
            Msg::Find => {
                let q = self.query.trim().to_string();
                if q.is_empty() {
                    return false;
                }
                if is_key(&q) {
                    self.query.clear();
                    ctx.link().send_message(Msg::Key(q));
                    return true;
                }
                tg::tap();
                self.turn += 1;
                self.notice = None;
                self.offers.clear();
                self.asked.clear();
                let turn = self.turn;
                // "Look at this https://…" pasted from a shop app
                let url = q.split_whitespace().map(|w| safe_url(w, 1200)).find(|u| !u.is_empty());
                if let Some(url) = url {
                    self.busy = true;
                    self.draft = Item { url: url.clone(), ..self.new_item() };
                    ctx.link().send_future(async move { Msg::Found(turn, net::page(&url).await) });
                } else {
                    self.asked = q.clone();
                    self.busy = true;
                    self.pending = 1;
                    let (country, key, query) = (self.country(), self.key().to_string(), q.clone());
                    ctx.link().send_future(async move { Msg::Offers(turn, net::steam(&query, country).await) });
                    if net::has_ikea(country) {
                        self.pending += 1;
                        let query = q.clone();
                        ctx.link().send_future(async move { Msg::Offers(turn, net::ikea(&query, country).await) });
                    }
                    if !key.is_empty() {
                        self.pending += 1;
                        ctx.link().send_future(async move { Msg::Offers(turn, net::google(&q, country, &key).await) });
                    }
                }
            }
            Msg::Found(turn, reply) if turn == self.turn => {
                self.busy = false;
                let mut item = self.draft.clone();
                let guess = title_from_url(&item.url);
                match reply {
                    Ok(mut page) => {
                        // Without a price it is usually a stub titled with the shop name.
                        if page.price.is_none() && page.title.chars().count() < 20 {
                            page.title = guess.unwrap_or_default();
                        }
                        self.notice = page.price.is_none().then_some(tr::NO_PRICE);
                        item.title = page.title;
                        item.image = page.image;
                        item.price = page.price;
                        item.currency = page.currency.unwrap_or(item.currency);
                    }
                    Err(_) => {
                        item.title = guess.unwrap_or_default();
                        self.notice = Some(tr::NO_NET);
                    }
                }
                self.open_form(item);
            }
            Msg::Offers(turn, reply) if turn == self.turn => {
                self.pending = self.pending.saturating_sub(1);
                self.busy = self.pending > 0;
                match reply {
                    Ok(list) => self.offers.extend(list),
                    // Only Google asks for a key. Another shop being down is not worth a message.
                    Err(Fail::Key) if !self.key().is_empty() => self.notice = Some(tr::BAD_KEY),
                    Err(_) => {}
                }
                if !self.busy && self.offers.is_empty() && self.notice.is_none() {
                    self.notice = Some(if self.key().is_empty() { tr::NO_FREE_RESULTS } else { tr::NO_RESULTS });
                }
            }
            Msg::Found(..) | Msg::Offers(..) => return false,
            Msg::Pick(i) => {
                let Some(o) = self.offers.get(i).cloned() else { return false };
                self.notice = None;
                self.open_form(Item { title: o.title, url: o.url, image: o.image, price: Some(o.price), currency: o.currency, ..Default::default() });
            }
            Msg::Manual => {
                self.notice = None;
                let text = self.query.trim();
                let url = text.split_whitespace().map(|w| safe_url(w, 1200)).find(|u| !u.is_empty()).unwrap_or_default();
                let title = if url.is_empty() { text.into() } else { title_from_url(&url).unwrap_or_default() };
                self.open_form(Item { title, url, ..self.new_item() });
            }
            Msg::Photo(file) => {
                self.busy = true;
                let turn = self.turn;
                ctx.link().send_future(async move { Msg::PhotoReady(turn, photo::shrink(file).await) });
            }
            Msg::PhotoReady(turn, image) => {
                if turn != self.turn {
                    return false;
                }
                self.busy = false;
                match image {
                    Some(i) => self.draft.image = i,
                    None => self.say(ctx, self.t(tr::PHOTO_FAILED).into()),
                }
            }
            Msg::PhotoRemove => self.draft.image.clear(),
            Msg::Set(field, v) => match field {
                Field::Title => self.draft.title = v,
                Field::Url => self.draft.url = v,
                Field::Price => self.price = v,
                Field::Currency => self.draft.currency = v,
                Field::Goal => self.goal = v,
                Field::Note => self.draft.note = v,
            },
            Msg::Favourite => self.draft.favourite = !self.draft.favourite,
            Msg::Save => {
                if self.draft.title.trim().is_empty() || !self.loaded || self.busy {
                    return false;
                }
                tg::tap();
                let mut item = std::mem::take(&mut self.draft);
                item.goal = money::parse_amount(&self.goal);
                let old = self.items.iter().find(|i| i.id == item.id).cloned();
                let currency = std::mem::take(&mut item.currency);
                item.currency = old.map_or(currency.clone(), |o| o.currency);
                match money::parse_amount(&self.price) {
                    Some(p) => item.record(p, &currency, (now() / DAY) as u32),
                    None => {
                        item.price = None;
                        item.currency = currency;
                    }
                }
                if item.id == 0 {
                    item.id = now() as u64;
                }
                let item = item.clean();
                for (n, part) in item.pack().1.into_iter().enumerate() {
                    self.write(ctx, photo_key(item.id, n), part);
                }
                self.write_item(ctx, &item);
                self.items.retain(|i| i.id != item.id);
                self.tab = if item.done { Tab::Done } else { Tab::Want };
                self.items.push(item);
                sort(&mut self.items);
                self.sheet = Sheet::Closed;
                self.touch(ctx);
            }
            Msg::Delete => {
                if !self.confirm {
                    self.confirm = true;
                    return true;
                }
                let id = self.draft.id;
                let photos = self.items.iter().find(|i| i.id == id).map_or(0, |i| i.pack().1.len());
                self.items.retain(|i| i.id != id);
                self.sheet = Sheet::Closed;
                self.touch(ctx);
                let link = ctx.link().clone();
                spawn_local(async move {
                    for n in 0..photos {
                        let _ = tg::remove(photo_key(id, n)).await;
                    }
                    if tg::remove(format!("i{id}")).await.is_err() {
                        link.send_message(Msg::Toast(tr::SAVE_FAILED));
                    }
                });
            }
            Msg::Done(id) => {
                tg::tap();
                if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
                    i.done = !i.done;
                    let i = i.clone();
                    self.write_item(ctx, &i);
                    self.touch(ctx);
                }
            }
            Msg::Refresh => {
                let list: Vec<_> = self.items.iter().filter(|i| !i.done && !i.url.is_empty()).map(|i| (i.id, i.url.clone())).collect();
                if list.is_empty() || self.refresh.is_some() {
                    return false;
                }
                self.refresh = Some((0, list.len(), 0));
                let link = ctx.link().clone();
                spawn_local(async move {
                    for (n, (id, url)) in list.into_iter().enumerate() {
                        if n > 0 {
                            net::sleep(PAUSE).await;
                        }
                        link.send_message(Msg::Refreshed(id, net::page(&url).await));
                    }
                    link.send_message(Msg::RefreshEnd);
                });
            }
            Msg::Refreshed(id, reply) => {
                let found = reply.ok().and_then(|p| Some((p.price?, p.currency)));
                if let Some(r) = &mut self.refresh {
                    r.0 += 1;
                    r.2 += found.is_none() as usize;
                }
                let item = self.items.iter_mut().find(|i| i.id == id);
                if let (Some(item), Some((price, currency))) = (item, found) {
                    let currency = currency.unwrap_or_else(|| item.currency.clone());
                    item.record(price, &currency, (now() / DAY) as u32);
                    let item = item.clone();
                    self.write_item(ctx, &item);
                }
            }
            Msg::RefreshEnd => {
                self.touch(ctx);
                let failed = self.refresh.take().map_or(0, |r| r.2);
                let mut text = self.t(tr::REFRESHED).to_string();
                if failed > 0 {
                    text += &format!(" · {}: {failed}", self.t(tr::SKIPPED));
                }
                self.say(ctx, text);
            }
            Msg::Country(c) => {
                self.settings.country = c;
                self.write_settings(ctx);
            }
            Msg::Currency(c) => {
                self.settings.currency = c;
                self.write_settings(ctx);
            }
            Msg::Lang(l) => {
                self.settings.lang = l;
                self.write_settings(ctx);
            }
            Msg::Key(k) => {
                let k = k.trim();
                if !k.is_empty() && !is_key(k) {
                    self.say(ctx, self.t(tr::NOT_A_KEY).into());
                    return true;
                }
                self.settings.key = k.into();
                self.write_settings(ctx);
                self.touch(ctx);
                if !k.is_empty() {
                    let (key, country) = (k.to_string(), self.country());
                    ctx.link().send_future(async move { Msg::KeyChecked(net::google("lego", country, &key).await.map(drop)) });
                }
            }
            Msg::KeyChecked(reply) => {
                let text = match reply {
                    Ok(()) => tr::KEY_WORKS,
                    Err(Fail::Key) => tr::BAD_KEY,
                    Err(Fail::Network) => tr::NO_NET,
                };
                self.say(ctx, self.t(text).into());
            }
            Msg::ShareKey => {
                self.settings.share_key = !self.settings.share_key;
                self.write_settings(ctx);
                self.touch(ctx);
            }
            Msg::Share => {
                let link = format!("{}#w={}", page_address(), share::encode(&self.settings.name, &self.items));
                if link.len() > share::MAX_LINK {
                    self.say(ctx, self.t(tr::TOO_LONG).into());
                } else {
                    self.send(ctx, &link, tr::SHARE_TEXT);
                }
            }
            Msg::NewGroup => {
                self.invite = None;
                self.group_name.clear();
                self.sheet = Sheet::Group;
            }
            Msg::GroupName(v) => self.group_name = v,
            Msg::PasteInvite(text) => {
                let Some(group) = Group::from_text(&text) else {
                    if !text.trim().is_empty() {
                        self.say(ctx, self.t(tr::BAD_INVITE).into());
                    }
                    return true;
                };
                let topic = group.topic();
                if self.groups.iter().any(|g| g.topic() == topic) {
                    self.sheet = Sheet::Closed;
                    ctx.link().send_message(Msg::OpenGroup(Some(topic)));
                } else {
                    self.invite = Some(group);
                }
            }
            Msg::MyName(v) => self.settings.name = v.chars().take(40).collect(),
            Msg::Join => {
                if self.settings.name.trim().is_empty() || !self.loaded {
                    return false;
                }
                let group = match self.invite.take() {
                    Some(g) => g,
                    None if self.group_name.trim().is_empty() => return false,
                    None => Group::new(relay::random(), &self.group_name),
                };
                if self.me.is_none() {
                    let me = relay::random();
                    self.me = Some(me);
                    self.write(ctx, "m".into(), serde_json::to_string(&me).unwrap_or_default());
                }
                self.write_settings(ctx);
                self.write_group(ctx, &group);
                self.sync(ctx, &group, true, false);
                self.open = Some(group.topic());
                self.groups.push(group);
                self.sheet = Sheet::Closed;
                self.tab = Tab::Groups;
                self.poll(ctx);
            }
            Msg::Who(who) => self.who = who,
            Msg::OpenGroup(topic) => {
                self.who = None;
                self.confirm = false;
                self.open = topic;
                self.poll_turn += 1;
                if let Some(g) = self.opened().cloned() {
                    self.sync(ctx, &g, false, false);
                    self.poll(ctx);
                }
            }
            Msg::Invite => {
                let Some(link) = self.opened().map(invite_link) else { return false };
                self.send(ctx, &link, tr::INVITE_TEXT);
            }
            Msg::Leave => {
                if !self.confirm {
                    self.confirm = true;
                    return true;
                }
                let Some(group) = self.opened().cloned() else { return false };
                self.sync(ctx, &group, true, true);
                let topic = group.topic();
                self.groups.retain(|g| *g != group);
                self.members.remove(&topic);
                self.open = None;
                self.confirm = false;
                let link = ctx.link().clone();
                spawn_local(async move {
                    if tg::remove(format!("g{}", &topic[..16])).await.is_err() {
                        link.send_message(Msg::Toast(tr::SAVE_FAILED));
                    }
                });
            }
            Msg::Give(owner, id) => {
                tg::tap();
                let Some(topic) = self.open.clone() else { return false };
                let Some(g) = self.groups.iter_mut().find(|g| g.topic() == topic) else { return false };
                g.toggle((owner, id));
                let g = g.clone();
                self.write_group(ctx, &g);
                self.sync(ctx, &g, true, false);
            }
            Msg::Push(turn) => {
                if turn == self.push_turn {
                    for g in self.groups.clone() {
                        self.sync(ctx, &g, true, false);
                    }
                }
                return false;
            }
            Msg::Poll(turn) => {
                if turn == self.poll_turn {
                    let hidden = web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.hidden());
                    if let Some(g) = self.opened().cloned() {
                        if !hidden {
                            self.sync(ctx, &g, false, false);
                        }
                        self.poll(ctx);
                    }
                }
                return false;
            }
            Msg::Synced(topic, published, reply) => {
                let Some(g) = self.groups.iter().find(|g| g.topic() == topic) else { return false };
                if reply.answered > 0 {
                    self.members.insert(topic, g.members(&reply.events));
                }
                if reply.answered == 0 || (published && reply.saved == 0) {
                    self.say(ctx, self.t(tr::NO_SYNC).into());
                }
            }
            Msg::Toast(text) => self.say(ctx, self.t(text).into()),
            Msg::HideToast(turn) => {
                if turn != self.toast_turn {
                    return false;
                }
                self.toast = None;
            }
            Msg::Open(url) => {
                tg::open(&url);
                return false;
            }
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        if let Some(shared) = &self.shared {
            return self.view_shared(ctx, shared);
        }
        if let Some(group) = self.opened() {
            return self.view_group(ctx, group);
        }
        let link = ctx.link();
        let show_done = self.tab == Tab::Done;
        let list: Vec<_> = self.items.iter().filter(|i| self.tab != Tab::Groups && i.done == show_done).collect();
        let wanted = self.items.iter().filter(|i| !i.done);
        let total = money::total(wanted.clone().filter_map(|i| Some((i.price?, i.currency.as_str()))), self.currency(), &self.rates);
        let tab = |tab: Tab, name: Text| {
            let count = match tab {
                Tab::Groups => self.groups.len(),
                _ => self.items.iter().filter(|i| i.done == (tab == Tab::Done)).count(),
            };
            html! {
                <button class="tab" aria-pressed={(self.tab == tab).to_string()} onclick={link.callback(move |_| Msg::Tab(tab))}>
                    { self.t(name) }<span>{ count }</span>
                </button>
            }
        };
        html! {
            <>
            <header>
                <div class="bar">
                    <h1>{ self.t(tr::TITLE) }</h1>
                    <button class="round" aria-label={self.t(tr::SHARE)} title={self.t(tr::SHARE)} disabled={wanted.count() == 0} onclick={link.callback(|_| Msg::Share)}>
                        { icon("M12 15V4m0 0L8 8m4-4 4 4M5 13v6h14v-6") }
                    </button>
                    <button class="round" aria-label={self.t(tr::SETTINGS)} title={self.t(tr::SETTINGS)} onclick={link.callback(|_| Msg::OpenSettings)}>
                        { icon("M4 7h9m5 0h2M4 17h2m5 0h9M13 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M6 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0") }
                    </button>
                </div>
                <p class="left">{ self.t(tr::LEFT) }</p>
                <div class="sum"><p class="total">{ if self.loaded { total } else { "…".into() } }</p>{ self.view_currencies(ctx) }</div>
            </header>
            <nav>
                { tab(Tab::Want, tr::WANT) }
                { tab(Tab::Done, tr::DONE) }
                { tab(Tab::Groups, tr::GROUPS) }
            </nav>
            <main>
                if !show_done && list.iter().any(|i| !i.url.is_empty()) {
                    <button class="text refresh" disabled={self.refresh.is_some()} onclick={link.callback(|_| Msg::Refresh)}>
                        { match self.refresh { Some((n, all, _)) => format!("{n} / {all}"), None => self.t(tr::REFRESH).into() } }
                    </button>
                }
                if self.tab == Tab::Groups { { self.view_groups(ctx) } }
                if self.loaded && list.is_empty() && self.tab != Tab::Groups {
                    <div class="empty">
                        { blank_tag() }
                        if show_done {
                            <p>{ self.t(tr::EMPTY_DONE) }</p>
                        } else {
                            <h2>{ self.t(tr::EMPTY) }</h2>
                            <p>{ self.t(tr::EMPTY_HINT) }</p>
                        }
                    </div>
                }
                { for list.iter().map(|i| self.view_item(ctx, i)) }
            </main>
            <footer><button class="primary" disabled={!self.loaded} onclick={ let groups = self.tab == Tab::Groups; link.callback(move |_| if groups { Msg::NewGroup } else { Msg::Add }) }>
                { self.t(if self.tab == Tab::Groups { tr::GROUP_ADD } else { tr::ADD }) }
            </button></footer>
            { self.view_sheet(ctx) }
            { self.view_toast() }
            </>
        }
    }
}

fn icon(path: &'static str) -> Html {
    html! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg> }
}

/// An empty price tag on a string.
fn blank_tag() -> Html {
    html! { <svg class="blank" viewBox="0 0 96 64" aria-hidden="true"><path d="M2 14c10-14 22-8 28 14" /><path class="paper" d="M34 14h52a6 6 0 0 1 6 6v32a6 6 0 0 1-6 6H34L20 44V28z" /><circle cx="33" cy="36" r="4" /></svg> }
}

fn heart() -> Html {
    icon("M12 20s-7.500-4.600-7.500-10A4.200 4.200 0 0 1 12 7.400 4.200 4.200 0 0 1 19.500 10c0 5.400-7.500 10-7.500 10z")
}

fn picture(url: &str, title: &str) -> Html {
    let letter: String = title.chars().find(|c| c.is_alphanumeric()).into_iter().flat_map(char::to_uppercase).collect();
    html! {
        <div class="pic" aria-hidden="true">{ letter }
            if !url.is_empty() { <img src={url.to_string()} alt="" loading="lazy" referrerpolicy="no-referrer" onerror={Callback::from(hide_broken)} /> }
        </div>
    }
}

impl App {
    fn view_item(&self, ctx: &Context<Self>, i: &Item) -> Html {
        let (id, url) = (i.id, i.url.clone());
        html! {
            <article key={id.to_string()}>
                <button class="body" onclick={ctx.link().callback(move |_| Msg::Edit(id))}>
                    { picture(&i.image, &i.title) }
                    <div class="info">
                        <h3>if i.favourite { { heart() } }{ &i.title }</h3>
                        if i.price.is_some() {
                            <p class="price">{ self.price_tag(i, i.done) }
                                if let Some(c) = i.change() {
                                    <span class={if c < 0 { "down" } else { "up" }}>{ format!("{}{}%, {} {}", if c < 0 { "−" } else { "+" }, c.abs(), self.t(tr::WAS), money::format(i.history[0].1, &i.currency)) }</span>
                                }
                            </p>
                        }
                        if i.goal_reached() && !i.done { <p class="hit">{ self.t(tr::GOAL_HIT) }</p> }
                        if !i.note.is_empty() { <p class="note">{ &i.note }</p> }
                    </div>
                </button>
                <div class="actions">
                    if !url.is_empty() { <button class="text" onclick={ctx.link().callback(move |_| Msg::Open(url.clone()))}>{ self.t(tr::OPEN) }</button> }
                    <button class="text" onclick={ctx.link().callback(move |_| Msg::Done(id))}>{ self.t(if i.done { tr::MARK_WANT } else { tr::MARK_DONE }) }</button>
                </div>
            </article>
        }
    }

    fn view_shared(&self, ctx: &Context<Self>, s: &Shared) -> Html {
        html! {
            <>
            <header>
                <h1>{ if s.owner.is_empty() { self.t(tr::SHARED_BY).to_string() } else { format!("{}: {}", self.t(tr::SHARED_BY), s.owner) } }</h1>
                <p class="left">{ self.t(tr::SHARED_NOTE) }</p>
            </header>
            <main class="shared">
                { for s.items.iter().map(|i| { let url = i.url.clone(); html! {
                    <article>
                        <div class="body">
                            { picture("", &i.title) }
                            <div class="info"><h3>if i.favourite { { heart() } }{ &i.title }</h3>
                                if i.price.is_some() { <p class="price">{ self.price_tag(i, false) }</p> }
                                if !i.note.is_empty() { <p class="note">{ &i.note }</p> }
                            </div>
                        </div>
                        if !url.is_empty() { <div class="actions"><button class="text" onclick={ctx.link().callback(move |_| Msg::Open(url.clone()))}>{ self.t(tr::OPEN) }</button></div> }
                    </article>
                }})}
            </main>
            </>
        }
    }

    fn view_toast(&self) -> Html {
        html! { if let Some(t) = &self.toast { <div class="toast" role="status">{ t }</div> } }
    }

    fn view_groups(&self, ctx: &Context<Self>) -> Html {
        if self.groups.is_empty() {
            return html! { <div class="empty">{ blank_tag() }<h2>{ self.t(tr::GROUPS_EMPTY) }</h2><p>{ self.t(tr::GROUPS_HINT) }</p></div> };
        }
        html! {
            <ul class="groups">{ for self.groups.iter().map(|g| {
                let topic = g.topic();
                let names = self.members.get(&topic).map(|m| m.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "));
                html! { <li key={topic.clone()}><button onclick={ctx.link().callback(move |_| Msg::OpenGroup(Some(topic.clone())))}>
                    <span class="info"><span class="name">{ &g.name }</span><span class="shop">{ names.unwrap_or_else(|| self.t(tr::SYNCING).into()) }</span></span>
                    { icon("M9 5l7 7-7 7") }
                </button></li> }
            })}</ul>
        }
    }

    fn view_group(&self, ctx: &Context<Self>, group: &Group) -> Html {
        let link = ctx.link();
        let me = self.me.map(|m| group.my_id(&m)).unwrap_or_default();
        let members = self.members.get(&group.topic());
        // Our own list comes from this device: it is always the newest. It goes last.
        let mine = Member { id: me.clone(), name: self.settings.name.clone(), items: self.items.iter().filter(|i| !i.done).cloned().collect(), gifts: Vec::new(), key: String::new() };
        let people: Vec<&Member> = members.into_iter().flatten().filter(|m| m.id != me).chain([&mine]).collect();
        // Everybody sees the same colours: they follow the ids, not the order on screen.
        let mut ids: Vec<&str> = people.iter().map(|m| m.id.as_str()).collect();
        ids.sort_unstable();
        let colour = |m: &Member| format!("who-{}", ids.iter().position(|i| *i == m.id).unwrap_or(0) % 5);
        let together = people.len() > 1;
        let who = self.who.as_ref().filter(|w| people.iter().any(|m| m.id == **w));
        html! {
            <>
            <header><div class="bar group">
                <button class="round" aria-label={self.t(tr::BACK)} onclick={link.callback(|_| Msg::OpenGroup(None))}>{ icon("M15 5l-7 7 7 7") }</button>
                <h1>{ &group.name }</h1>
            </div></header>
            <main>
                if together {
                    <div class="people">{ for people.iter().map(|m| {
                        let on = who == Some(&m.id);
                        let next = (!on).then(|| m.id.clone());
                        html! { <button class={colour(m)} aria-pressed={on.to_string()} onclick={link.callback(move |_| Msg::Who(next.clone()))}>
                            { if m.id == me { self.t(tr::YOU) } else { &m.name } }<span>{ m.items.len() }</span>
                        </button> }
                    })}</div>
                }
                { match members {
                    None => html! { <p class="wait" role="status">{ self.t(tr::SYNCING) }</p> },
                    Some(_) if !together => html! { <p class="notice">{ self.t(tr::ALONE) }</p> },
                    Some(_) => html! {},
                }}
                { for people.iter().filter(|m| who.is_none_or(|w| *w == m.id)).map(|m| {
                    let own = m.id == me;
                    let sum = money::total(m.items.iter().filter_map(|i| Some((i.price?, i.currency.as_str()))), self.currency(), &self.rates);
                    html! {
                        <section key={m.id.clone()} class={classes!("member", colour(m))}>
                            <div class="owner">
                                <h2>{ if own { self.t(tr::YOU_WANT).into() } else { format!("{} {}", m.name, self.t(tr::WANTS)) } }</h2>
                                if m.items.iter().any(|i| i.price.is_some()) { <span>{ sum }</span> }
                            </div>
                            if own { <p class="hint">{ self.t(tr::SURPRISE) }</p> }
                            if m.items.is_empty() { <p class="hint">{ self.t(tr::NO_WISHES) }</p> }
                            { for m.items.iter().map(|i| self.view_gift(ctx, group, &me, members.map_or(&[][..], |m| m), m, i)) }
                        </section>
                    }
                })}
                <div class="leave">
                    if together { <button class="text" onclick={link.callback(|_| Msg::Invite)}>{ self.t(tr::INVITE) }</button> }
                    <button class="text danger" onclick={link.callback(|_| Msg::Leave)}>{ self.t(if self.confirm { tr::LEAVE_SURE } else { tr::LEAVE }) }</button>
                </div>
            </main>
            <footer>if together {
                <button class="primary" onclick={link.callback(|_| Msg::Add)}>{ self.t(tr::ADD) }</button>
            } else {
                <button class="primary" onclick={link.callback(|_| Msg::Invite)}>{ self.t(tr::INVITE) }</button>
            }</footer>
            { self.view_sheet(ctx) }
            { self.view_toast() }
            </>
        }
    }

    fn view_gift(&self, ctx: &Context<Self>, group: &Group, me: &str, all: &[Member], owner: &Member, i: &Item) -> Html {
        let own = owner.id == me;
        let mine = !own && group.gifts.iter().any(|(o, id)| *o == owner.id && *id == i.id);
        // Never spoil the surprise on our own list.
        let others = if own { String::new() } else { givers(all, me, &owner.id, i.id).join(", ") };
        let (url, gift) = (i.url.clone(), (owner.id.clone(), i.id));
        html! {
            <article key={i.id.to_string()}>
                <div class="body">
                    { picture(&i.image, &i.title) }
                    <div class="info">
                        <h3>if i.favourite { { heart() } }{ &i.title }</h3>
                        if i.price.is_some() { <p class="price">{ self.price_tag(i, mine || !others.is_empty()) }</p> }
                        if mine { <p class="hit">{ self.t(tr::YOU_GIVE) }</p> }
                        if !others.is_empty() { <p class="note">{ format!("{} {others}", self.t(tr::GIVES)) }</p> }
                        if !i.note.is_empty() { <p class="note">{ &i.note }</p> }
                    </div>
                </div>
                <div class="actions">
                    if !url.is_empty() { <button class="text" onclick={ctx.link().callback(move |_| Msg::Open(url.clone()))}>{ self.t(tr::OPEN) }</button> }
                    if !own && (mine || others.is_empty()) {
                        <button class="text" onclick={ctx.link().callback(move |_| Msg::Give(gift.0.clone(), gift.1))}>{ self.t(if mine { tr::UNGIVE } else { tr::GIVE }) }</button>
                    }
                </div>
            </article>
        }
    }

    fn view_join(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let text = |f: fn(String) -> Msg| link.callback(move |e: InputEvent| f(e.target_unchecked_into::<HtmlInputElement>().value()));
        let ready = !self.settings.name.trim().is_empty() && (self.invite.is_some() || !self.group_name.trim().is_empty());
        html! {
            <form onsubmit={link.callback(|e: SubmitEvent| { e.prevent_default(); Msg::Join })}>
                if let Some(g) = &self.invite {
                    <p class="title">{ &g.name }</p>
                } else {
                    <label>{ self.t(tr::PASTE_INVITE) }<input type="text" autocomplete="off" placeholder="https://t.me/…" oninput={text(Msg::PasteInvite)} /></label>
                    <h3 class="or">{ self.t(tr::OR_NEW) }</h3>
                    <label>{ self.t(tr::GROUP_NAME) }<input type="text" maxlength="40" value={self.group_name.clone()} oninput={text(Msg::GroupName)} /></label>
                }
                <label>{ self.t(tr::MY_NAME) }<input type="text" maxlength="40" value={self.settings.name.clone()} oninput={text(Msg::MyName)} /></label>
                <p class="hint">{ self.t(tr::JOIN_NOTE) }</p>
                <button class="primary" disabled={!ready}>{ self.t(if self.invite.is_some() { tr::JOIN } else { tr::NEW_GROUP }) }</button>
            </form>
        }
    }

    fn view_sheet(&self, ctx: &Context<Self>) -> Html {
        let (title, body) = match self.sheet {
            Sheet::Closed => return html! {},
            Sheet::Search => (tr::ADD, self.view_search(ctx)),
            Sheet::Form => (if self.draft.id == 0 { tr::ADD } else { tr::EDIT }, self.view_form(ctx)),
            Sheet::Settings => (tr::SETTINGS, self.view_settings(ctx)),
            Sheet::Group => (if self.invite.is_some() { tr::JOIN } else { tr::GROUPS }, self.view_join(ctx)),
        };
        html! {
            <div class="shade" onclick={ctx.link().callback(|_| Msg::Close)}>
                <section class="sheet" role="dialog" aria-modal="true" aria-label={self.t(title)} onclick={|e: MouseEvent| e.stop_propagation()}>
                    <div class="bar"><h2>{ self.t(title) }</h2>
                        <button class="round" aria-label={self.t(tr::CLOSE)} onclick={ctx.link().callback(|_| Msg::Close)}>{ icon("M6 6l12 12M18 6 6 18") }</button>
                    </div>
                    { body }
                </section>
            </div>
        }
    }

    fn view_currencies(&self, ctx: &Context<Self>) -> Html {
        let choose = ctx.link().callback(|e: Event| Msg::Currency(e.target_unchecked_into::<HtmlSelectElement>().value()));
        html! {
            <select aria-label={self.t(tr::CURRENCY)} title={self.t(tr::CURRENCY)} onchange={choose}>
                { for money::MAIN.iter().map(|c| html! { <option value={*c} selected={*c == self.currency()}>{ format!("{} {c}", money::symbol(c)) }</option> }) }
            </select>
        }
    }

    fn view_countries(&self, ctx: &Context<Self>) -> Html {
        let choose = ctx.link().callback(|e: Event| Msg::Country(e.target_unchecked_into::<HtmlSelectElement>().value()));
        html! {
            <select aria-label={self.t(tr::COUNTRY)} onchange={choose}>
                { for COUNTRIES.iter().zip(tr::COUNTRY_NAMES).map(|(c, name)| html! {
                    <option value={c.code} selected={c.code == self.country().code}>{ self.t(name) }</option>
                })}
            </select>
        }
    }

    fn view_search(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let submit = link.callback(|e: SubmitEvent| { e.prevent_default(); Msg::Find });
        html! {
            <>
            <form class="find" onsubmit={submit}>
                <input type="text" enterkeyhint="search" autocomplete="off" aria-label={self.t(tr::QUERY)} placeholder={self.t(tr::QUERY)} value={self.query.clone()}
                    oninput={link.callback(|e: InputEvent| Msg::Query(e.target_unchecked_into::<HtmlInputElement>().value()))} />
                <button class="primary" disabled={self.busy || self.query.trim().is_empty()}>{ self.t(tr::FIND) }</button>
            </form>
            <button class="text by-hand" onclick={link.callback(|_| Msg::Manual)}>{ self.t(tr::MANUAL) }</button>
            if self.busy { <p class="wait" role="status">{ self.t(tr::SEARCHING) }</p> }
            if let Some(n) = self.notice { <p class="notice" role="status">{ self.t(n) }</p> }
            if !self.offers.is_empty() {
                <ul class="offers">{ for self.offers.iter().enumerate().map(|(n, o)| html! {
                    <li><button onclick={link.callback(move |_| Msg::Pick(n))}>
                        { picture(&o.image, &o.title) }
                        <span class="info"><span class="name">{ &o.title }</span><span class="shop">{ &o.shop }</span></span>
                        <b>{ money::format(o.price, &o.currency) }{ self.about(o.price, &o.currency) }</b>
                    </button></li>
                })}</ul>
            }
            if self.key().is_empty() {
                <div class="more"><p>{ self.t(tr::FREE_SEARCH) }</p><button class="text" onclick={link.callback(|_| Msg::OpenSettings)}>{ self.t(tr::CONNECT) }</button></div>
            }
            <div class="row"><h3>{ self.t(tr::SHOPS) }</h3>{ self.view_countries(ctx) }</div>
            if self.asked.is_empty() {
                <p class="hint">{ self.t(tr::SHOPS_HINT) }</p>
            } else {
                <div class="shops">{ for shops::links(self.country(), &self.asked).into_iter().map(|(name, url)| html! {
                    <button onclick={link.callback(move |_| Msg::Open(url.clone()))}>{ name }</button>
                })}</div>
                <p class="hint">{ self.t(tr::SHOPS_HINT) }</p>
            }
            </>
        }
    }

    fn view_form(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        let text = |f: fn(String) -> Msg| link.callback(move |e: InputEvent| f(e.target_unchecked_into::<HtmlInputElement>().value()));
        let known = money::CURRENCIES.contains(&self.draft.currency.as_str());
        let submit = link.callback(|e: SubmitEvent| { e.prevent_default(); Msg::Save });
        html! {
            <form onsubmit={submit}>
                if let Some(n) = self.notice { <p class="notice" role="status">{ self.t(n) }</p> }
                <div class="head">
                    { picture(&self.draft.image, &self.draft.title) }
                    <label class="grow">{ self.t(tr::NAME) }<input type="text" maxlength="200" value={self.draft.title.clone()} oninput={text(|v| Msg::Set(Field::Title, v))} /></label>
                </div>
                <div class="photo">
                    <label class="text">{ self.t(if self.draft.image.is_empty() { tr::PHOTO } else { tr::PHOTO_CHANGE }) }
                        <input type="file" accept="image/*" onchange={link.batch_callback(|e: Event| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            let file = input.files().and_then(|f| f.get(0));
                            input.set_value(""); // the same file can be chosen again
                            file.map(Msg::Photo)
                        })} />
                    </label>
                    if !self.draft.image.is_empty() { <button type="button" class="text" onclick={link.callback(|_| Msg::PhotoRemove)}>{ self.t(tr::PHOTO_REMOVE) }</button> }
                </div>
                <div class="pair">
                    <label class="grow">{ self.t(tr::PRICE) }<input type="text" inputmode="decimal" value={self.price.clone()} oninput={text(|v| Msg::Set(Field::Price, v))} /></label>
                    <select aria-label={self.t(tr::PRICE)} onchange={link.callback(|e: Event| Msg::Set(Field::Currency, e.target_unchecked_into::<HtmlSelectElement>().value()))}>
                        if !known { <option selected=true>{ &self.draft.currency }</option> }
                        { for money::CURRENCIES.iter().map(|c| html! { <option value={*c} selected={*c == self.draft.currency}>{ money::symbol(c) }</option> }) }
                    </select>
                </div>
                <label>{ self.t(tr::GOAL) }<input type="text" inputmode="decimal" value={self.goal.clone()} oninput={text(|v| Msg::Set(Field::Goal, v))} /></label>
                <label>{ self.t(tr::LINK) }<input type="url" value={self.draft.url.clone()} oninput={text(|v| Msg::Set(Field::Url, v))} /></label>
                <label>{ self.t(tr::NOTE) }<textarea rows="2" maxlength="400" value={self.draft.note.clone()}
                    oninput={link.callback(|e: InputEvent| Msg::Set(Field::Note, e.target_unchecked_into::<HtmlTextAreaElement>().value()))} /></label>
                <button type="button" class="star" aria-pressed={self.draft.favourite.to_string()} onclick={link.callback(|_| Msg::Favourite)}>
                    { heart() }{ self.t(tr::FAVOURITE) }
                </button>
                <button class="primary" disabled={self.draft.title.trim().is_empty() || self.busy}>{ self.t(tr::SAVE) }</button>
                if self.draft.id != 0 {
                    <button type="button" class="text danger" onclick={link.callback(|_| Msg::Delete)}>{ self.t(if self.confirm { tr::DELETE_SURE } else { tr::DELETE }) }</button>
                }
            </form>
        }
    }

    fn view_settings(&self, ctx: &Context<Self>) -> Html {
        let link = ctx.link();
        html! {
            <form onsubmit={|e: SubmitEvent| e.prevent_default()}>
                <label>{ self.t(tr::COUNTRY) }{ self.view_countries(ctx) }</label>
                <label>{ self.t(tr::CURRENCY) }{ self.view_currencies(ctx) }</label>
                <label>{ self.t(tr::LANGUAGE) }
                    <select onchange={link.callback(|e: Event| Msg::Lang(e.target_unchecked_into::<HtmlSelectElement>().value()))}>
                        { for tr::LANGS.iter().zip(["Русский", "English", "Українська"]).map(|(l, n)| html! { <option value={*l} selected={*l == self.settings.lang}>{ n }</option> }) }
                    </select>
                </label>
                <label>{ self.t(tr::KEY) }
                    <input type="password" autocomplete="off" value={self.settings.key.clone()} onchange={link.callback(|e: Event| Msg::Key(e.target_unchecked_into::<HtmlInputElement>().value()))} />
                </label>
                if !self.settings.key.is_empty() {
                    <button type="button" class="check" role="switch" aria-checked={self.settings.share_key.to_string()} onclick={link.callback(|_| Msg::ShareKey)}>
                        <span class="knob"></span>{ self.t(tr::SHARE_KEY) }
                    </button>
                } else if !self.key().is_empty() {
                    <p class="notice">{ self.t(tr::KEY_SHARED) }</p>
                } else {
                    <ol class="hint">{ for tr::KEY_STEPS.iter().map(|s| html! { <li>{ self.t(*s) }</li> }) }</ol>
                    <button type="button" class="text" onclick={link.callback(|_| Msg::Open("https://serper.dev/signup".into()))}>{ self.t(tr::GET_KEY) }</button>
                }
                <p class="hint">{ self.t(tr::KEY_HINT) }</p>
                <p class="hint">{ self.t(tr::PRIVACY) }</p>
            </form>
        }
    }
}
