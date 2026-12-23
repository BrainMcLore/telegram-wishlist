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

impl Item {
    pub fn clean(mut self) -> Self {
        self.title = cut(&self.title, 200);
        self.note = cut(&self.note, 400);
        self.url = safe_url(&self.url, 1200);
        self.image = safe_url(&self.image, 600);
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
    fn unsafe_links_are_dropped() {
        assert_eq!(safe_url("javascript:alert(1)", 99), "");
        assert_eq!(safe_url(" https://x.pl/a ", 99), "https://x.pl/a");
    }
}
