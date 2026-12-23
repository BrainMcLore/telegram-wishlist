use serde::{Deserialize, Serialize};

/// Short field names: a CloudStorage value is limited to 4096 characters.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    /// Creation time in milliseconds, also the storage key.
    pub id: u64,
    #[serde(rename = "t")]
    pub title: String,
    #[serde(rename = "u", skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(rename = "i", skip_serializing_if = "String::is_empty")]
    pub image: String,
    #[serde(rename = "p", skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    #[serde(rename = "c")]
    pub currency: String,
    #[serde(rename = "g", skip_serializing_if = "Option::is_none")]
    pub goal: Option<f64>,
    #[serde(rename = "n", skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(rename = "f")]
    pub favourite: bool,
    #[serde(rename = "d")]
    pub done: bool,
    /// (day since 1970, price), oldest first
    #[serde(rename = "h", skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<(u32, f64)>,
}

const HISTORY: usize = 20;

fn cut(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// Only web links: lists can come from other people.
pub fn safe_url(s: &str, max: usize) -> String {
    let s = s.trim();
    let web = s.starts_with("https://") || s.starts_with("http://");
    if web && s.len() <= max && !s.contains(|c: char| c.is_whitespace() || c == '{') { s.into() } else { String::new() }
}

const PHOTO: &str = "data:image/jpeg;base64,";
/// Longest photo the user can attach, as a data URL.
pub const MAX_PHOTO: usize = 11_000;
/// CloudStorage takes 4096 characters per value.
const CHUNK: usize = 4_000;

/// A web address or a small photo made by this app.
fn safe_image(s: &str) -> String {
    let base64 = |b: &str| b.bytes().all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c));
    match s.strip_prefix(PHOTO) {
        Some(data) if s.len() <= MAX_PHOTO && base64(data) => s.into(),
        _ => safe_url(s, 600),
    }
}

impl Item {
    pub fn has_photo(&self) -> bool {
        self.image.starts_with(PHOTO)
    }

    /// Splits off a photo that does not fit into one stored value.
    pub fn pack(&self) -> (Self, Vec<String>) {
        if !self.has_photo() {
            return (self.clone(), Vec::new());
        }
        let parts: Vec<String> = self.image.as_bytes().chunks(CHUNK).map(|c| String::from_utf8_lossy(c).into()).collect();
        (Self { image: format!("photo:{}", parts.len()), ..self.clone() }, parts)
    }

    pub fn unpack<'a>(mut self, part: impl Fn(&str) -> Option<&'a String>) -> Self {
        if let Some(n) = self.image.strip_prefix("photo:").and_then(|n| n.parse::<usize>().ok()) {
            let parts: Option<Vec<&str>> = (0..n.min(9)).map(|i| part(&photo_key(self.id, i)).map(String::as_str)).collect();
            self.image = parts.unwrap_or_default().concat();
        }
        self.clean()
    }

    pub fn clean(mut self) -> Self {
        self.title = cut(&self.title, 200);
        self.note = cut(&self.note, 400);
        self.url = safe_url(&self.url, 1200);
        self.image = safe_image(&self.image);
        self.currency = cut(&self.currency, 3).to_uppercase();
        let valid = |p: &f64| p.is_finite() && *p >= 0.0;
        self.price = self.price.filter(valid);
        self.goal = self.goal.filter(|g| valid(g) && *g > 0.0);
        self
    }

    pub fn record(&mut self, price: f64, currency: &str, day: u32) {
        if self.currency != currency {
            self.history.clear();
            self.currency = currency.into();
        }
        self.price = Some(price);
        match self.history.last_mut() {
            Some(last) if last.0 == day => last.1 = price,
            Some(last) if last.1 == price => {}
            _ => self.history.push((day, price)),
        }
        if self.history.len() > HISTORY {
            self.history.remove(1); // keep the first price as the reference
        }
    }

    /// Change against the first known price, in percent.
    pub fn change(&self) -> Option<i32> {
        let (first, now) = (self.history.first()?.1, self.price?);
        let percent = ((now - first) / first * 100.0).round();
        (first > 0.0 && percent != 0.0).then_some(percent as i32)
    }

    pub fn goal_reached(&self) -> bool {
        matches!((self.price, self.goal), (Some(p), Some(g)) if p <= g)
    }
}

pub fn photo_key(id: u64, part: usize) -> String {
    format!("p{id}_{part}")
}

/// Favourites first, then newest.
pub fn sort(items: &mut [Item]) {
    items.sort_by_key(|i| (!i.favourite, std::cmp::Reverse(i.id)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_history() {
        let mut i = Item { currency: "PLN".into(), ..Default::default() };
        i.record(200.0, "PLN", 1);
        i.record(200.0, "PLN", 2);
        assert_eq!((i.history.len(), i.change()), (1, None));
        i.record(150.0, "PLN", 3);
        assert_eq!(i.change(), Some(-25));
        for d in 4..60 {
            i.record(d as f64, "PLN", d);
        }
        assert_eq!((i.history.len(), i.history[0]), (HISTORY, (1, 200.0)));
        i.record(10.0, "EUR", 60);
        assert_eq!((i.history.len(), i.change()), (1, None));
    }

    #[test]
    fn largest_item_fits_cloud_storage() {
        let long = "ї".repeat(5000);
        let url = format!("https://a.b/{}", "x".repeat(1100));
        let mut i = Item { title: long.clone(), note: long, url, image: format!("https://a.b/{}", "y".repeat(500)), ..Default::default() }.clean();
        for d in 0..40 {
            i.record(123456.78 + d as f64, "PLN", 20000 + d);
        }
        assert!(serde_json::to_string(&i).unwrap().chars().count() < 4096);
    }

    #[test]
    fn photo_is_split_and_restored() {
        let i = Item { id: 7, title: "a".into(), image: format!("{PHOTO}{}", "Ab+/".repeat(2500)), ..Default::default() }.clean();
        let (small, parts) = i.pack();
        assert_eq!((small.image.as_str(), parts.len()), ("photo:3", 3));
        assert!(parts.iter().all(|p| p.len() <= 4096));
        let find = |k: &str| parts.get(k.strip_prefix("p7_")?.parse::<usize>().ok()?);
        assert_eq!(small.clone().unpack(find), i);
        assert_eq!(small.unpack(|_| None).image, "");
        assert_eq!(Item { image: format!("{PHOTO}\" onerror=1"), ..Default::default() }.clean().image, "");
        assert_eq!(Item { image: "data:image/svg+xml;base64,AAAA".into(), ..Default::default() }.clean().image, "");
    }

    #[test]
    fn unsafe_links_are_dropped() {
        assert_eq!(safe_url("javascript:alert(1)", 99), "");
        assert_eq!(safe_url(" https://x.pl/a ", 99), "https://x.pl/a");
    }
}
