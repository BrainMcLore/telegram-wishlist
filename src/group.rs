//! Shared groups without a server of our own.
//!
//! Every member keeps one encrypted record on public Nostr relays (kind 30078, app data).
//! The invite link carries the group secret; relays only see ciphertext.

use crate::item::Item;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use k256::schnorr::SigningKey;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const KIND: u32 = 30078;
const MAX_CONTENT: usize = 120_000;
const MAX_UNPACKED: usize = 400_000;
const MAX_MEMBERS: usize = 50;
const MAX_ITEMS: usize = 100;
const MAX_GIFTS: usize = 40;
/// Relays limit a record to about 128 KB. Photos beyond this are left out.
const PHOTO_BUDGET: usize = 80_000;

/// A present somebody has promised to buy: (list owner, item id).
pub type Gift = (String, u64);

fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    parts.iter().for_each(|p| h.update(p));
    h.finalize().into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn name(s: &str) -> String {
    s.trim().chars().filter(|c| !c.is_control()).take(40).collect()
}

/// A group as saved in the user's own storage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    secret: [u8; 16],
    pub name: String,
    #[serde(default)]
    pub gifts: Vec<Gift>,
}

impl Group {
    pub fn new(secret: [u8; 16], title: &str) -> Self {
        Self { secret, name: name(title), gifts: Vec::new() }
    }

    pub fn invite(&self) -> String {
        URL_SAFE_NO_PAD.encode([&self.secret[..], self.name.as_bytes()].concat())
    }

    pub fn from_invite(code: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(code).ok().filter(|b| b.len() <= 200)?;
        let (secret, title) = bytes.split_at_checked(16)?;
        let group = Self::new(secret.try_into().ok()?, std::str::from_utf8(title).ok()?);
        (!group.name.is_empty()).then_some(group)
    }

    /// Finds an invite in pasted text: a bot link, a page link, or a whole message around them.
    pub fn from_text(text: &str) -> Option<Self> {
        ["startapp=g", "#g=", "&g="].iter().find_map(|mark| {
            let rest = text.split_once(mark)?.1;
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
            Self::from_invite(&rest[..end])
        })
    }

    /// What relays index the records by. The secret cannot be derived from it.
    pub fn topic(&self) -> String {
        hex(&hash(&[b"wishlist topic", &self.secret]))
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&hash(&[b"wishlist key", &self.secret]).into())
    }

    /// A separate identity in every group, so groups cannot be linked to each other.
    fn signer(&self, me: &[u8; 32]) -> Option<SigningKey> {
        SigningKey::from_bytes(&hash(&[b"wishlist member", me, &self.secret])).ok()
    }

    pub fn my_id(&self, me: &[u8; 32]) -> String {
        self.signer(me).map(|k| hex(&k.verifying_key().to_bytes())).unwrap_or_default()
    }

    pub fn toggle(&mut self, gift: Gift) {
        match self.gifts.iter().position(|g| *g == gift) {
            Some(i) => drop(self.gifts.remove(i)),
            None => self.gifts.push(gift),
        }
        if self.gifts.len() > MAX_GIFTS {
            self.gifts.remove(0);
        }
    }

    /// `None` as the record means "I left the group". `random` must be fresh every time.
    pub fn event(&self, me: &[u8; 32], record: Option<(&str, &[Item], &str)>, time: u64, random: [u8; 56]) -> Option<Value> {
        let key = self.signer(me)?;
        let author = hex(&key.verifying_key().to_bytes());
        let mut budget = PHOTO_BUDGET;
        let record = record.map(|(owner, items, key)| Record {
            name: name(owner),
            key: key.into(),
            items: items
                .iter()
                .filter(|i| !i.done)
                .take(MAX_ITEMS)
                .map(|i| {
                    let mut i = Item { history: Vec::new(), goal: None, ..i.clone() };
                    if i.has_photo() {
                        match budget.checked_sub(i.image.len()) {
                            Some(left) => budget = left,
                            None => i.image.clear(),
                        }
                    }
                    i
                })
                .collect(),
            gifts: self.gifts.clone(),
        });
        let packed = miniz_oxide::deflate::compress_to_vec(&serde_json::to_vec(&record).ok()?, 9);
        let (nonce, aux) = random.split_at(24);
        let sealed = self.cipher().encrypt(XNonce::from_slice(nonce), Payload { msg: &packed, aad: author.as_bytes() }).ok()?;
        let content = URL_SAFE_NO_PAD.encode([nonce, &sealed].concat());
        let tags = json!([["d", self.topic()]]);
        let id = hash(&[json!([0, author, time, KIND, tags, content]).to_string().as_bytes()]);
        let signature = key.sign_raw(&id, aux.try_into().ok()?).ok()?;
        Some(json!({ "id": hex(&id), "pubkey": author, "created_at": time, "kind": KIND, "tags": tags, "content": content, "sig": hex(&signature.to_bytes()) }))
    }

    fn open(&self, event: &Value) -> Option<Option<Record>> {
        let content = event["content"].as_str().filter(|c| c.len() <= MAX_CONTENT)?;
        let bytes = URL_SAFE_NO_PAD.decode(content).ok()?;
        let (nonce, sealed) = bytes.split_at_checked(24)?;
        let packed = self.cipher().decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad: event["pubkey"].as_str()?.as_bytes() }).ok()?;
        let json = miniz_oxide::inflate::decompress_to_vec_with_limit(&packed, MAX_UNPACKED).ok()?;
        serde_json::from_slice(&json).ok()
    }

    /// The newest readable record of every member. Relays may answer with stale or foreign data.
    pub fn members(&self, events: &[Value]) -> Vec<Member> {
        let mut newest = BTreeMap::new();
        for event in events {
            let (Some(author), Some(time)) = (event["pubkey"].as_str(), event["created_at"].as_u64()) else { continue };
            if newest.get(author).is_some_and(|(t, _)| *t >= time) {
                continue;
            }
            if let Some(record) = self.open(event) {
                newest.insert(author, (time, record));
            }
        }
        let mut members: Vec<Member> = newest
            .into_iter()
            .filter_map(|(id, (_, record))| {
                let r = record?;
                let mut items: Vec<Item> = r.items.into_iter().take(MAX_ITEMS).map(Item::clean).collect();
                crate::item::sort(&mut items);
                Some(Member { id: id.into(), name: name(&r.name), items, gifts: r.gifts.into_iter().take(MAX_GIFTS).collect(), key: Some(r.key).filter(|k| crate::search::is_key(k)).unwrap_or_default() })
            })
            .take(MAX_MEMBERS)
            .collect();
        members.sort_by_key(|m| m.name.to_lowercase());
        members
    }
}

#[derive(Serialize, Deserialize)]
struct Record {
    #[serde(rename = "n")]
    name: String,
    #[serde(rename = "l")]
    items: Vec<Item>,
    #[serde(rename = "k", default, skip_serializing_if = "String::is_empty")]
    key: String,
    #[serde(rename = "r", default)]
    gifts: Vec<Gift>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub items: Vec<Item>,
    pub gifts: Vec<Gift>,
    /// Price search key this member shares with the others.
    pub key: String,
}

/// Names of everyone except `me` who promised to buy this item.
pub fn givers<'a>(members: &'a [Member], me: &str, owner: &str, item: u64) -> Vec<&'a str> {
    let promised = |m: &&Member| m.id != me && m.gifts.iter().any(|(o, i)| o == owner && *i == item);
    members.iter().filter(promised).map(|m| m.name.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::schnorr::{Signature, VerifyingKey};

    const ANN: [u8; 32] = [1; 32];
    const MAX: [u8; 32] = [2; 32];

    fn wish(id: u64) -> Item {
        Item { id, title: format!("Кофемолка {id}"), price: Some(99.0), goal: Some(50.0), currency: "PLN".into(), ..Default::default() }
    }

    #[test]
    fn invite_round_trip() {
        let g = Group::new([7; 16], "  Новый год ");
        let code = g.invite();
        assert!(code.len() < 400 && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_eq!(Group::from_invite(&code), Some(g));
        assert!(Group::from_invite("abc").is_none() && Group::from_invite("%").is_none());
        assert!(Group::new([1; 16], &"ї".repeat(99)).invite().len() + 1 < 512, "Telegram start parameter limit");
    }

    #[test]
    fn invite_from_pasted_text() {
        let g = Group::new([7; 16], "Мы");
        let code = g.invite();
        for text in [
            format!("https://t.me/some_bot?startapp=g{code}"),
            format!("https://t.me/some_bot?startapp=g{code}\nДавай вести вишлист вместе"),
            format!("Макс: https://a.github.io/x/#g={code} !"),
        ] {
            assert_eq!(Group::from_text(&text).as_ref(), Some(&g), "{text}");
        }
        assert!(Group::from_text("https://www.x-kom.pl/p/1.html").is_none());
        assert!(Group::from_text("startapp=g").is_none());
    }

    #[test]
    fn friends_see_wishes_and_gifts() {
        let a = Group::new([7; 16], "g");
        let mut m = a.clone();
        let ann = a.my_id(&ANN);
        m.toggle((ann.clone(), 5));
        let done = Item { done: true, ..wish(6) };
        let events = [
            a.event(&ANN, Some(("Аня", &[wish(5), done], &"a1".repeat(20))), 100, [3; 56]).unwrap(),
            a.event(&ANN, Some(("старое", &[], "")), 50, [4; 56]).unwrap(),
            m.event(&MAX, Some(("Макс", &[], "")), 100, [5; 56]).unwrap(),
        ];
        let seen = a.members(&events);
        assert_eq!(seen.iter().map(|m| (m.name.as_str(), m.items.len())).collect::<Vec<_>>(), [("Аня", 1), ("Макс", 0)]);
        assert_eq!(seen[0].items[0].goal, None);
        assert_eq!((seen[0].key.len(), seen[1].key.len()), (40, 0));
        assert_eq!(givers(&seen, &ann, &ann, 5), ["Макс"]);
        assert!(givers(&seen, &m.my_id(&MAX), &ann, 5).is_empty());
        let left = a.event(&ANN, None, 101, [6; 56]).unwrap();
        assert_eq!(a.members(&[events[0].clone(), left]).len(), 0);
    }

    #[test]
    fn many_photos_still_fit_a_relay() {
        let g = Group::new([7; 16], "g");
        // Digest output does not compress, like a real photo.
        let photo = |n: u64| (0..240u64).map(|i| hash(&[&n.to_le_bytes(), &i.to_le_bytes()])).flat_map(|h| h.to_vec()).collect::<Vec<u8>>();
        let items: Vec<_> = (0..30).map(|n| Item { image: format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(photo(n))), ..wish(n) }).collect();
        let e = g.event(&ANN, Some(("Аня", &items, "")), 100, [3; 56]).unwrap();
        assert!(e.to_string().len() < 128_000);
        let seen = g.members(&[e]);
        assert_eq!((seen[0].items.len(), seen[0].items.iter().filter(|i| i.has_photo()).count()), (30, 7));
    }

    #[test]
    fn outsiders_and_forgeries_are_ignored() {
        let g = Group::new([7; 16], "g");
        let mut e = g.event(&ANN, Some(("Аня", &[wish(5)], "bad key")), 100, [3; 56]).unwrap();
        assert!(!e.to_string().contains("Кофемолка"));
        assert!(Group::new([8; 16], "g").members(&[e.clone()]).is_empty());
        e["pubkey"] = json!(g.my_id(&MAX));
        assert!(g.members(&[e, json!({"content": 5}), json!(null)]).is_empty());
    }

    #[test]
    fn signature_is_valid() {
        let g = Group::new([7; 16], "g");
        let e = g.event(&ANN, None, 100, [3; 56]).unwrap();
        let bytes = |k: &str| -> Vec<u8> { e[k].as_str().unwrap().as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect() };
        let key = VerifyingKey::from_bytes(&bytes("pubkey")).unwrap();
        key.verify_raw(&bytes("id"), &Signature::try_from(&bytes("sig")[..]).unwrap()).unwrap();
    }

    #[test]
    fn saved_group_fits_cloud_storage() {
        let mut g = Group::new([255; 16], &"ї".repeat(40));
        for i in 0..100 {
            g.toggle(("f".repeat(64), 1_700_000_000_000 + i));
        }
        assert!(serde_json::to_string(&g).unwrap().chars().count() < 4096);
    }
}
