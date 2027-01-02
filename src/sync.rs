//! Family sharing through a RustDo Hub (a small server you run at home; see docs/hub.md).
//!
//! How a shared list stays in sync without tracking every edit: for each shared list we
//! remember a fingerprint of every task as of the last sync. Anything whose fingerprint
//! changed is sent to the hub; anything that disappeared is sent as deleted. The hub
//! keeps the newest version of each task and hands back what others changed.
//!
//! "My Day" and whether a reminder already fired stay personal to each device.
//!
//! Lists shared from 0.6 on are end-to-end encrypted (see e2e.rs): their code is a
//! 24-character secret, the hub only ever sees an id made from it, and each item's contents
//! are sealed before they leave the device. Lists shared before (8-character codes) sync as
//! they always have.

use crate::e2e;
use crate::i18n::{tr, trf};
use crate::model::{Store, Task, TaskList};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Task fields that aren't shared: each person plans their own day.
const PERSONAL_FIELDS: [&str; 2] = ["my_day", "reminder_fired"];

/// A list on this device that syncs with a hub.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Share {
    pub list_id: Uuid,
    /// e.g. `http://192.168.1.20:7979`
    pub hub: String,
    /// e.g. `K7QM-2XPD`, or a 24-character secret for an encrypted list (`K7QM-2XPD-…`).
    pub code: String,
    /// The hub revision this device has caught up to.
    #[serde(default)]
    pub rev: u64,
    /// Fingerprints of the list name and each task as last synced.
    #[serde(default)]
    pub known: HashMap<Uuid, u64>,
    /// Local time of the last successful sync.
    #[serde(default)]
    pub last_sync: Option<chrono::NaiveDateTime>,
    /// The list's name and settings as last synced, so a change here and one from someone
    /// else can be put together field by field (a rename here doesn't undo "chores" there).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_base: Option<Value>,
    /// The list (name, chores) changed here and this device has just caught up with the
    /// hub: it goes up next round. Held back until then, as the hub keeps only the newest
    /// copy of the whole list and it would replace someone else's change.
    #[serde(skip)]
    pub list_ready: bool,
    /// Shared with the household: everyone in it gets this list (see [`Household`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub household: bool,
}

/// What goes over the wire (the hub's `Item`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: String,
    pub id: Uuid,
    pub modified: i64,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub data: Value,
    #[serde(default)]
    pub rev: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncRequest {
    pub code: String,
    pub since: u64,
    pub changes: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SyncResponse {
    pub list_id: Uuid,
    pub rev: u64,
    #[serde(default)]
    pub changes: Vec<Item>,
}

/// One round in flight: what was sent, so the answer can be applied safely.
#[derive(Debug, Clone)]
pub struct Outgoing {
    pub list_id: Uuid,
    pub request: SyncRequest,
    /// The fingerprint of each item as sent (`None` = sent as deleted).
    pub sent: HashMap<Uuid, Option<u64>>,
}

/// FNV-1a: a fingerprint that stays the same across Rust versions and platforms.
fn fingerprint(value: &Value) -> u64 {
    let text = value.to_string();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn task_data(task: &Task) -> Value {
    let mut v = serde_json::to_value(task).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        for f in PERSONAL_FIELDS {
            obj.remove(f);
        }
        obj.remove("list_id");
    }
    v
}

fn list_data(list: &TaskList) -> Value {
    list.shared_data()
}

/// The shared content of a list right now: id → (kind, data).
fn current(store: &Store, list_id: Uuid) -> HashMap<Uuid, (&'static str, Value)> {
    let mut out = HashMap::new();
    if let Some(list) = store.lists.iter().find(|l| l.id == list_id) {
        out.insert(list_id, ("list", list_data(list)));
    }
    for t in store.tasks.iter().filter(|t| t.list_id == list_id) {
        out.insert(t.id, ("task", task_data(t)));
    }
    out
}

/// Whether something here isn't on the hub yet (also a change to the list itself that's held
/// back until this device has caught up).
fn unsent(now: &HashMap<Uuid, (&'static str, Value)>, share: &Share) -> bool {
    now.len() != share.known.len() || now.iter().any(|(id, (_, data))| share.known.get(id) != Some(&fingerprint(data)))
}

pub fn has_changes(store: &Store, share: &Share) -> bool {
    unsent(&current(store, share.list_id), share)
}

pub fn household_has_changes(store: &Store) -> bool {
    store.household.as_ref().is_some_and(|hh| unsent(&household_current(store, hh), &hh.share))
}

pub fn note_has_changes(notes: &crate::notes::Notes, ns: &NoteShare) -> bool {
    unsent(&note_current(notes, ns), &ns.share)
}

/// What the hub knows a shared list by: its code, or for an encrypted list the id made
/// from its secret (the secret itself never leaves the device).
pub fn hub_code(code: &str) -> String {
    match e2e::Secret::parse(code) {
        Some(secret) => secret.list_id(),
        None => code.to_string(),
    }
}

/// Whether a list's code makes it end-to-end encrypted.
pub fn is_encrypted(code: &str) -> bool {
    e2e::Secret::parse(code).is_some()
}

/// The hub's answer with each item's contents opened (encrypted lists), and how many
/// couldn't be: those are left out, and the revision isn't moved on, so they come again.
fn opened(code: &str, resp: &SyncResponse) -> (SyncResponse, usize) {
    let Some(key) = e2e::Secret::parse(code).map(|s| s.key()) else {
        return (resp.clone(), 0);
    };
    let mut unreadable = 0;
    let mut changes = Vec::with_capacity(resp.changes.len());
    for item in &resp.changes {
        match e2e::open(&key, &item.kind, &item.id.to_string(), &item.data) {
            Ok(data) => changes.push(Item { data, ..item.clone() }),
            Err(e) => {
                log::warn!(target: "rustdo", "shared list: an item couldn't be opened: {e}");
                unreadable += 1;
            }
        }
    }
    (SyncResponse { changes, ..resp.clone() }, unreadable)
}

/// What this device changed in a shared list since its last sync.
pub fn outgoing(store: &Store, share: &Share, now_ms: i64) -> Outgoing {
    outgoing_from(current(store, share.list_id), share, now_ms)
}

/// What changed in a share's content (`now`: id → (kind, data)) since its last sync.
fn outgoing_from(now: HashMap<Uuid, (&'static str, Value)>, share: &Share, now_ms: i64) -> Outgoing {
    outgoing_gone_as(now, share, now_ms, "task")
}

/// As [`outgoing_from`], with what disappeared sent as `gone` items.
fn outgoing_gone_as(now: HashMap<Uuid, (&'static str, Value)>, share: &Share, now_ms: i64, gone: &str) -> Outgoing {
    let key = e2e::Secret::parse(&share.code).map(|s| s.key());
    let mut changes = Vec::new();
    let mut sent = HashMap::new();
    for (id, (kind, data)) in &now {
        let fp = fingerprint(data);
        // Never synced yet (the first upload): nothing to catch up with first.
        let hold = *id == share.list_id && !share.list_ready && share.known.contains_key(id);
        if share.known.get(id) != Some(&fp) && !hold {
            let data = match &key {
                None => data.clone(),
                Some(key) => match e2e::seal(key, kind, &id.to_string(), data) {
                    Ok(sealed) => sealed,
                    // Not sent (nor marked as sent): it goes next round.
                    Err(e) => {
                        log::warn!(target: "rustdo", "shared list: couldn't encrypt: {e}");
                        continue;
                    }
                },
            };
            changes.push(Item { kind: kind.to_string(), id: *id, modified: now_ms, deleted: false, data, rev: 0 });
            sent.insert(*id, Some(fp));
        }
    }
    for id in share.known.keys().filter(|id| !now.contains_key(id)) {
        // The list itself can't be deleted through sync: deleting it here only stops syncing.
        if *id == share.list_id {
            continue;
        }
        changes.push(Item { kind: gone.into(), id: *id, modified: now_ms, deleted: true, data: Value::Null, rev: 0 });
        sent.insert(*id, None);
    }
    Outgoing {
        list_id: share.list_id,
        request: SyncRequest { code: hub_code(&share.code), since: share.rev, changes },
        sent,
    }
}

/// Applies the hub's answer. Returns how many items changed on this device.
///
/// If you edited something while the request was on its way, your edit is kept (and goes
/// out next round, as the newest change) instead of being replaced by the hub's copy.
pub fn apply(store: &mut Store, share: &mut Share, out: &Outgoing, resp: &SyncResponse) -> usize {
    let (resp, unreadable) = opened(&share.code, resp);
    let resp = &resp;
    // What this device believes the hub has, once our changes landed.
    for (id, fp) in &out.sent {
        match fp {
            Some(fp) => share.known.insert(*id, *fp),
            None => share.known.remove(id),
        };
    }
    // Our list went up: the hub's copy (the base for merging) is ours now.
    if matches!(out.sent.get(&share.list_id), Some(Some(_))) {
        share.list_base = store.lists.iter().find(|l| l.id == share.list_id).map(list_data);
        share.list_ready = false;
    }
    let list_id = share.list_id;
    let mut applied = 0;
    for item in &resp.changes {
        let local = current_fingerprint(store, list_id, item.id);
        // Edited (or deleted) here since we sent: keep the local version. For the list itself,
        // only what was changed here: the rest comes from the hub, and the merged list goes
        // out next round.
        if local != share.known.get(&item.id).copied() {
            if item.kind == "list" && item.id == list_id {
                applied += merge_list(store, share, &item.data);
            }
            continue;
        }
        match item.kind.as_str() {
            "list" => {
                if item.data.get("name").and_then(Value::as_str).is_none() {
                    continue;
                }
                if let Some(list) = store.lists.iter_mut().find(|l| l.id == list_id) {
                    applied += list.take_shared_data(&item.data) as usize;
                    share.known.insert(list_id, fingerprint(&list_data(list)));
                    share.list_base = Some(list_data(list));
                }
            }
            "task" if item.deleted => {
                let before = store.tasks.len();
                store.tasks.retain(|t| !(t.id == item.id && t.list_id == list_id));
                applied += before - store.tasks.len();
                share.known.remove(&item.id);
            }
            "task" => {
                let Some(task) = incoming_task(store, list_id, item) else { continue };
                let fp = fingerprint(&task_data(&task));
                match store.tasks.iter_mut().find(|t| t.id == task.id) {
                    Some(existing) if *existing == task => {}
                    Some(existing) => {
                        *existing = task;
                        applied += 1;
                    }
                    None => {
                        store.tasks.push(task);
                        applied += 1;
                    }
                }
                share.known.insert(item.id, fp);
            }
            _ => {}
        }
    }
    if unreadable == 0 {
        share.rev = resp.rev;
        // Caught up: a list change made here (merged with any from the hub) can go up.
        share.list_ready = current_fingerprint(store, list_id, list_id) != share.known.get(&list_id).copied();
    }
    applied
}

/// The list changed here and on the hub: each of its fields from whichever side changed it
/// since the last sync (this device's, when both did). Returns 1 if the list changed here.
fn merge_list(store: &mut Store, share: &mut Share, remote: &Value) -> usize {
    let Some(list) = store.lists.iter_mut().find(|l| l.id == share.list_id) else { return 0 };
    let local = list_data(list);
    let base = share.list_base.clone().unwrap_or_else(|| serde_json::json!({}));
    let pick = |key: &str| -> Value {
        if local.get(key) == base.get(key) {
            remote.get(key).cloned().unwrap_or(Value::Null)
        } else if let Some(both) = remote.get(key).filter(|r| Some(*r) != base.get(key)).and_then(|r| crate::shopping::merge_field(key, local.get(key)?, r)) {
            both
        } else {
            local.get(key).cloned().unwrap_or(Value::Null)
        }
    };
    // Every field any side has, also those only a newer RustDo knows.
    let keys: std::collections::BTreeSet<&String> = [&local, &base, remote].into_iter().filter_map(Value::as_object).flat_map(|o| o.keys()).collect();
    let mut merged: serde_json::Map<String, Value> = keys.into_iter().map(|k| (k.clone(), pick(k))).collect();
    if merged.get("name").and_then(Value::as_str).is_none_or(|n| n.trim().is_empty()) {
        merged.insert("name".into(), list.name.clone().into());
    }
    let changed = list.take_shared_data(&Value::Object(merged));
    // What the hub has is now the base: what's left of ours goes out as a change.
    share.list_base = Some(remote.clone());
    share.known.insert(share.list_id, fingerprint(remote));
    changed as usize
}

/// Adds a list someone shared, from the hub's first answer. `None` if it's already here.
pub fn join(store: &mut Store, hub: &str, code: &str, resp: &SyncResponse) -> Option<Share> {
    if store.lists.iter().any(|l| l.id == resp.list_id) {
        return None;
    }
    // The list's name, from its first answer (opened, for an encrypted list).
    let (first, _) = opened(code, resp);
    let list_item = first.changes.iter().find(|i| i.kind == "list");
    let name = list_item
        .and_then(|i| i.data.get("name").and_then(Value::as_str))
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(tr("Shared list"))
        .to_string();
    let mut list = TaskList::new(resp.list_id, "");
    if let Some(item) = list_item {
        list.take_shared_data(&item.data);
    }
    list.name = name;
    let mut share = Share {
        list_id: list.id,
        hub: hub.to_string(),
        code: code.to_string(),
        rev: 0,
        known: HashMap::from([(list.id, fingerprint(&list_data(&list)))]),
        last_sync: None,
        list_base: Some(list_data(&list)),
        list_ready: false,
        household: false,
    };
    store.lists.push(list);
    let nothing_sent = Outgoing {
        list_id: share.list_id,
        request: SyncRequest { code: hub_code(code), since: 0, changes: Vec::new() },
        sent: HashMap::new(),
    };
    apply(store, &mut share, &nothing_sent, resp);
    Some(share)
}

// ---------------------------------------------------------------- shared sticky notes
//
// A sticky note is shared like a list, with its own code: the hub holds a `list` item
// (the note's first line, marked as a note) and the `note` itself. Only what the note says
// and how it looks is shared; where it sits, its section, pin and archive stay with each
// person. Deleting a shared note only stops sharing it on that device.

/// A sticky note on this device that's shared with others (kept in notes.json).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteShare {
    pub note: Uuid,
    #[serde(flatten)]
    pub share: Share,
}

/// The parts of a note that are shared.
pub fn note_data(note: &crate::notes::StickyNote) -> Value {
    serde_json::json!({
        "text": note.text,
        "color": note.color,
        "text_color": note.text_color,
        "text_size": note.text_size,
    })
}

fn note_current(notes: &crate::notes::Notes, ns: &NoteShare) -> HashMap<Uuid, (&'static str, Value)> {
    let mut out = HashMap::new();
    if let Some(note) = notes.get(ns.note) {
        out.insert(ns.share.list_id, ("list", serde_json::json!({ "name": note.title(), "kind": "note" })));
        out.insert(note.id, ("note", note_data(note)));
    }
    out
}

/// What this device changed in a shared note since its last sync.
pub fn note_outgoing(notes: &crate::notes::Notes, ns: &NoteShare, now_ms: i64) -> Outgoing {
    let mut out = outgoing_from(note_current(notes, ns), &ns.share, now_ms);
    // The note itself is never deleted through sharing (deleting it stops sharing).
    out.request.changes.retain(|c| !(c.deleted && c.id == ns.note));
    out.sent.retain(|id, fp| !(fp.is_none() && *id == ns.note));
    out
}

/// Applies the hub's answer to a shared note. Returns whether the note changed here.
pub fn note_apply(notes: &mut crate::notes::Notes, ns: &mut NoteShare, out: &Outgoing, resp: &SyncResponse) -> bool {
    let (resp, unreadable) = opened(&ns.share.code, resp);
    for (id, fp) in &out.sent {
        match fp {
            Some(fp) => ns.share.known.insert(*id, *fp),
            None => ns.share.known.remove(id),
        };
    }
    let mut changed = false;
    for item in &resp.changes {
        match item.kind.as_str() {
            "note" if !item.deleted && item.id == ns.note => {
                let Some(note) = notes.get_mut(ns.note) else { continue };
                // Edited here since we sent: keep ours (it goes out next round).
                if Some(fingerprint(&note_data(note))) != ns.share.known.get(&item.id).copied() {
                    continue;
                }
                if apply_note_data(note, &item.data) {
                    note.updated = chrono::Local::now().naive_local();
                    changed = true;
                }
                ns.share.known.insert(item.id, fingerprint(&note_data(note)));
            }
            "list" => {
                // The first line, as the hub has it: ours goes out when it differs.
                if let Some(local) = note_current(notes, ns).get(&ns.share.list_id) {
                    if fingerprint(&local.1) == fingerprint(&item.data) {
                        ns.share.known.insert(ns.share.list_id, fingerprint(&item.data));
                    }
                }
            }
            _ => {}
        }
    }
    if unreadable == 0 {
        ns.share.rev = resp.rev;
    }
    changed
}

/// Puts shared fields from the hub into a note. True if anything changed.
fn apply_note_data(note: &mut crate::notes::StickyNote, data: &Value) -> bool {
    let before = note_data(note);
    if let Some(t) = data.get("text").and_then(Value::as_str) {
        note.text = t.to_string();
    }
    if let Ok(c) = serde_json::from_value::<[u8; 3]>(data.get("color").cloned().unwrap_or(Value::Null)) {
        note.color = c;
    }
    if let Some(c) = data.get("text_color") {
        note.text_color = serde_json::from_value(c.clone()).unwrap_or(None);
    }
    if let Some(sz) = data.get("text_size").and_then(Value::as_f64) {
        note.text_size = sz as f32;
    }
    note_data(note) != before
}

/// A code that turned out to be a shared note: the note (with the shared parts from the
/// hub) and its share. `None` if the code is for a list.
pub fn join_note(hub: &str, code: &str, resp: &SyncResponse, now: chrono::NaiveDateTime) -> Option<(crate::notes::StickyNote, NoteShare)> {
    let (first, _) = opened(code, resp);
    let is_note = first.changes.iter().any(|i| i.kind == "list" && i.data.get("kind").and_then(Value::as_str) == Some("note"));
    if !is_note {
        return None;
    }
    let item = first.changes.iter().find(|i| i.kind == "note" && !i.deleted)?;
    let mut note = crate::notes::StickyNote::new(now, [0xFF, 0xF1, 0x76]);
    note.id = item.id;
    apply_note_data(&mut note, &item.data);
    let list = first.changes.iter().find(|i| i.kind == "list");
    let mut known = HashMap::from([(note.id, fingerprint(&note_data(&note)))]);
    if let Some(l) = list {
        known.insert(resp.list_id, fingerprint(&l.data));
    }
    let share = Share { list_id: resp.list_id, hub: hub.to_string(), code: code.to_string(), rev: resp.rev, known, last_sync: None, list_base: None, list_ready: false, household: false };
    let note_id = note.id;
    Some((note, NoteShare { note: note_id, share }))
}

fn current_fingerprint(store: &Store, list_id: Uuid, id: Uuid) -> Option<u64> {
    if id == list_id {
        return store.lists.iter().find(|l| l.id == id).map(|l| fingerprint(&list_data(l)));
    }
    store
        .tasks
        .iter()
        .find(|t| t.id == id && t.list_id == list_id)
        .map(|t| fingerprint(&task_data(t)))
}

/// Builds the local task from the hub's copy, keeping this device's personal fields.
fn incoming_task(store: &Store, list_id: Uuid, item: &Item) -> Option<Task> {
    let mut data = item.data.clone();
    let obj = data.as_object_mut()?;
    obj.insert("id".into(), serde_json::to_value(item.id).ok()?);
    obj.insert("list_id".into(), serde_json::to_value(list_id).ok()?);
    if let Some(local) = store.tasks.iter().find(|t| t.id == item.id) {
        let local = serde_json::to_value(local).ok()?;
        for f in PERSONAL_FIELDS {
            if let Some(v) = local.get(f) {
                obj.insert(f.into(), v.clone());
            }
        }
    }
    serde_json::from_value(data).ok()
}

/// Accepts what people type: `192.168.1.20`, `192.168.1.20:7979`, `http://hub.local:7979/`.
pub fn normalize_hub(input: &str) -> Option<String> {
    let s = input.trim().trim_end_matches('/');
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    let with_scheme = if s.starts_with("http://") || s.starts_with("https://") { s.to_string() } else { format!("http://{s}") };
    let host_part = with_scheme.split("://").nth(1)?;
    if host_part.is_empty() {
        return None;
    }
    // No port given: the hub's default.
    let has_port = host_part.rsplit_once(':').is_some_and(|(_, p)| p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty());
    Some(if has_port || with_scheme.starts_with("https://") { with_scheme } else { format!("{with_scheme}:7979") })
}

/// A share code as typed or pasted: "k7qm2xpd" → "K7QM-2XPD", and an encrypted list's
/// 24-character code or link → "K7QM-2XPD-…".
pub fn normalize_code(input: &str) -> Option<String> {
    if let Some(secret) = e2e::Secret::parse(input) {
        return Some(secret.display());
    }
    let c: String = input.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect();
    (c.len() == 8).then(|| format!("{}-{}", &c[..4], &c[4..]))
}

// ------------------------------------------------------------------------ household
//
// A household (0.7.8) is a group of people who share lists: say, a couple. It has a code of
// its own, held on the hub like a shared list, with a `list` item marking it as a household
// and a `share` item for each list shared with it (the list's own code, sealed like
// everything else). Everyone's device joins each of those lists, so a list shared with the
// household (new lists are, unless turned off) shows up for everyone in it. Taking a list
// out of the household stops it syncing for everyone (each keeps their copy).

/// This device's household.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Household {
    /// The household's place on the hub (its `list_id` is the household's id).
    pub share: Share,
    /// New lists are shared with the household straight away.
    #[serde(default = "yes")]
    pub auto: bool,
    /// Lists that stopped syncing on this device only: not joined again from the household.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<Uuid>,
}

fn yes() -> bool {
    true
}

impl Household {
    pub fn new(id: Uuid, hub: String, code: String) -> Self {
        let share = Share {
            list_id: id,
            hub,
            code,
            rev: 0,
            known: HashMap::new(),
            last_sync: None,
            list_base: None,
            list_ready: false,
            household: false,
        };
        Self { share, auto: true, left: Vec::new() }
    }
}

/// What marks a code as a household's.
fn household_mark() -> Value {
    serde_json::json!({ "name": "Household", "household": true })
}

/// What a list shared with the household looks like there.
fn household_entry(share: &Share) -> Value {
    serde_json::json!({ "hub": share.hub, "code": share.code })
}

fn household_current(store: &Store, hh: &Household) -> HashMap<Uuid, (&'static str, Value)> {
    let mut out = HashMap::from([(hh.share.list_id, ("list", household_mark()))]);
    for s in store.shares.iter().filter(|s| s.household) {
        out.insert(s.list_id, ("share", household_entry(s)));
    }
    out
}

/// What this device changed in its household (lists shared with it or taken out).
pub fn household_outgoing(store: &Store, now_ms: i64) -> Option<Outgoing> {
    let hh = store.household.as_ref()?;
    Some(outgoing_gone_as(household_current(store, hh), &hh.share, now_ms, "share"))
}

/// Whether a code's first answer is a household's.
pub fn is_household(code: &str, resp: &SyncResponse) -> bool {
    let (first, _) = opened(code, resp);
    first.changes.iter().any(|i| i.kind == "list" && i.data.get("household").and_then(Value::as_bool) == Some(true))
}

/// The lists shared with the household that the hub didn't take (it always answers with what
/// it was just sent): it's from before 0.7.8 and doesn't know households.
pub fn household_refused(out: &Outgoing, resp: &SyncResponse) -> Vec<Uuid> {
    out.request
        .changes
        .iter()
        .filter(|c| c.kind == "share" && !resp.changes.iter().any(|r| r.kind == "share" && r.id == c.id))
        .map(|c| c.id)
        .collect()
}

/// Applies the household's answer: lists shared with it are marked as household lists here,
/// and lists taken out stop syncing. Returns the lists to join (hub, code): they're joined
/// like any shared list, and until they are the household catches up from the same point,
/// so they come again.
pub fn household_apply(store: &mut Store, out: &Outgoing, resp: &SyncResponse) -> Vec<(String, String)> {
    let Some(mut hh) = store.household.take() else { return Vec::new() };
    let arrived: std::collections::HashSet<Uuid> = resp.changes.iter().filter(|i| i.kind == "share").map(|i| i.id).collect();
    let refused = household_refused(out, resp);
    let (resp, unreadable) = opened(&hh.share.code, resp);
    for (id, fp) in &out.sent {
        match fp {
            Some(fp) => hh.share.known.insert(*id, *fp),
            None => hh.share.known.remove(id),
        };
    }
    // Not on the hub after all: a hub from before 0.7.8 drops these entries without a word.
    // Forgotten here, so they're sent again (and arrive once the hub is updated).
    let house = hh.share.list_id;
    hh.share.known.retain(|id, _| *id == house || !(refused.contains(id) || (out.request.since == 0 && !arrived.contains(id))));
    let local = |store: &Store, id: Uuid| store.shares.iter().find(|s| s.list_id == id && s.household).map(|s| fingerprint(&household_entry(s)));
    let mut to_join = Vec::new();
    for item in resp.changes.iter().filter(|i| i.kind == "share" && i.id != hh.share.list_id) {
        let id = item.id;
        // Changed here since: ours goes up next round.
        if local(store, id) != hh.share.known.get(&id).copied() {
            continue;
        }
        if item.deleted {
            // Taken out of the household: it stops syncing here, and stays as a normal list.
            store.shares.retain(|s| s.list_id != id);
            hh.share.known.remove(&id);
            continue;
        }
        let (Some(hub), Some(code)) = (item.data.get("hub").and_then(Value::as_str), item.data.get("code").and_then(Value::as_str)) else {
            continue;
        };
        if hh.left.contains(&id) {
            continue;
        }
        match store.shares.iter_mut().find(|s| s.list_id == id) {
            Some(share) => {
                share.household = true;
                // A new code (made on another device, or the household moved): sync under that
                // one from now on. What was last synced is kept, so only what changed here goes
                // up, not old copies of what others changed since.
                if share.code != code {
                    *share = Share { hub: hub.into(), code: code.into(), rev: 0, last_sync: None, list_ready: false, ..share.clone() };
                }
                hh.share.known.insert(id, fingerprint(&household_entry(share)));
            }
            None => to_join.push((hub.to_string(), code.to_string())),
        }
    }
    if unreadable == 0 && to_join.is_empty() {
        hh.share.rev = resp.rev;
    }
    store.household = Some(hh);
    to_join
}

// ------------------------------------------------------------------- networking

/// A finished request, handed back to the UI thread.
pub enum Done {
    Synced(Outgoing, Result<SyncResponse, String>),
    Shared { list_id: Uuid, hub: String, result: Result<String, String> },
    Joined { hub: String, code: String, result: Result<SyncResponse, String> },
    /// The old code of a list that got a new one was closed (or couldn't be: nothing to do).
    Closed,
}

pub enum Job {
    Sync { hub: String, out: Outgoing },
    Share { hub: String, list_id: Uuid },
    Join { hub: String, code: String },
    /// A list got a new code: everything under the old one goes from the hub, so the old
    /// code and link stop working. (Hubs from before 0.6.2 don't know this: then the old
    /// copy just stays there, unused.)
    Close { hub: String, code: String },
}

/// RustDo sharing: the free service run for RustDo (Cloudflare, see cloud/), which only
/// takes encrypted lists.
pub const SERVICE: &str = "https://hub.rustdo.app";

/// RustDo sharing's address: [`SERVICE`], or on a computer `RUSTDO_SERVICE_URL` (for
/// testing against a local copy, see cloud/README.md).
pub fn service() -> String {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    if let Ok(url) = std::env::var("RUSTDO_SERVICE_URL") {
        return url.trim_end_matches('/').to_string();
    }
    SERVICE.to_string()
}

/// Whether a hub address is RustDo sharing.
pub fn is_service(hub: &str) -> bool {
    let hub = hub.trim_end_matches('/');
    hub.eq_ignore_ascii_case(SERVICE) || hub.eq_ignore_ascii_case(&service())
}

/// Whether this build can talk to a hub: all of them. The web app needs the hub on an
/// https:// address (a page served over HTTPS may not call a plain-HTTP address).
pub const SUPPORTED: bool = true;

/// Runs the jobs (all at once) and hands back every result together.
pub fn run(jobs: Vec<Job>, ctx: eframe::egui::Context) -> std::sync::mpsc::Receiver<Vec<Done>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let total = jobs.len();
    if total == 0 {
        let _ = tx.send(Vec::new());
        return rx;
    }
    let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(total)));
    for job in jobs {
        let results = results.clone();
        let tx = tx.clone();
        let ctx = ctx.clone();
        run_one(job, move |done| {
            let mut r = results.lock().unwrap_or_else(|e| e.into_inner());
            r.push(done);
            if r.len() == total {
                let _ = tx.send(std::mem::take(&mut *r));
                ctx.request_repaint();
            }
        });
    }
    rx
}

fn post(hub: &str, path: &str, body: Value, done: impl FnOnce(Result<Value, String>) + Send + 'static) {
    let mut request = ehttp::Request::post(format!("{hub}{path}"), body.to_string().into_bytes());
    request.headers.insert("Content-Type", "application/json");
    let hub = hub.to_string();
    ehttp::fetch(request, move |result| {
        let out = match result {
            Ok(r) => {
                let value: Option<Value> = serde_json::from_slice(&r.bytes).ok();
                let message = value.as_ref().and_then(|v| v.get("error")).and_then(Value::as_str).map(str::to_string);
                match (r.ok, value) {
                    (true, Some(v)) => Ok(v),
                    (true, None) => Err(tr("unexpected answer from the hub").to_string()),
                    (false, _) => Err(message.unwrap_or_else(|| tr("the hub refused the request").into())),
                }
            }
            Err(_) if cfg!(target_arch = "wasm32") && hub.starts_with("http://") => Err(trf(
                "can't reach the hub at {hub}. In the web app the hub needs an https:// address (see How syncing works).",
                &[("hub", &hub)],
            )),
            Err(_) => Err(trf("can't reach the hub at {hub}. Is it running, and are you on the same network?", &[("hub", &hub)])),
        };
        done(out);
    });
}

fn parse_sync(v: Result<Value, String>) -> Result<SyncResponse, String> {
    v.and_then(|v| serde_json::from_value(v).map_err(|e| trf("unexpected answer from the hub: {e}", &[("e", &e)])))
}

fn run_one(job: Job, done: impl FnOnce(Done) + Send + 'static) {
    match job {
        Job::Sync { hub, out } => {
            let body = serde_json::to_value(&out.request).unwrap_or(Value::Null);
            post(&hub, "/api/sync", body, move |r| done(Done::Synced(out, parse_sync(r))));
        }
        Job::Share { hub, list_id } => {
            // Encrypted: a new secret, and only the id made from it goes to the hub. A hub
            // from before 0.6 doesn't know ids: it makes a code of its own, and the list is
            // shared unencrypted, as before.
            let secret = match e2e::Secret::generate() {
                Ok(s) => s,
                Err(e) => return done(Done::Shared { list_id, hub, result: Err(e) }),
            };
            let id = secret.list_id();
            let h = hub.clone();
            post(&h, "/api/share", serde_json::json!({ "list_id": list_id, "id": id }), move |r| {
                let result = r.and_then(|v| {
                    let echoed = v.get("id").and_then(Value::as_str).is_some_and(|e| e.eq_ignore_ascii_case(&id));
                    if echoed {
                        return Ok(secret.display());
                    }
                    v.get("code").and_then(Value::as_str).map(str::to_string).ok_or_else(|| tr("unexpected answer from the hub").into())
                });
                done(Done::Shared { list_id, hub, result });
            });
        }
        Job::Close { hub, code } => {
            post(&hub, "/api/share/close", serde_json::json!({ "code": hub_code(&code) }), move |r| {
                if let Err(e) = r {
                    log::warn!(target: "rustdo", "couldn't close an old share code: {e}");
                }
                done(Done::Closed);
            });
        }
        Job::Join { hub, code } => {
            let req = SyncRequest { code: hub_code(&code), since: 0, changes: Vec::new() };
            let body = serde_json::to_value(&req).unwrap_or(Value::Null);
            let h = hub.clone();
            post(&h, "/api/sync", body, move |r| done(Done::Joined { hub, code, result: parse_sync(r) }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn now() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, 22).unwrap().and_hms_opt(9, 0, 0).unwrap()
    }

    /// A miniature hub (same rules as hub/src/store.rs) to sync two stores through.
    #[derive(Default)]
    struct FakeHub {
        list_id: Option<Uuid>,
        rev: u64,
        items: HashMap<Uuid, Item>,
    }

    impl FakeHub {
        fn sync(&mut self, req: &SyncRequest) -> SyncResponse {
            let mut turned_down = Vec::new();
            for c in &req.changes {
                if self.items.get(&c.id).is_some_and(|o| o.modified > c.modified) {
                    turned_down.push(c.id);
                    continue;
                }
                self.rev += 1;
                let mut c = c.clone();
                c.rev = self.rev;
                self.items.insert(c.id, c);
            }
            let changes = self.items.values().filter(|i| i.rev > req.since || turned_down.contains(&i.id)).cloned().collect();
            SyncResponse { list_id: self.list_id.unwrap(), rev: self.rev, changes }
        }
    }

    fn round(store: &mut Store, share: &mut Share, hub: &mut FakeHub, ms: i64) -> usize {
        let out = outgoing(store, share, ms);
        let resp = hub.sync(&out.request);
        let applied = apply(store, share, &out, &resp);
        // As the app: a list change waiting to go up goes straight away.
        if share.list_ready {
            return applied + round(store, share, hub, ms + 1);
        }
        applied
    }

    fn share_for(list_id: Uuid) -> Share {
        Share { list_id, hub: "http://hub:7979".into(), code: "AAAA-BBBB".into(), rev: 0, known: HashMap::new(), last_sync: None, list_base: None, list_ready: false, household: false }
    }

    /// Alice shares "Groceries"; Bob joins (an empty list with the same id).
    fn setup() -> (Store, Share, Store, Share, FakeHub, Uuid) {
        let mut alice = Store::new();
        let list = alice.add_list("Groceries").unwrap();
        alice.add_task("Milk", crate::model::View::List(list), now());
        let mut a_share = share_for(list);
        let mut hub = FakeHub { list_id: Some(list), ..Default::default() };
        round(&mut alice, &mut a_share, &mut hub, 1000);

        let mut bob = Store::new();
        let first = hub.sync(&SyncRequest { code: "AAAA-BBBB".into(), since: 0, changes: Vec::new() });
        let b_share = join(&mut bob, "http://hub:7979", "AAAA-BBBB", &first).unwrap();
        assert!(join(&mut bob, "http://hub:7979", "AAAA-BBBB", &first).is_none());
        (alice, a_share, bob, b_share, hub, list)
    }

    #[test]
    fn chores_lists_and_their_details_sync() {
        let (mut alice, mut a_share, mut bob, mut b_share, mut hub, list) = setup();
        round(&mut bob, &mut b_share, &mut hub, 1500);
        alice.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        let milk = alice.tasks.iter().find(|t| t.title == "Milk").unwrap().id;
        let t = alice.task_mut(milk).unwrap();
        t.assignee = Some("Bob".into());
        t.take_turns = true;
        t.extra.insert("future".into(), serde_json::json!(true));
        round(&mut alice, &mut a_share, &mut hub, 2000);
        round(&mut bob, &mut b_share, &mut hub, 3000);
        assert!(bob.is_chores(list));
        let b = bob.task(milk).unwrap();
        assert_eq!(b.assignee.as_deref(), Some("Bob"));
        assert!(b.take_turns);
        assert_eq!(b.extra.get("future"), Some(&serde_json::json!(true)), "kept for a newer RustDo");
        // A late joiner gets the chores list too.
        let mut carol = Store::new();
        let first = hub.sync(&SyncRequest { code: "AAAA-BBBB".into(), since: 0, changes: Vec::new() });
        join(&mut carol, "http://hub:7979", "AAAA-BBBB", &first).unwrap();
        assert!(carol.is_chores(list));
    }

    #[test]
    fn a_rename_and_chores_at_the_same_time_both_stay() {
        let (mut alice, mut a_share, mut bob, mut b_share, mut hub, list) = setup();
        round(&mut bob, &mut b_share, &mut hub, 1500);
        // Alice makes it a chores list while Bob, offline, renames it.
        alice.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        bob.lists.iter_mut().find(|l| l.id == list).unwrap().name = "House jobs".into();
        round(&mut alice, &mut a_share, &mut hub, 2000);
        round(&mut bob, &mut b_share, &mut hub, 3000);
        round(&mut bob, &mut b_share, &mut hub, 3500);
        round(&mut alice, &mut a_share, &mut hub, 4000);
        for s in [&alice, &bob] {
            let l = s.lists.iter().find(|l| l.id == list).unwrap();
            assert_eq!(l.name, "House jobs");
            assert!(l.chores, "the rename didn't undo chores");
        }
        // Turning chores off still goes through.
        bob.lists.iter_mut().find(|l| l.id == list).unwrap().chores = false;
        round(&mut bob, &mut b_share, &mut hub, 5000);
        round(&mut alice, &mut a_share, &mut hub, 6000);
        assert!(!alice.is_chores(list));
    }

    /// One round of a store's household with its hub; the lists it asks to join are joined
    /// through `lists`.
    fn household_round(store: &mut Store, hub: &mut FakeHub, lists: &mut FakeHub, ms: i64) -> usize {
        let out = household_outgoing(store, ms).unwrap();
        let resp = hub.sync(&out.request);
        let joins = household_apply(store, &out, &resp);
        let n = joins.len();
        for (hub_url, code) in joins {
            let first = lists.sync(&SyncRequest { code: code.clone(), since: 0, changes: Vec::new() });
            let mut share = join(store, &hub_url, &code, &first).unwrap();
            share.household = true;
            store.shares.push(share);
        }
        n
    }

    #[test]
    fn lists_shared_with_the_household_show_up_for_everyone_in_it() {
        let house = Uuid::new_v4();
        let mut hub = FakeHub { list_id: Some(house), ..Default::default() };
        let mut alice = Store::new();
        let list = alice.add_list("Shopping").unwrap();
        alice.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        alice.add_task("Milk", crate::model::View::List(list), now());
        let mut a_share = Share { household: true, ..share_for(list) };
        let mut lists = FakeHub { list_id: Some(list), ..Default::default() };
        round(&mut alice, &mut a_share, &mut lists, 1000);
        alice.shares.push(a_share);
        alice.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        household_round(&mut alice, &mut hub, &mut lists, 1100);
        assert_eq!(hub.items.get(&list).map(|i| i.kind.as_str()), Some("share"));

        // Bob joins the household: he gets the list (a chores list, with its tasks).
        let mut bob = Store::new();
        bob.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        assert_eq!(household_round(&mut bob, &mut hub, &mut lists, 2000), 1);
        assert!(bob.is_chores(list));
        assert_eq!(bob.lists.iter().find(|l| l.id == list).unwrap().name, "Shopping");
        assert!(bob.tasks.iter().any(|t| t.title == "Milk"));
        // Caught up: nothing more to join, nothing to send.
        assert_eq!(household_round(&mut bob, &mut hub, &mut lists, 2100), 0);
        assert!(household_outgoing(&bob, 2200).unwrap().request.changes.is_empty());
        assert!(bob.shares.iter().all(|s| s.household));

        // Alice takes it out of the household: it stops syncing for Bob, who keeps his copy.
        alice.shares.retain(|s| s.list_id != list);
        household_round(&mut alice, &mut hub, &mut lists, 3000);
        household_round(&mut bob, &mut hub, &mut lists, 3100);
        assert!(bob.shares.is_empty());
        assert!(bob.tasks.iter().any(|t| t.title == "Milk"));
    }

    #[test]
    fn a_moved_list_keeps_what_others_changed() {
        let house = Uuid::new_v4();
        let (mut alice, _, mut bob, mut b_share, mut old, list) = setup();
        round(&mut bob, &mut b_share, &mut old, 1500);
        let milk = alice.tasks[0].id;
        assert!(bob.task(milk).is_some());
        // Alice moves it to a new code, then changes it; Bob still has the old copy.
        let mut new = FakeHub { list_id: Some(list), ..Default::default() };
        let mut a_share = Share { code: "CCCC-DDDD".into(), household: true, ..share_for(list) };
        alice.task_mut(milk).unwrap().title = "Oat milk".into();
        round(&mut alice, &mut a_share, &mut new, 2000);
        alice.shares.push(a_share);
        alice.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        let mut hub = FakeHub { list_id: Some(house), ..Default::default() };
        household_round(&mut alice, &mut hub, &mut new, 2100);
        // Bob already has the list, so it isn't joined again: it changes over to the new code.
        bob.shares.push(b_share);
        bob.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        assert_eq!(household_round(&mut bob, &mut hub, &mut new, 3000), 0);
        let mut b_share = bob.shares.remove(0);
        assert_eq!((b_share.code.as_str(), b_share.household), ("CCCC-DDDD", true));
        round(&mut bob, &mut b_share, &mut new, 3100);
        assert_eq!(bob.task(milk).unwrap().title, "Oat milk");
        assert_eq!(bob.lists.iter().filter(|l| l.id == list).count(), 1);
    }

    #[test]
    fn a_household_on_an_old_hub_recovers_once_its_updated() {
        let house = Uuid::new_v4();
        let mut hub = FakeHub { list_id: Some(house), ..Default::default() };
        let mut alice = Store::new();
        let list = alice.add_list("Shopping").unwrap();
        alice.shares.push(Share { household: true, ..share_for(list) });
        alice.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        // An old hub keeps the household's own item and drops the lists.
        let old = |hub: &mut FakeHub, out: &Outgoing| {
            let mut req = out.request.clone();
            req.changes.retain(|c| c.kind != "share");
            hub.sync(&req)
        };
        for ms in [1000, 2000] {
            let out = household_outgoing(&alice, ms).unwrap();
            let resp = old(&mut hub, &out);
            assert_eq!(household_refused(&out, &resp), [list], "sent again each round");
            household_apply(&mut alice, &out, &resp);
            assert_eq!(alice.shares.len(), 1, "it keeps syncing here");
        }
        // 0.7.11 and before took it as sent: found out when everything is asked for again.
        let entry = fingerprint(&household_entry(&alice.shares[0]));
        let hh = alice.household.as_mut().unwrap();
        hh.share.known.insert(list, entry);
        hh.share.rev = 0;
        let out = household_outgoing(&alice, 3000).unwrap();
        assert!(out.request.changes.is_empty());
        let resp = old(&mut hub, &out);
        household_apply(&mut alice, &out, &resp);
        // The hub is updated: the list gets there.
        let out = household_outgoing(&alice, 4000).unwrap();
        let resp = hub.sync(&out.request);
        assert!(household_refused(&out, &resp).is_empty());
        household_apply(&mut alice, &out, &resp);
        assert!(hub.items.contains_key(&list));
        assert!(household_outgoing(&alice, 5000).unwrap().request.changes.is_empty());
    }

    #[test]
    fn a_list_left_on_one_device_isnt_joined_again() {
        let house = Uuid::new_v4();
        let list = Uuid::new_v4();
        let mut hub = FakeHub { list_id: Some(house), ..Default::default() };
        let mut lists = FakeHub { list_id: Some(list), ..Default::default() };
        let mut alice = Store::new();
        alice.lists.push(TaskList::new(list, "Shopping"));
        let mut a_share = Share { household: true, ..share_for(list) };
        round(&mut alice, &mut a_share, &mut lists, 1000);
        alice.shares.push(a_share);
        alice.household = Some(Household::new(house, "http://hub".into(), "HOUS-E123".into()));
        household_round(&mut alice, &mut hub, &mut lists, 1100);
        let mut bob = Store::new();
        let mut hh = Household::new(house, "http://hub".into(), "HOUS-E123".into());
        hh.left.push(list);
        bob.household = Some(hh);
        assert_eq!(household_round(&mut bob, &mut hub, &mut lists, 2000), 0);
        assert!(bob.shares.is_empty());
        assert!(household_outgoing(&bob, 2100).unwrap().request.changes.is_empty());
    }

    #[test]
    fn list_fields_from_a_newer_version_survive_a_rename() {
        let (mut alice, mut sa, mut bob, mut sb, mut hub, list) = setup();
        let kind = |s: &Store| s.lists.iter().find(|l| l.id == list).unwrap().extra.get("kind").cloned();
        alice.lists.iter_mut().find(|l| l.id == list).unwrap().extra.insert("kind".into(), "shopping".into());
        // At the same time as a rename on the other device, which doesn't know the field.
        bob.rename_list(list, "Groceries");
        // A list's own change goes up in a second round, right after catching up.
        for ms in [2000, 2001] {
            round(&mut alice, &mut sa, &mut hub, ms);
        }
        for ms in [3000, 3001] {
            round(&mut bob, &mut sb, &mut hub, ms);
        }
        round(&mut alice, &mut sa, &mut hub, 4000);
        for s in [&alice, &bob] {
            assert_eq!(s.list_name(list), "Groceries");
            assert_eq!(kind(s), Some("shopping".into()));
        }
        // Taken off again.
        alice.lists.iter_mut().find(|l| l.id == list).unwrap().extra.clear();
        for ms in [5000, 5001] {
            round(&mut alice, &mut sa, &mut hub, ms);
        }
        round(&mut bob, &mut sb, &mut hub, 6000);
        assert_eq!(kind(&bob), None);
    }

    #[test]
    fn encrypted_lists_sync_without_the_hub_seeing_them() {
        let secret = e2e::Secret::generate().unwrap().display();
        let mut alice = Store::new();
        let list = alice.add_list("Groceries").unwrap();
        alice.add_task("Milk", crate::model::View::List(list), now());
        let mut a_share = Share { code: secret.clone(), ..share_for(list) };
        let mut hub = FakeHub { list_id: Some(list), ..Default::default() };
        let out = outgoing(&alice, &a_share, 1000);
        assert_eq!(out.request.code, e2e::Secret::parse(&secret).unwrap().list_id(), "only the id goes to the hub");
        apply(&mut alice, &mut a_share, &out, &hub.sync(&out.request));
        let on_hub = serde_json::to_string(&hub.items.values().collect::<Vec<_>>()).unwrap();
        assert!(!on_hub.contains("Milk") && !on_hub.contains("Groceries"), "the hub sees no names: {on_hub}");
        assert!(hub.items.values().all(|i| e2e::is_sealed(&i.data)));

        // Bob joins with the code (as a link, even) and reads everything.
        let link = e2e::Secret::parse(&secret).unwrap().link();
        let code = normalize_code(&link).unwrap();
        assert_eq!(code, secret);
        let first = hub.sync(&SyncRequest { code: hub_code(&code), since: 0, changes: Vec::new() });
        let mut bob = Store::new();
        let mut b_share = join(&mut bob, "http://hub:7979", &code, &first).unwrap();
        assert_eq!(bob.list_name(list), "Groceries");
        assert_eq!(titles(&bob, list), ["Milk"]);

        // Bob's change reaches Alice.
        bob.add_task("Eggs", crate::model::View::List(list), now());
        round(&mut bob, &mut b_share, &mut hub, 2000);
        round(&mut alice, &mut a_share, &mut hub, 3000);
        assert_eq!(titles(&alice, list), ["Eggs", "Milk"]);

        // Something the hub changed (or a newer RustDo's format) isn't taken in, and is
        // asked for again next time instead of being skipped for good.
        let rev_before = a_share.rev;
        let eggs = *hub.items.iter().find(|(_, i)| i.kind == "task" && i.modified == 2000).unwrap().0;
        hub.rev += 1;
        let tampered = hub.items.get_mut(&eggs).unwrap();
        tampered.rev = hub.rev;
        tampered.data["c"] = serde_json::json!("AAAA");
        round(&mut alice, &mut a_share, &mut hub, 4000);
        assert_eq!(titles(&alice, list), ["Eggs", "Milk"], "nothing lost or garbled");
        assert_eq!(a_share.rev, rev_before, "not moved on: it comes again");
    }

    #[test]
    fn shared_notes_sync_both_ways_encrypted() {
        use crate::notes::Notes;
        let secret = e2e::Secret::generate().unwrap().display();
        let mut alice = Notes::default();
        let id = alice.add(now(), None);
        alice.get_mut(id).unwrap().text = "Gift ideas\nBook".into();
        alice.get_mut(id).unwrap().section = Some("Home".into());
        let share_id = Uuid::new_v4();
        let mut a = NoteShare { note: id, share: Share { code: secret.clone(), ..share_for(share_id) } };
        let mut hub = FakeHub { list_id: Some(share_id), ..Default::default() };
        let out = note_outgoing(&alice, &a, 1000);
        note_apply(&mut alice, &mut a, &out, &hub.sync(&out.request));
        let on_hub = serde_json::to_string(&hub.items.values().collect::<Vec<_>>()).unwrap();
        assert!(!on_hub.contains("Gift") && !on_hub.contains("Book"), "the hub can't read it: {on_hub}");

        // Bob joins: the note arrives (without Alice's section).
        let first = hub.sync(&SyncRequest { code: hub_code(&secret), since: 0, changes: Vec::new() });
        let mut bob = Notes::default();
        let (note, mut b) = join_note("https://hub", &secret, &first, now()).expect("a note");
        assert_eq!(note.id, id);
        assert_eq!(note.text, "Gift ideas\nBook");
        assert_eq!(note.section, None);
        bob.notes.push(note);
        // A list's code isn't taken for a note.
        assert!(join_note("https://hub", "K7QM-2XPD", &SyncResponse { list_id: share_id, rev: 0, changes: vec![] }, now()).is_none());

        // Bob edits; Alice gets it, and keeps her section.
        bob.get_mut(id).unwrap().text = "Gift ideas\nBook\nScarf".into();
        let out = note_outgoing(&bob, &b, 2000);
        note_apply(&mut bob, &mut b, &out, &hub.sync(&out.request));
        let out = note_outgoing(&alice, &a, 3000);
        assert!(out.request.changes.is_empty(), "nothing new from Alice");
        assert!(note_apply(&mut alice, &mut a, &out, &hub.sync(&out.request)));
        assert_eq!(alice.get(id).unwrap().text, "Gift ideas\nBook\nScarf");
        assert_eq!(alice.get(id).unwrap().section.as_deref(), Some("Home"));

        // Deleting it on Bob's side doesn't delete Alice's.
        bob.notes.clear();
        let out = note_outgoing(&bob, &b, 4000);
        assert!(out.request.changes.iter().all(|c| !c.deleted || c.id != id));
    }

    #[test]
    fn old_codes_stay_unencrypted() {
        assert_eq!(hub_code("K7QM-2XPD"), "K7QM-2XPD");
        assert!(!is_encrypted("K7QM-2XPD"));
        assert_eq!(normalize_code("k7qm 2xpd").as_deref(), Some("K7QM-2XPD"));
        assert_eq!(normalize_code("K7QM-2XPD-ABCD"), None);
    }

    fn titles(store: &Store, list: Uuid) -> Vec<String> {
        let mut t: Vec<String> = store.tasks.iter().filter(|t| t.list_id == list).map(|t| t.title.clone()).collect();
        t.sort();
        t
    }

    #[test]
    fn join_gets_name_and_tasks() {
        let (_, _, bob, _, _, list) = setup();
        assert_eq!(bob.list_name(list), "Groceries");
        assert_eq!(titles(&bob, list), ["Milk"]);
    }

    #[test]
    fn edits_adds_and_deletes_flow_both_ways() {
        let (mut alice, mut a, mut bob, mut b, mut hub, list) = setup();
        bob.add_task("Eggs", crate::model::View::List(list), now());
        let milk = bob.tasks.iter().find(|t| t.title == "Milk").unwrap().id;
        bob.task_mut(milk).unwrap().done = true;
        round(&mut bob, &mut b, &mut hub, 2000);
        round(&mut alice, &mut a, &mut hub, 2001);
        assert_eq!(titles(&alice, list), ["Eggs", "Milk"]);
        assert!(alice.task(milk).unwrap().done);

        alice.remove_task(milk);
        round(&mut alice, &mut a, &mut hub, 3000);
        round(&mut bob, &mut b, &mut hub, 3001);
        assert_eq!(titles(&bob, list), ["Eggs"]);
        // Nothing left to send once everyone is caught up.
        assert!(outgoing(&bob, &b, 4000).request.changes.is_empty());
        assert!(outgoing(&alice, &a, 4000).request.changes.is_empty());
    }

    #[test]
    fn my_day_stays_personal() {
        let (mut alice, mut a, mut bob, mut b, mut hub, list) = setup();
        let milk = alice.tasks.iter().find(|t| t.list_id == list).unwrap().id;
        alice.task_mut(milk).unwrap().my_day = Some(now().date());
        // Adding to My Day isn't a shared change at all.
        assert!(outgoing(&alice, &a, 2000).request.changes.is_empty());
        alice.task_mut(milk).unwrap().important = true;
        round(&mut alice, &mut a, &mut hub, 2000);
        round(&mut bob, &mut b, &mut hub, 2001);
        let bobs = bob.task(milk).unwrap();
        assert!(bobs.important);
        assert_eq!(bobs.my_day, None);
        assert_eq!(alice.task(milk).unwrap().my_day, Some(now().date()));
    }

    #[test]
    fn rename_syncs() {
        let (mut alice, mut a, mut bob, mut b, mut hub, list) = setup();
        alice.rename_list(list, "Shopping");
        round(&mut alice, &mut a, &mut hub, 2000);
        round(&mut bob, &mut b, &mut hub, 2001);
        assert_eq!(bob.list_name(list), "Shopping");
    }

    #[test]
    fn edit_made_while_syncing_is_kept() {
        let (mut alice, mut a, mut bob, mut b, mut hub, list) = setup();
        let milk = alice.tasks.iter().find(|t| t.list_id == list).unwrap().id;
        alice.task_mut(milk).unwrap().title = "Milk (2%)".into();
        round(&mut alice, &mut a, &mut hub, 2000);
        // Bob's request goes out, then he edits Milk before the answer arrives.
        let out = outgoing(&bob, &b, 2001);
        let resp = hub.sync(&out.request);
        bob.task_mut(milk).unwrap().title = "Oat milk".into();
        apply(&mut bob, &mut b, &out, &resp);
        assert_eq!(bob.task(milk).unwrap().title, "Oat milk");
        // ...and it reaches Alice next round, as the newest edit.
        round(&mut bob, &mut b, &mut hub, 3000);
        round(&mut alice, &mut a, &mut hub, 3001);
        assert_eq!(alice.task(milk).unwrap().title, "Oat milk");
    }

    #[test]
    fn tasks_moved_out_are_removed_for_others() {
        let (mut alice, mut a, mut bob, mut b, mut hub, list) = setup();
        let milk = alice.tasks.iter().find(|t| t.list_id == list).unwrap().id;
        let private = alice.default_list;
        alice.task_mut(milk).unwrap().list_id = private;
        round(&mut alice, &mut a, &mut hub, 2000);
        round(&mut bob, &mut b, &mut hub, 2001);
        assert!(titles(&bob, list).is_empty());
        // Alice still has it, in her own list.
        assert_eq!(alice.task(milk).unwrap().list_id, private);
    }

    #[test]
    fn hub_address_and_code_input() {
        assert_eq!(normalize_hub("192.168.1.20").as_deref(), Some("http://192.168.1.20:7979"));
        assert_eq!(normalize_hub(" 192.168.1.20:8080/ ").as_deref(), Some("http://192.168.1.20:8080"));
        assert_eq!(normalize_hub("http://nas.local:7979").as_deref(), Some("http://nas.local:7979"));
        assert_eq!(normalize_hub("https://hub.example.ts.net").as_deref(), Some("https://hub.example.ts.net"));
        assert_eq!(normalize_hub(""), None);
        assert_eq!(normalize_code("k7qm 2xpd").as_deref(), Some("K7QM-2XPD"));
        assert_eq!(normalize_code("K7QM-2XP"), None);
    }
}
