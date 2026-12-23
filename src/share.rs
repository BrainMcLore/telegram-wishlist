//! A list packed into the link itself. The part after `#` never reaches a server.

use crate::item::Item;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};

/// Longer links get cut by messengers.
pub const MAX_LINK: usize = 2000;
const MAX_UNPACKED: usize = 200_000;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    #[serde(rename = "o")]
    pub owner: String,
    #[serde(rename = "l")]
    pub items: Vec<Item>,
}

pub fn encode(owner: &str, items: &[Item]) -> String {
    let items = items
        .iter()
        .filter(|i| !i.done)
        .map(|i| Item { id: 0, image: String::new(), history: Vec::new(), goal: None, ..i.clone() })
        .collect();
    let json = serde_json::to_vec(&Shared { owner: owner.into(), items }).unwrap_or_default();
    URL_SAFE_NO_PAD.encode(miniz_oxide::deflate::compress_to_vec(&json, 10))
}

pub fn decode(text: &str) -> Option<Shared> {
    let packed = URL_SAFE_NO_PAD.decode(text).ok()?;
    let json = miniz_oxide::inflate::decompress_to_vec_with_limit(&packed, MAX_UNPACKED).ok()?;
    let mut shared: Shared = serde_json::from_slice(&json).ok()?;
    shared.owner = shared.owner.chars().take(64).collect();
    shared.items = shared.items.into_iter().map(Item::clean).collect();
    Some(shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_hides_private_fields_and_bought_items() {
        let a = Item { id: 5, title: "Кофемолка".into(), url: "https://a.pl/1".into(), price: Some(99.0), goal: Some(50.0), currency: "PLN".into(), history: vec![(1, 99.0)], ..Default::default() };
        let b = Item { title: "Куплено".into(), done: true, ..Default::default() };
        let s = decode(&encode("Аня", &[a, b])).unwrap();
        assert_eq!((s.owner.as_str(), s.items.len()), ("Аня", 1));
        assert_eq!((s.items[0].goal, s.items[0].history.len(), s.items[0].id), (None, 0, 0));
    }

    #[test]
    fn hostile_links() {
        let bad = Item { title: "x".into(), url: "javascript:alert(1)".into(), ..Default::default() };
        assert_eq!(decode(&encode("", &[bad])).unwrap().items[0].url, "");
        assert!(decode("%%%").is_none() && decode("").is_none());
        let bomb = URL_SAFE_NO_PAD.encode(miniz_oxide::deflate::compress_to_vec(&vec![b' '; 5_000_000], 10));
        assert!(decode(&bomb).is_none());
    }

    #[test]
    fn ten_typical_items_fit_in_a_link() {
        let items: Vec<_> = (0..10u64).map(|i| Item { title: format!("Sony WH-1000XM{i} słuchawki"), url: format!("https://www.x-kom.pl/p/{}-sluchawki-{i}.html", 700000 + i * 7919), price: Some(1299.0 + i as f64), currency: "PLN".into(), ..Default::default() }).collect();
        assert!(encode("Аня", &items).len() < MAX_LINK - 100);
    }
}
