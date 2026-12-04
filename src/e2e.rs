//! End-to-end encryption for shared lists (0.6).
//!
//! A list shared this way has a **share secret**: 24 characters (about 119 bits) made on
//! the device that shares it, passed on as a code (`K7QM-2XPD-…`) or a link. Two values
//! are derived from it with HKDF-SHA256:
//!
//! - the **list id** the hub files the list under. It's all the hub ever sees, and the
//!   secret can't be worked out from it;
//! - the **key** that encrypts each item's contents (XChaCha20-Poly1305) before it leaves
//!   the device.
//!
//! The hub still merges by an item's kind, id, time and "deleted" flag, which stay
//! readable; what's in it (a task's title, notes, dates…) is a sealed box only devices
//! with the secret can open. The item's kind and id are bound to the box, so the hub
//! can't pass one item's contents off as another's.
//!
//! Codes from before 0.6 have 8 characters and aren't secrets: lists shared with those
//! keep syncing unencrypted, as they always have.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde_json::Value;

/// Characters in a share secret (without the dashes).
pub const SECRET_LEN: usize = 24;
/// The same characters as the hub's codes: no 0/O, 1/I/L to mix up.
const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// Where a share link points: rustdo.app/join, which the Android app opens itself (App
/// Links) and which otherwise forwards to the web app's "Join a shared list", with the code
/// filled in. The secret goes after `#`, which browsers never send to a server. (0.6.0 and
/// 0.6.1 made `https://rustdo.app/#join=…` links; those still work.)
pub const LINK_PREFIX: &str = "https://rustdo.app/join#";
/// The same for a sync key: rustdo.app/sync, then "Turn on sync" with the key filled in.
pub const SYNC_LINK_PREFIX: &str = "https://rustdo.app/sync#";
/// Marks a sealed item's contents, and which version of this scheme made them.
const VERSION: u64 = 1;
const SALT: &[u8] = b"rustdo-e2e-v1";

/// A share secret (normalized: 24 characters from [`ALPHABET`]).
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl std::fmt::Debug for Secret {
    /// Never printed in logs.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(…)")
    }
}

/// The key that seals and opens a list's items.
#[derive(Clone)]
pub struct Key([u8; 32]);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(…)")
    }
}

fn random_bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![0u8; n];
    getrandom::getrandom(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
    Ok(bytes)
}

impl Secret {
    /// A new random secret.
    pub fn generate() -> Result<Self, String> {
        // Rejection sampling: every character equally likely.
        let limit = (256 / ALPHABET.len() * ALPHABET.len()) as u8;
        let mut out = String::with_capacity(SECRET_LEN);
        while out.len() < SECRET_LEN {
            for b in random_bytes(SECRET_LEN * 2)? {
                if b < limit && out.len() < SECRET_LEN {
                    out.push(ALPHABET[b as usize % ALPHABET.len()] as char);
                }
            }
        }
        Ok(Self(out))
    }

    /// Reads a secret as typed or pasted: a code in any case, with or without dashes and
    /// spaces, or a share link. `None` for anything else, including the 8-character codes
    /// of lists shared before 0.6.
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim();
        let code = input.rsplit_once('#').map_or(input, |(_, after)| after);
        let code = code.strip_prefix("join=").or_else(|| code.strip_prefix("sync=")).unwrap_or(code);
        let code: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect();
        (code.len() == SECRET_LEN && code.bytes().all(|b| ALPHABET.contains(&b))).then_some(Self(code))
    }

    /// For people: `K7QM-2XPD-…`, six groups of four.
    pub fn display(&self) -> String {
        self.0.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
    }

    /// A link that opens RustDo's join screen with the secret filled in.
    pub fn link(&self) -> String {
        format!("{LINK_PREFIX}{}", self.display())
    }

    /// For a sync key: a link that opens "Turn on sync" with the key filled in.
    pub fn sync_link(&self) -> String {
        format!("{SYNC_LINK_PREFIX}{}", self.display())
    }

    fn derive(&self, info: &[u8]) -> [u8; 32] {
        let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(SALT), self.0.as_bytes());
        let mut out = [0u8; 32];
        // 32 bytes is far below HKDF-SHA256's limit, so this can't fail.
        hk.expand(info, &mut out).expect("HKDF output length");
        out
    }

    /// What the hub files the list under: 32 hex characters (128 bits), unrelated to the key.
    pub fn list_id(&self) -> String {
        self.derive(b"list id").iter().take(16).map(|b| format!("{b:02x}")).collect()
    }

    pub fn key(&self) -> Key {
        Key(self.derive(b"item key"))
    }

    /// "Sync my devices" (0.6.1): the sync key is a secret too. What the hub files the
    /// account under, kept apart from a list's id.
    pub fn account_id(&self) -> String {
        self.derive(b"account id").iter().take(16).map(|b| format!("{b:02x}")).collect()
    }

    /// The key for an account's items.
    pub fn account_key(&self) -> Key {
        Key(self.derive(b"account key"))
    }
}

/// Whether an item's contents are sealed (by any version of this scheme).
pub fn is_sealed(data: &Value) -> bool {
    data.get("e2e").is_some_and(Value::is_u64)
}

/// What a sealed box is bound to: the item's kind and id.
fn aad(kind: &str, id: &str) -> Vec<u8> {
    format!("rustdo/{kind}/{id}").into_bytes()
}

/// Seals an item's contents: `{"e2e": 1, "n": nonce, "c": ciphertext}` (base64). Empty
/// contents (a deleted item's) stay empty.
pub fn seal(key: &Key, kind: &str, id: &str, data: &Value) -> Result<Value, String> {
    if data.is_null() {
        return Ok(Value::Null);
    }
    let plain = serde_json::to_vec(data).map_err(|e| e.to_string())?;
    let nonce = random_bytes(24)?;
    let cipher = XChaCha20Poly1305::new(chacha20poly1305::Key::from_slice(&key.0));
    let sealed = cipher
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: &plain, aad: &aad(kind, id) })
        .map_err(|_| "couldn't encrypt".to_string())?;
    Ok(serde_json::json!({ "e2e": VERSION, "n": B64.encode(nonce), "c": B64.encode(sealed) }))
}

/// Opens what [`seal`] made. Fails if it was made with another key, for another item, by
/// a newer version of this scheme, or changed on the way.
pub fn open(key: &Key, kind: &str, id: &str, data: &Value) -> Result<Value, String> {
    if data.is_null() {
        return Ok(Value::Null);
    }
    match data.get("e2e").and_then(Value::as_u64) {
        Some(VERSION) => {}
        Some(_) => return Err("made by a newer RustDo: update to read it".into()),
        None => return Err("not encrypted".into()),
    }
    let field = |name: &str| data.get(name).and_then(Value::as_str).and_then(|s| B64.decode(s).ok());
    let (Some(nonce), Some(sealed)) = (field("n"), field("c")) else {
        return Err("damaged".into());
    };
    if nonce.len() != 24 {
        return Err("damaged".into());
    }
    let cipher = XChaCha20Poly1305::new(chacha20poly1305::Key::from_slice(&key.0));
    let plain = cipher
        .decrypt(XNonce::from_slice(&nonce), Payload { msg: &sealed, aad: &aad(kind, id) })
        .map_err(|_| "can't be opened with this code (wrong code, or changed on the way)".to_string())?;
    serde_json::from_slice(&plain).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn secret() -> Secret {
        Secret::parse("K7QM-2XPD-ABCD-EFGH-JKMN-PQRS").unwrap()
    }

    #[test]
    fn new_secrets_are_well_formed_and_differ() {
        let a = Secret::generate().unwrap();
        let b = Secret::generate().unwrap();
        assert_ne!(a, b);
        assert_eq!(a.0.len(), SECRET_LEN);
        assert_eq!(Secret::parse(&a.display()), Some(a.clone()));
        assert_eq!(Secret::parse(&a.link()), Some(a));
    }

    #[test]
    fn codes_are_read_however_they_are_typed() {
        let s = secret();
        assert_eq!(s.display(), "K7QM-2XPD-ABCD-EFGH-JKMN-PQRS");
        for typed in ["k7qm 2xpd abcd efgh jkmn pqrs", "K7QM2XPDABCDEFGHJKMNPQRS", "https://rustdo.app/#join=K7QM-2XPD-ABCD-EFGH-JKMN-PQRS", "https://rustdo.app/join#K7QM-2XPD-ABCD-EFGH-JKMN-PQRS", "https://rustdo.app/sync#K7QM-2XPD-ABCD-EFGH-JKMN-PQRS"] {
            assert_eq!(Secret::parse(typed), Some(s.clone()), "{typed}");
        }
        // Old 8-character codes, typos and look-alike characters aren't secrets.
        for not in ["K7QM-2XPD", "K7QM-2XPD-ABCD-EFGH-JKMN-PQR", "K7QM-2XPD-ABCD-EFGH-JKMN-PQR0", ""] {
            assert_eq!(Secret::parse(not), None, "{not}");
        }
    }

    #[test]
    fn derived_values_never_change() {
        // Lists shared with a secret must keep opening in every later version: these are
        // fixed for good (a change needs a new VERSION, with the old one still readable).
        let s = secret();
        assert_eq!(s.list_id().len(), 32);
        assert_eq!(s.list_id(), FIXED_LIST_ID);
        let sealed = json!({ "e2e": 1, "n": FIXED_NONCE, "c": FIXED_SEALED });
        assert_eq!(open(&s.key(), "task", "t1", &sealed).unwrap(), json!({ "title": "Milk" }));
        // The list id gives nothing away about the secret or the key.
        assert!(!s.list_id().to_uppercase().contains(&s.0[..8]));
        assert_ne!(s.list_id().as_bytes(), &s.key().0[..32]);
    }

    #[test]
    fn accounts_get_their_own_id_and_key() {
        let s = secret();
        assert_eq!(s.account_id(), FIXED_ACCOUNT_ID);
        assert_ne!(s.account_id(), s.list_id());
        let sealed = seal(&s.account_key(), "task", "t1", &json!({ "title": "Milk" })).unwrap();
        assert!(open(&s.key(), "task", "t1", &sealed).is_err(), "a list's key doesn't open account items");
        assert_eq!(open(&s.account_key(), "task", "t1", &sealed).unwrap(), json!({ "title": "Milk" }));
    }

    // Checked with a separate HKDF (Python's hmac), like the list id.
    const FIXED_ACCOUNT_ID: &str = "7e9a24a4c9cc8d08245bdbe7937faf6c";

    // Made by `print_fixed_values`, and checked against libsodium's XChaCha20-Poly1305 and
    // a separate HKDF.
    const FIXED_LIST_ID: &str = "b021716c6b8fda426ad2ee1e01f7c887";
    const FIXED_NONCE: &str = "9z92jFXjE6hG4x1xF3p1Ts+oFRK7botd";
    const FIXED_SEALED: &str = "VEbz+8u44T84sxLD+86pEUFLZ3iUnYFw3gVZh/n7XxM=";

    #[test]
    fn sealed_items_open_only_with_the_right_key_and_item() {
        let key = secret().key();
        let data = json!({ "title": "Milk", "notes": "2%", "done": false });
        let sealed = seal(&key, "task", "t1", &data).unwrap();
        assert!(is_sealed(&sealed));
        assert!(!sealed.to_string().contains("Milk"), "nothing readable left");
        assert_eq!(open(&key, "task", "t1", &sealed).unwrap(), data);
        // Every seal is different (a new nonce each time).
        assert_ne!(seal(&key, "task", "t1", &data).unwrap(), sealed);

        let other = Secret::generate().unwrap().key();
        assert!(open(&other, "task", "t1", &sealed).is_err(), "another list's key");
        assert!(open(&key, "task", "t2", &sealed).is_err(), "moved to another item");
        assert!(open(&key, "list", "t1", &sealed).is_err(), "passed off as another kind");
        let mut changed = sealed.clone();
        let mut c = B64.decode(changed["c"].as_str().unwrap()).unwrap();
        c[0] ^= 1;
        changed["c"] = json!(B64.encode(c));
        assert!(open(&key, "task", "t1", &changed).is_err(), "changed on the way");
        assert!(open(&key, "task", "t1", &json!({ "e2e": 2, "n": "", "c": "" })).unwrap_err().contains("newer"));
        assert!(open(&key, "task", "t1", &data).is_err(), "not encrypted");
    }

    #[test]
    fn deleted_items_stay_empty() {
        let key = secret().key();
        assert_eq!(seal(&key, "task", "t1", &Value::Null).unwrap(), Value::Null);
        assert_eq!(open(&key, "task", "t1", &Value::Null).unwrap(), Value::Null);
        assert!(!is_sealed(&Value::Null));
    }

    #[test]
    #[ignore]
    fn print_fixed_values() {
        let s = secret();
        let sealed = seal(&s.key(), "task", "t1", &json!({ "title": "Milk" })).unwrap();
        println!("LIST_ID {}\nNONCE {}\nSEALED {}", s.list_id(), sealed["n"].as_str().unwrap(), sealed["c"].as_str().unwrap());
    }
}
