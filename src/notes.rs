//! Sticky notes: a wall of notes in the app (a column on a phone). On Windows and Linux a
//! note can also go on the desktop as its own small borderless window. Notes live in
//! `notes.json` next to the task file, separate from the task store: they're never part of
//! shared lists, and only "Sync my devices" carries them between your own devices.

use crate::i18n::{tr, trf};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Sticky notes as their own desktop windows (Windows and Linux).
pub const SUPPORTED: bool = cfg!(not(any(target_os = "android", target_arch = "wasm32")));

/// The web app and the Android app: notes only on the wall (every platform has the wall,
/// a column of notes on a phone; Windows and Linux can also put a note on the desktop).
pub const WALL: bool = cfg!(any(target_arch = "wasm32", target_os = "android"));

/// Sticky notes in any form: desktop windows, or the wall (web, Android).
pub const AVAILABLE: bool = SUPPORTED || WALL;


/// Room between notes (and from the wall's edge) when placing them.
pub const WALL_GAP: f32 = 16.0;

/// Ready-made note colours (any other colour can be picked too).
pub const PRESETS: [(&str, [u8; 3]); 8] = [
    ("Yellow", [0xFF, 0xF1, 0x76]),
    ("Green", [0xC5, 0xE8, 0xB7]),
    ("Pink", [0xF8, 0xBB, 0xD0]),
    ("Purple", [0xD7, 0xC4, 0xF0]),
    ("Blue", [0xB3, 0xDB, 0xF7]),
    ("Orange", [0xFF, 0xCC, 0x80]),
    ("Gray", [0xE0, 0xE0, 0xE0]),
    ("Charcoal", [0x3A, 0x3A, 0x3A]),
];

/// A preset colour's name in the current language (for its tooltip).
pub fn colour_name(name: &str) -> &'static str {
    match name {
        "Yellow" => tr("Yellow"),
        "Green" => tr("Green"),
        "Pink" => tr("Pink"),
        "Purple" => tr("Purple"),
        "Blue" => tr("Blue"),
        "Orange" => tr("Orange"),
        "Gray" => tr("Gray"),
        _ => tr("Charcoal"),
    }
}

pub const MIN_TEXT_SIZE: f32 = 10.0;
pub const MAX_TEXT_SIZE: f32 = 48.0;
pub const DEFAULT_SIZE: [f32; 2] = [280.0, 280.0];

fn default_text_size() -> f32 {
    16.0
}

fn default_size() -> [f32; 2] {
    DEFAULT_SIZE
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StickyNote {
    pub id: Uuid,
    #[serde(default)]
    pub text: String,
    /// Background colour (sRGB).
    pub color: [u8; 3],
    /// Text colour; `None` picks black or white automatically to suit the note colour.
    #[serde(default)]
    pub text_color: Option<[u8; 3]>,
    #[serde(default = "default_text_size")]
    pub text_size: f32,
    /// Windows and Linux: also shown on the desktop as its own window (only when asked
    /// for; closing the window takes it off the desktop, and it stays on the wall).
    #[serde(default)]
    pub open: bool,
    /// Stays above other windows.
    #[serde(default)]
    pub on_top: bool,
    /// Where it sits on the wall (top-left corner, in points).
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
    /// Its desktop window's last position on screen (outer corner, in points).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_pos: Option<[f32; 2]>,
    #[serde(default = "default_size")]
    pub size: [f32; 2],
    pub created: NaiveDateTime,
    pub updated: NaiveDateTime,
    /// A picture behind the text (a built-in background or your own), tinted with the
    /// note's colour so the text stays readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<crate::backgrounds::Background>,
    /// Place in the phone column (smaller first; 0 = not arranged yet, newest first).
    /// Synced, so your phones agree; the wall on wider screens uses `pos` instead.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub order: i64,
    /// Kept at the top of the wall.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pinned: bool,
    /// The one section it's grouped under ("Shopping", "Tech", …), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Put away in the Archive (restore it from there).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    /// Where an imported note came from ("keep:…", "msnotes:…"), so importing again
    /// doesn't add it twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// A pinned list: this card shows that list's tasks instead of text (see pinned.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Uuid>,
    /// A pinned list's card also shows its completed tasks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_done: bool,
    /// Desktop: the window is folded up to its title bar (per device, not synced).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub collapsed: bool,
    /// Desktop: how solid its window's paper is, in percent (100 = not see-through).
    #[serde(default = "full_opacity", skip_serializing_if = "is_full_opacity")]
    pub opacity: u8,
}

/// The least a window's paper may be (below this the note is hard to find and read).
pub const MIN_OPACITY: u8 = 30;

fn full_opacity() -> u8 {
    100
}

fn is_full_opacity(o: &u8) -> bool {
    *o >= 100
}

/// Checklist lines are ordinary text starting with these, so older versions (and other
/// apps the text is copied to) still show them, just without tick boxes.
pub const UNCHECKED: &str = "☐ ";
pub const CHECKED: &str = "☑ ";

/// A heading in the phone column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Group {
    Pinned,
    /// Notes shared with others (not pinned).
    Shared,
    Section(String),
    /// Notes without a section.
    Other,
}

impl Group {
    /// How a folded group is remembered (`Notes::collapsed_groups`).
    pub fn key(&self) -> String {
        match self {
            Group::Pinned => "pinned".into(),
            Group::Shared => "shared".into(),
            Group::Section(name) => format!("section:{}", name.to_lowercase()),
            Group::Other => "other".into(),
        }
    }
}

/// One line of a checklist note.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckItem {
    pub text: String,
    pub done: bool,
}

impl StickyNote {
    pub fn new(now: NaiveDateTime, color: [u8; 3]) -> Self {
        Self {
            id: Uuid::new_v4(),
            text: String::new(),
            color,
            text_color: None,
            text_size: default_text_size(),
            open: false,
            on_top: false,
            pos: None,
            window_pos: None,
            size: DEFAULT_SIZE,
            created: now,
            updated: now,
            picture: None,
            order: 0,
            pinned: false,
            section: None,
            archived: false,
            source_id: None,
            list: None,
            show_done: false,
            collapsed: false,
            opacity: 100,
        }
    }

    /// Whether it's a checklist: every non-empty line is a ☐ / ☑ item, except perhaps a
    /// first line as its heading ("Groceries").
    pub fn is_checklist(&self) -> bool {
        let lines: Vec<&str> = self.text.lines().filter(|l| !l.trim().is_empty()).collect();
        let is_item = |l: &&str| l.starts_with(UNCHECKED) || l.starts_with(CHECKED);
        let rest = match lines.first() {
            Some(first) if !is_item(first) => &lines[1..],
            _ => &lines[..],
        };
        !rest.is_empty() && rest.iter().all(is_item)
    }

    /// A checklist's heading (its first line, when that isn't an item).
    pub fn heading(&self) -> Option<&str> {
        let first = self.text.lines().find(|l| !l.trim().is_empty())?;
        (!first.starts_with(UNCHECKED) && !first.starts_with(CHECKED)).then_some(first.trim())
    }

    /// The checklist's items (for a checklist note).
    pub fn items(&self) -> Vec<CheckItem> {
        self.text
            .lines()
            .filter(|l| l.starts_with(UNCHECKED) || l.starts_with(CHECKED))
            .map(|l| match l.strip_prefix(CHECKED) {
                Some(rest) => CheckItem { text: rest.to_string(), done: true },
                None => CheckItem { text: l.strip_prefix(UNCHECKED).unwrap_or(l).to_string(), done: false },
            })
            .collect()
    }

    /// The note as a list: its name (the heading or first line) and a task for each
    /// checklist item, or each other line (bullets like "- " or "• " dropped).
    pub fn as_list(&self) -> (String, Vec<CheckItem>) {
        if self.is_checklist() {
            let name = self.heading().map(str::to_string).unwrap_or_else(|| tr("Sticky note").to_string());
            let items = self.items().into_iter().filter(|i| !i.text.trim().is_empty()).map(|i| CheckItem { text: i.text.trim().to_string(), ..i }).collect();
            return (name, items);
        }
        let mut lines = self.text.lines().map(str::trim).filter(|l| !l.is_empty());
        let name = lines.next().unwrap_or(tr("Sticky note")).to_string();
        let items = lines
            .map(|l| {
                let l = ["- ", "* ", "• ", "– "].iter().find_map(|b| l.strip_prefix(b)).unwrap_or(l);
                CheckItem { text: l.trim().to_string(), done: false }
            })
            .filter(|i| !i.text.is_empty())
            .collect();
        (name, items)
    }

    /// Writes `items` back as the note's text (after its heading, if it has one).
    pub fn set_items(&mut self, items: &[CheckItem]) {
        let lines = items.iter().map(|i| format!("{}{}", if i.done { CHECKED } else { UNCHECKED }, i.text.trim_end()));
        self.text = self.heading().map(str::to_string).into_iter().chain(lines).collect::<Vec<_>>().join("\n");
    }

    /// Turns the note into a checklist (each line an item) or back into plain text.
    pub fn set_checklist(&mut self, on: bool) {
        if on == self.is_checklist() {
            return;
        }
        if on {
            let items: Vec<CheckItem> = self
                .text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| CheckItem { text: l.to_string(), done: false })
                .collect();
            // Every line becomes an item (no heading: the old text has no item lines).
            self.text.clear();
            if items.is_empty() {
                self.text = UNCHECKED.to_string();
            } else {
                self.set_items(&items);
            }
        } else {
            let heading = self.heading().map(str::to_string);
            self.text = heading.into_iter().chain(self.items().into_iter().map(|i| i.text)).collect::<Vec<_>>().join("\n");
        }
    }

    /// The colour the text is drawn in.
    pub fn ink(&self) -> [u8; 3] {
        self.text_color.unwrap_or_else(|| auto_text_color(self.color))
    }

    /// Whether the note's text or section holds `query` (which must already be lowercase).
    pub fn matches_query(&self, query: &str) -> bool {
        self.text.to_lowercase().contains(query) || self.section.as_deref().is_some_and(|s| s.to_lowercase().contains(query))
    }

    /// The first line holding `query` (lowercase) other than the title, without its
    /// checklist box, shortened to about `max` characters around the match.
    pub fn snippet(&self, query: &str, max: usize) -> Option<String> {
        let title = self.title();
        let line = self
            .text
            .lines()
            .map(|l| l.strip_prefix(UNCHECKED).or_else(|| l.strip_prefix(CHECKED)).unwrap_or(l).trim())
            .filter(|l| !l.is_empty() && *l != title)
            .find(|l| l.to_lowercase().contains(query))?;
        let chars: Vec<char> = line.chars().collect();
        if chars.len() <= max {
            return Some(line.to_string());
        }
        // Start a little before the match, so it's in view.
        let lower: Vec<char> = line.to_lowercase().chars().collect();
        let q: Vec<char> = query.chars().collect();
        let at = (0..lower.len().saturating_sub(q.len()) + 1).find(|&i| lower[i..].starts_with(&q)).unwrap_or(0);
        let start = at.saturating_sub(max / 3).min(chars.len().saturating_sub(max));
        let end = (start + max).min(chars.len());
        let mut out: String = chars[start..end].iter().collect();
        if start > 0 {
            out.insert(0, '…');
        }
        if end < chars.len() {
            out.push('…');
        }
        Some(out)
    }

    /// First non-empty line, for lists and window titles (without a checklist box).
    pub fn title(&self) -> &str {
        self.text
            .lines()
            .map(|l| l.strip_prefix(UNCHECKED).or_else(|| l.strip_prefix(CHECKED)).unwrap_or(l).trim())
            .find(|l| !l.is_empty())
            .unwrap_or(tr("Empty note"))
    }
}

/// All notes, as saved in `notes.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Notes {
    #[serde(default)]
    pub notes: Vec<StickyNote>,
    /// Groups folded away in the phone column ("pinned", "section:Shopping", "other").
    /// Per device: not synced.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub collapsed_groups: Vec<String>,
    /// Desktop: the notes have been moved to the wall (0.5.6). Before, `pos` was where
    /// each note's window sat on screen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wall_layout: bool,
    /// Desktop: every note was taken off the desktop once (0.5.7). Older versions put new
    /// and synced notes there by themselves; from now on only the ones you ask for go.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub desktop_opt_in: bool,
    /// Wide walls: the notes under their sections (Pinned, each section, Other notes)
    /// instead of where they were placed. Per device: not synced.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grouped: bool,
    /// Notes shared with others (each with its own code). Per device: not synced.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<crate::sync::NoteShare>,
}

impl Notes {
    /// The sections in use (not archived), sorted, for the menus and filter chips.
    pub fn sections(&self) -> Vec<String> {
        let mut v: Vec<String> = self.notes.iter().filter(|n| !n.archived).filter_map(|n| n.section.clone()).collect();
        v.sort_by_key(|s| s.to_lowercase());
        v.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        v
    }

    /// The card of a pinned list, if it's pinned.
    pub fn card_for(&self, list: Uuid) -> Option<&StickyNote> {
        self.notes.iter().find(|n| n.list == Some(list))
    }

    /// The lists that have a card.
    pub fn pinned_lists(&self) -> Vec<Uuid> {
        self.notes.iter().filter_map(|n| n.list).collect()
    }

    pub fn get(&self, id: Uuid) -> Option<&StickyNote> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn get_mut(&mut self, id: Uuid) -> Option<&mut StickyNote> {
        self.notes.iter_mut().find(|n| n.id == id)
    }

    /// Desktop, once: every note comes off the desktop (put back the ones you want with
    /// 🖥), and notes that were desktop windows keep their screen place as the window's
    /// place for next time, and are laid out afresh on the wall. `was_wall`: the notes were
    /// already on a wall (the 0.5.4 setting), so `pos` is a wall place. Returns whether
    /// anything changed.
    pub fn move_to_wall(&mut self, was_wall: bool) -> bool {
        let mut changed = false;
        if !self.desktop_opt_in {
            self.desktop_opt_in = true;
            for n in &mut self.notes {
                n.open = false;
            }
            changed = true;
        }
        if self.wall_layout {
            return changed;
        }
        self.wall_layout = true;
        if !was_wall {
            for n in &mut self.notes {
                if n.window_pos.is_none() {
                    n.window_pos = n.pos;
                }
                n.pos = None;
            }
        }
        true
    }

    /// A new note on the wall. It takes the colour of the newest note (so "+" on a pink
    /// note makes another pink one), or yellow.
    pub fn add(&mut self, now: NaiveDateTime, near: Option<[f32; 2]>) -> Uuid {
        let color = self.notes.last().map_or(PRESETS[0].1, |n| n.color);
        let mut note = StickyNote::new(now, color);
        // Cascade new notes a little so they don't sit exactly on top of each other.
        note.pos = near.map(|[x, y]| [x + 32.0, y + 32.0]);
        let id = note.id;
        self.notes.push(note);
        id
    }

    pub fn remove(&mut self, id: Uuid) {
        self.notes.retain(|n| n.id != id);
    }

    /// Brings in notes from a backup without losing any here: new notes are added (on the
    /// wall, not the desktop), and a
    /// note that exists in both keeps whichever version was edited last.
    /// Returns (added, updated).
    pub fn merge(&mut self, other: &Notes) -> (usize, usize) {
        let (mut added, mut updated) = (0, 0);
        for theirs in &other.notes {
            match self.notes.iter_mut().find(|n| n.id == theirs.id) {
                Some(ours) => {
                    if theirs.updated > ours.updated {
                        let (open, window_pos) = (ours.open, ours.window_pos);
                        *ours = theirs.clone();
                        ours.open = open;
                        ours.window_pos = window_pos;
                        updated += 1;
                    }
                }
                None => {
                    let mut n = theirs.clone();
                    n.open = false;
                    self.notes.push(n);
                    added += 1;
                }
            }
        }
        self.repair();
        (added, updated)
    }

    /// Adds imported notes (Google Keep, Microsoft Sticky Notes), skipping ones already
    /// here from an earlier import (same `source_id`).
    /// Returns how many were added.
    pub fn import(&mut self, notes: Vec<StickyNote>) -> usize {
        let mut added = 0;
        for n in notes {
            let dup = n.source_id.is_some() && self.notes.iter().any(|o| o.source_id == n.source_id);
            if !dup {
                self.notes.push(n);
                added += 1;
            }
        }
        if added > 0 {
            self.repair();
        }
        added
    }

    /// Web wall: gives notes without a place (new, or from a desktop backup whose positions
    /// were screen coordinates far off the wall) a free spot. Returns whether any moved.
    pub fn place_unplaced(&mut self, wall_width: f32) -> bool {
        let limit = (wall_width * 3.0).max(4000.0);
        let mut moved = false;
        for i in 0..self.notes.len() {
            if self.notes[i].archived {
                continue;
            }
            let ok = self.notes[i].pos.is_some_and(|[x, y]| x >= 0.0 && y >= 0.0 && x < limit && y < limit);
            if !ok {
                self.notes[i].pos = Some(self.free_spot(i, wall_width));
                moved = true;
            }
        }
        moved
    }

    /// The first grid slot (left to right, top to bottom) not covered by another note.
    fn free_spot(&self, skip: usize, wall_width: f32) -> [f32; 2] {
        let [w, h] = self.notes[skip].size;
        let step_x = w + WALL_GAP;
        let cols = ((wall_width - WALL_GAP) / step_x).floor().max(1.0) as usize;
        for slot in 0.. {
            let (col, row) = (slot % cols, slot / cols);
            let x = WALL_GAP + col as f32 * step_x;
            let y = WALL_GAP + row as f32 * (h + WALL_GAP);
            let taken = self.notes.iter().enumerate().any(|(j, n)| {
                j != skip
                    && !n.archived
                    && n.pos.is_some_and(|[nx, ny]| {
                        x < nx + n.size[0] && nx < x + w && y < ny + n.size[1] && ny < y + h
                    })
            });
            if !taken {
                return [x, y];
            }
        }
        unreachable!()
    }

    /// Web wall: lines every note up in rows that fit `wall_width`, oldest first.
    pub fn tidy(&mut self, wall_width: f32) {
        // Pinned notes first, then each section together (notes without one last), then
        // oldest first. Archived notes aren't on the wall.
        let mut order: Vec<usize> = (0..self.notes.len()).filter(|&i| !self.notes[i].archived).collect();
        order.sort_by_key(|&i| {
            let n = &self.notes[i];
            (!n.pinned, n.section.is_none(), n.section.as_ref().map(|s| s.to_lowercase()), n.created)
        });
        let (mut x, mut y, mut row_h) = (WALL_GAP, WALL_GAP, 0.0_f32);
        for i in order {
            let [w, h] = self.notes[i].size;
            if x > WALL_GAP && x + w > wall_width - WALL_GAP {
                x = WALL_GAP;
                y += row_h + WALL_GAP;
                row_h = 0.0;
            }
            self.notes[i].pos = Some([x, y]);
            x += w + WALL_GAP;
            row_h = row_h.max(h);
        }
    }

    /// Puts a note on top of the others (the last note is drawn last).
    pub fn bring_to_front(&mut self, id: Uuid) {
        if let Some(i) = self.notes.iter().position(|n| n.id == id) {
            if i + 1 != self.notes.len() {
                let n = self.notes.remove(i);
                self.notes.push(n);
            }
        }
    }

    /// Clamps values that a hand-edited or damaged file could get wrong.
    pub fn repair(&mut self) {
        for n in &mut self.notes {
            if !n.text_size.is_finite() {
                n.text_size = default_text_size();
            }
            n.text_size = n.text_size.clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE);
            if !(n.size[0].is_finite() && n.size[1].is_finite()) || n.size[0] < 120.0 || n.size[1] < 100.0 {
                n.size = DEFAULT_SIZE;
            }
            if n.pos.is_some_and(|[x, y]| !(x.is_finite() && y.is_finite())) {
                n.pos = None;
            }
            if n.window_pos.is_some_and(|[x, y]| !(x.is_finite() && y.is_finite())) {
                n.window_pos = None;
            }
        }
    }
}

// ---------------------------------------------------------------- two processes

/// The main window and the background companion both keep the notes and save the whole
/// file. Before one saves, it merges in what the other saved: `base` is what this process
/// last read or wrote, `ours` what it has now, `theirs` what's on disk. Field by field,
/// whatever this process didn't change is taken from disk, so closing a note's window in
/// one process isn't undone by the other saving an older copy.
pub fn merge_three(base: &Notes, ours: &Notes, theirs: &Notes) -> Notes {
    use serde_json::Value;
    use std::collections::HashMap;
    let values = |n: &Notes| -> HashMap<Uuid, Value> {
        n.notes.iter().filter_map(|x| Some((x.id, serde_json::to_value(x).ok()?))).collect()
    };
    let (b, t) = (values(base), values(theirs));
    let mut out: Vec<StickyNote> = Vec::with_capacity(ours.notes.len());
    for note in &ours.notes {
        let Ok(o) = serde_json::to_value(note) else {
            out.push(note.clone());
            continue;
        };
        match (b.get(&note.id), t.get(&note.id)) {
            (Some(bv), Some(tv)) => {
                let mut merged = o.clone();
                if let (Some(m), Some(om), Some(bm), Some(tm)) = (merged.as_object_mut(), o.as_object(), bv.as_object(), tv.as_object()) {
                    let keys: std::collections::BTreeSet<&String> = om.keys().chain(bm.keys()).chain(tm.keys()).collect();
                    for k in keys {
                        // Unchanged here: the other process's value (or its removal).
                        if om.get(k) == bm.get(k) {
                            match tm.get(k) {
                                Some(v) => m.insert(k.clone(), v.clone()),
                                None => m.remove(k),
                            };
                        }
                    }
                }
                out.push(serde_json::from_value(merged).unwrap_or_else(|_| note.clone()));
            }
            // Deleted by the other process: gone, unless it was changed here meanwhile.
            (Some(bv), None) => {
                if o != *bv {
                    out.push(note.clone());
                }
            }
            // New here.
            (None, _) => out.push(note.clone()),
        }
    }
    // New in the other process.
    for note in &theirs.notes {
        if !b.contains_key(&note.id) && !out.iter().any(|n| n.id == note.id) {
            out.push(note.clone());
        }
    }
    Notes {
        notes: out,
        collapsed_groups: if ours.collapsed_groups == base.collapsed_groups { theirs.collapsed_groups.clone() } else { ours.collapsed_groups.clone() },
        wall_layout: ours.wall_layout || theirs.wall_layout,
        desktop_opt_in: ours.desktop_opt_in || theirs.desktop_opt_in,
        grouped: if ours.grouped == base.grouped { theirs.grouped } else { ours.grouped },
        // Only the main window shares notes: its copy is the one that's up to date.
        shares: if ours.shares == base.shares { theirs.shares.clone() } else { ours.shares.clone() },
    }
}

// ---------------------------------------------------------------- backups

/// Daily automatic notes backups: `RustDo-notes-<date>.json` (next to the task backups).
pub const BACKUP_PREFIX: &str = "RustDo-notes-";

pub fn backup_file_name(date: chrono::NaiveDate) -> String {
    format!("{BACKUP_PREFIX}{}.json", date.format("%Y-%m-%d"))
}

/// The key under which a full RustDo backup (tasks export) carries the sticky notes.
pub const BACKUP_KEY: &str = "sticky_notes";

/// Reads sticky notes from a notes backup (`{"notes": [...]}`) or from a full RustDo
/// backup that carries them under `sticky_notes`.
pub fn parse_backup(bytes: &[u8]) -> Result<Notes, String> {
    let text = String::from_utf8_lossy(bytes);
    let value: serde_json::Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| tr("This isn't a sticky notes backup.").to_string())?;
    let notes_value = match value.get(BACKUP_KEY) {
        Some(v) => v.clone(),
        None if value.get("notes").is_some_and(|n| n.is_array()) && value.get("default_list").is_none() => value,
        None => return Err(tr("This backup doesn't contain any sticky notes.").into()),
    };
    let mut notes: Notes =
        serde_json::from_value(notes_value).map_err(|e| trf("This sticky notes backup is damaged ({e}).", &[("e", &e)]))?;
    notes.repair();
    Ok(notes)
}

/// Relative luminance (WCAG) of an sRGB colour, 0 (black) to 1 (white).
pub fn luminance([r, g, b]: [u8; 3]) -> f32 {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// WCAG contrast ratio between two colours (1 to 21).
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub const DARK_INK: [u8; 3] = [0x20, 0x20, 0x20];
pub const LIGHT_INK: [u8; 3] = [0xF5, 0xF5, 0xF5];

/// Near-black or near-white, whichever reads better on `background`.
pub fn auto_text_color(background: [u8; 3]) -> [u8; 3] {
    if contrast(DARK_INK, background) >= contrast(LIGHT_INK, background) {
        DARK_INK
    } else {
        LIGHT_INK
    }
}

/// A slightly darker (or, on dark notes, lighter) shade for the note's title bar.
pub fn header_color(background: [u8; 3]) -> [u8; 3] {
    let dark = luminance(background) < 0.2;
    background.map(|c| {
        let c = c as f32;
        (if dark { c + (255.0 - c) * 0.12 } else { c * 0.9 }).round() as u8
    })
}

// ---------------------------------------------------------------- the notes file

#[cfg(not(target_arch = "wasm32"))]
pub mod file {
    use super::Notes;
    use crate::i18n::trf;
    use std::fs;
    use std::io;
    use std::path::Path;

    /// Reads `notes.json`; a missing file is no notes. A damaged file is set aside (never
    /// overwritten) and reported.
    pub fn load(path: &Path) -> (Notes, Option<String>) {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Notes::default(), None),
            Err(e) => return (Notes::default(), Some(trf("Couldn't read your sticky notes: {e}", &[("e", &e)]))),
        };
        match serde_json::from_str::<Notes>(text.trim_start_matches('\u{feff}')) {
            Ok(mut notes) => {
                notes.repair();
                let _ = fs::write(path.with_extension("json.bak"), &text);
                (notes, None)
            }
            Err(e) => {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let aside = path.with_extension(format!("corrupt-{stamp}.json"));
                let _ = fs::rename(path, &aside);
                (Notes::default(), Some(trf("Your sticky notes file was damaged ({e}). It was saved as {path}.", &[("e", &e), ("path", &aside.display())])))
            }
        }
    }

    /// Writes today's `RustDo-notes-<date>.json` into `dir` (replacing today's earlier one)
    /// and deletes all but the newest `keep`. Nothing is written while there are no notes.
    pub fn write_daily_backup(dir: &Path, notes: &Notes, today: chrono::NaiveDate, keep: usize) -> io::Result<()> {
        if notes.notes.is_empty() {
            return Ok(());
        }
        fs::create_dir_all(dir)?;
        save(&dir.join(super::backup_file_name(today)), notes)?;
        let mut backups: Vec<_> = fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with(super::BACKUP_PREFIX)
                        && n.ends_with(".json")
                        && n[super::BACKUP_PREFIX.len()..].starts_with(|c: char| c.is_ascii_digit())
                })
            })
            .collect();
        backups.sort();
        let excess = backups.len().saturating_sub(keep);
        for old in &backups[..excess] {
            let _ = fs::remove_file(old);
        }
        Ok(())
    }

    /// Atomic save: write a temporary file, then rename it over the old one.
    pub fn save(path: &Path, notes: &Notes) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_string_pretty(notes).map_err(io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }
}

// ---------------------------------------------------------------- browser storage (web)

#[cfg(target_arch = "wasm32")]
pub mod browser {
    use super::Notes;
    use crate::i18n::trf;

    const KEY: &str = "rustdo.notes";

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    /// The notes kept in this browser (none if there are none, or storage is blocked).
    pub fn load() -> (Notes, Option<String>) {
        let Some(ls) = local_storage() else { return (Notes::default(), None) };
        let Ok(Some(text)) = ls.get_item(KEY) else { return (Notes::default(), None) };
        match serde_json::from_str::<Notes>(&text) {
            Ok(mut notes) => {
                notes.repair();
                let _ = ls.set_item(&format!("{KEY}.bak"), &text);
                (notes, None)
            }
            Err(e) => {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let _ = ls.set_item(&format!("{KEY}.corrupt-{stamp}"), &text);
                (Notes::default(), Some(trf("Your saved sticky notes were damaged ({e}); a copy was kept in browser storage.", &[("e", &e)])))
            }
        }
    }

    pub fn save(notes: &Notes) -> Result<(), String> {
        let ls = local_storage().ok_or("browser storage is unavailable")?;
        let json = serde_json::to_string(notes).map_err(|e| e.to_string())?;
        ls.set_item(KEY, &json).map_err(|_| "browser storage is full or blocked".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_becomes_a_list() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let mut n = StickyNote::new(now, [255, 240, 120]);
        n.text = "Groceries\n- Oat milk\n\n• Bread\nEggs".into();
        let (name, items) = n.as_list();
        assert_eq!(name, "Groceries");
        assert_eq!(items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["Oat milk", "Bread", "Eggs"]);
        n.text = format!("Trip\n{UNCHECKED}Tickets\n{CHECKED}Passport");
        let (name, items) = n.as_list();
        assert_eq!(name, "Trip");
        assert_eq!(items.len(), 2);
        assert!(items[1].done && !items[0].done);
    }

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 11, 22).unwrap().and_hms_opt(12, 0, 0).unwrap()
    }

    #[test]
    fn automatic_text_colour_is_readable_on_every_preset() {
        for (name, bg) in PRESETS {
            let ink = auto_text_color(bg);
            assert!(contrast(ink, bg) >= 4.5, "{name}: contrast {}", contrast(ink, bg));
        }
        assert_eq!(auto_text_color([0xFF, 0xF1, 0x76]), DARK_INK);
        assert_eq!(auto_text_color([0x3A, 0x3A, 0x3A]), LIGHT_INK);
        assert_eq!(auto_text_color([0, 0, 0x80]), LIGHT_INK);
    }

    #[test]
    fn chosen_text_colour_overrides_automatic() {
        let mut n = StickyNote::new(now(), [0xFF, 0xF1, 0x76]);
        assert_eq!(n.ink(), DARK_INK);
        n.text_color = Some([0xC0, 0, 0]);
        assert_eq!(n.ink(), [0xC0, 0, 0]);
    }

    #[test]
    fn search_finds_text_checklist_items_and_sections() {
        let mut n = StickyNote::new(now(), [0xFF, 0xF1, 0x76]);
        n.text = "Groceries\n☐ Oat milk\n☑ Bread".into();
        assert!(n.matches_query("milk"));
        assert!(n.matches_query("groc"));
        assert!(!n.matches_query("eggs"));
        n.section = Some("Home".into());
        assert!(n.matches_query("home"));
        assert_eq!(n.snippet("milk", 40).as_deref(), Some("Oat milk"));
        // The title is shown anyway, so it isn't repeated as the snippet.
        assert_eq!(n.snippet("groc", 40), None);
        n.text = format!("Notes\n{}needle{}", "a".repeat(100), "b".repeat(100));
        let snip = n.snippet("needle", 30).unwrap();
        assert!(snip.contains("needle") && snip.starts_with('…') && snip.ends_with('…'), "{snip}");
    }

    #[test]
    fn checklists_are_plain_text_lines() {
        let mut n = StickyNote::new(now(), [0xFF, 0xF1, 0x76]);
        n.text = "Milk\nBread\n\nEggs".into();
        assert!(!n.is_checklist());
        n.set_checklist(true);
        assert_eq!(n.text, "☐ Milk\n☐ Bread\n☐ Eggs");
        assert!(n.is_checklist());
        let mut items = n.items();
        items[1].done = true;
        n.set_items(&items);
        assert_eq!(n.text, "☐ Milk\n☑ Bread\n☐ Eggs", "older versions see the same text");
        assert_eq!(n.title(), "Milk");
        n.set_checklist(false);
        assert_eq!(n.text, "Milk\nBread\nEggs");
        // A heading line stays a heading.
        let mut g = StickyNote::new(now(), [0xFF, 0xF1, 0x76]);
        g.text = "Groceries\n☐ Milk\n☑ Bread".into();
        assert!(g.is_checklist());
        assert_eq!(g.heading(), Some("Groceries"));
        assert_eq!(g.items().len(), 2);
        let mut it = g.items();
        it[0].done = true;
        g.set_items(&it);
        assert_eq!(g.text, "Groceries\n☑ Milk\n☑ Bread");
        assert_eq!(g.title(), "Groceries");
        g.set_checklist(false);
        assert_eq!(g.text, "Groceries\nMilk\nBread");
        assert!(!StickyNote { text: "Just a heading".into(), ..g.clone() }.is_checklist());
        // An empty note becomes a checklist with one empty item to type into.
        let mut e = StickyNote::new(now(), [0xFF, 0xF1, 0x76]);
        e.set_checklist(true);
        assert_eq!(e.text, UNCHECKED);
    }

    #[test]
    fn sections_pinning_and_archive_are_optional_fields() {
        let mut n = Notes::default();
        let a = n.add(now(), None);
        let b = n.add(now(), None);
        n.get_mut(a).unwrap().section = Some("Shopping".into());
        n.get_mut(b).unwrap().section = Some("shopping".into());
        let c = n.add(now(), None);
        n.get_mut(c).unwrap().section = Some("Tech".into());
        assert_eq!(n.sections(), ["Shopping", "Tech"], "case doesn't make a second section");
        n.get_mut(c).unwrap().archived = true;
        assert_eq!(n.sections(), ["Shopping"], "archived notes don't count");
        // Not written when unused, so older versions see nothing new.
        let plain = serde_json::to_value(StickyNote::new(now(), [1, 2, 3])).unwrap();
        assert!(plain.get("pinned").is_none() && plain.get("section").is_none() && plain.get("archived").is_none());
    }

    #[test]
    fn column_groups_pinned_then_sections_then_the_rest() {
        let mut n = Notes::default();
        let a = n.add(now(), None);
        let b = n.add(now(), None);
        let c = n.add(now(), None);
        let d = n.add(now(), None);
        n.get_mut(a).unwrap().section = Some("Tech".into());
        n.get_mut(b).unwrap().pinned = true;
        n.get_mut(c).unwrap().section = Some("Shopping".into());
        n.get_mut(d).unwrap().archived = true;
        let groups = n.column_groups();
        assert_eq!(
            groups,
            vec![
                (Group::Pinned, vec![b]),
                (Group::Section("Shopping".into()), vec![c]),
                (Group::Section("Tech".into()), vec![a]),
            ]
        );
        // A shared note gets its own group after the pinned ones, out of its section; a
        // pinned shared note stays pinned.
        let share = |note| crate::sync::NoteShare {
            note,
            share: crate::sync::Share { list_id: uuid::Uuid::new_v4(), hub: String::new(), code: String::new(), rev: 0, known: Default::default(), last_sync: None, list_base: None, list_ready: false, household: false },
        };
        n.shares = vec![share(a), share(b)];
        assert_eq!(
            n.column_groups(),
            vec![(Group::Pinned, vec![b]), (Group::Shared, vec![a]), (Group::Section("Shopping".into()), vec![c])]
        );
        n.shares.clear();
        // Tidy up puts the pinned note first and leaves the archived one off the wall.
        n.get_mut(d).unwrap().pos = None;
        n.tidy(2000.0);
        assert_eq!(n.get(b).unwrap().pos, Some([WALL_GAP, WALL_GAP]));
        assert_eq!(n.get(d).unwrap().pos, None);
    }

    #[test]
    fn phone_column_order() {
        let mut n = Notes::default();
        let a = n.add(now(), None);
        let b = n.add(now(), None);
        let c = n.add(now(), None);
        // Newest first until arranged.
        assert_eq!(n.column_order(), [c, b, a]);
        // Oldest to the top.
        assert!(n.move_in_column(a, 0));
        assert_eq!(n.column_order(), [a, c, b]);
        // c to the bottom.
        assert!(n.move_in_column(c, 2));
        assert_eq!(n.column_order(), [a, b, c]);
        // A new note shows first; the arranged ones keep their order below it.
        let d = n.add(now(), None);
        assert_eq!(n.column_order(), [d, a, b, c]);
        // The order survives saving and loading (it syncs as part of the note).
        let back: Notes = serde_json::from_str(&serde_json::to_string(&n).unwrap()).unwrap();
        assert_eq!(back.column_order(), [d, a, b, c]);
    }

    #[test]
    fn new_notes_follow_the_last_colour_and_cascade() {
        let mut notes = Notes::default();
        let a = notes.add(now(), None);
        notes.get_mut(a).unwrap().color = [1, 2, 3];
        let b = notes.add(now(), Some([100.0, 50.0]));
        let b = notes.notes.iter().find(|n| n.id == b).unwrap();
        assert_eq!(b.color, [1, 2, 3]);
        assert_eq!(b.pos, Some([132.0, 82.0]));
        assert!(!b.open, "new notes go on the wall, not the desktop");
    }

    #[test]
    fn saving_an_older_copy_does_not_undo_the_other_process() {
        // Both processes read the same notes, all on the desktop.
        let mut base = Notes::default();
        let ids: Vec<Uuid> = (0..5).map(|_| base.add(now(), None)).collect();
        for n in &mut base.notes {
            n.open = true;
        }
        // The companion closes every window and saves.
        let mut theirs = base.clone();
        for n in &mut theirs.notes {
            n.open = false;
        }
        // The main window, still holding the old copy, types in one note and adds another.
        let mut ours = base.clone();
        ours.get_mut(ids[0]).unwrap().text = "typed here".into();
        let new_here = ours.add(now(), None);
        // ... while the companion deleted one and made one.
        theirs.remove(ids[4]);
        let new_there = theirs.add(now(), None);

        let m = merge_three(&base, &ours, &theirs);
        assert!(m.notes.iter().all(|n| !n.open), "closed windows stay closed");
        assert_eq!(m.get(ids[0]).unwrap().text, "typed here");
        assert!(m.get(new_here).is_some() && m.get(new_there).is_some());
        assert!(m.get(ids[4]).is_none(), "deleted there stays deleted");

        // Putting one note on the desktop here keeps the others off it.
        let mut ours = theirs.clone();
        ours.get_mut(ids[1]).unwrap().open = true;
        let m = merge_three(&theirs, &ours, &theirs);
        assert_eq!(m.notes.iter().filter(|n| n.open).map(|n| n.id).collect::<Vec<_>>(), vec![ids[1]]);
    }

    #[test]
    fn desktop_windows_keep_their_place_when_notes_move_to_the_wall() {
        let mut notes = Notes::default();
        let a = notes.add(now(), None);
        notes.get_mut(a).unwrap().pos = Some([1500.0, 300.0]);
        notes.get_mut(a).unwrap().open = true;
        assert!(notes.move_to_wall(false));
        let n = notes.get(a).unwrap();
        assert_eq!((n.pos, n.window_pos, n.open), (None, Some([1500.0, 300.0]), false), "off the desktop, place kept");
        notes.get_mut(a).unwrap().open = true;
        assert!(!notes.move_to_wall(false), "only once");
        assert!(notes.get(a).unwrap().open, "a note put back on the desktop stays there");

        // 0.5.6 already moved them to the wall, but left old notes on the desktop.
        let mut v056 = Notes { wall_layout: true, ..Default::default() };
        let c = v056.add(now(), None);
        v056.get_mut(c).unwrap().open = true;
        v056.get_mut(c).unwrap().pos = Some([16.0, 16.0]);
        assert!(v056.move_to_wall(false));
        assert_eq!((v056.get(c).unwrap().open, v056.get(c).unwrap().pos), (false, Some([16.0, 16.0])));

        // Notes already on the 0.5.4 wall keep their wall places.
        let mut wall = Notes::default();
        let b = wall.add(now(), None);
        wall.get_mut(b).unwrap().pos = Some([16.0, 16.0]);
        assert!(wall.move_to_wall(true));
        assert_eq!((wall.get(b).unwrap().pos, wall.get(b).unwrap().window_pos), (Some([16.0, 16.0]), None));
    }

    #[test]
    fn old_or_damaged_values_are_repaired() {
        let json = r#"{"notes":[{"id":"6f1f2b7e-0d7a-4a43-9d8e-1a2b3c4d5e6f","color":[255,241,118],
            "text_size":500.0,"size":[5.0,5.0],"created":"2026-11-22T12:00:00","updated":"2026-11-22T12:00:00"}]}"#;
        let mut notes: Notes = serde_json::from_str(json).unwrap();
        notes.repair();
        let n = &notes.notes[0];
        assert_eq!(n.text_size, MAX_TEXT_SIZE);
        assert_eq!(n.size, DEFAULT_SIZE);
        assert_eq!(n.text_color, None);
        assert!(!n.open);
        assert_eq!(n.title(), "Empty note");
    }

    #[test]
    fn wall_places_new_notes_in_free_spots_and_tidies_into_rows() {
        let mut notes = Notes::default();
        for _ in 0..3 {
            notes.add(now(), None);
        }
        // A note from a desktop backup sits far off at screen coordinates.
        notes.notes[2].pos = Some([90_000.0, 60.0]);
        assert!(notes.place_unplaced(1000.0));
        let pos: Vec<_> = notes.notes.iter().map(|n| n.pos.unwrap()).collect();
        // 280 px notes, 16 px gaps: three fit side by side in 1000 px.
        assert_eq!(pos, vec![[16.0, 16.0], [312.0, 16.0], [608.0, 16.0]]);
        assert!(!notes.place_unplaced(1000.0), "already placed");

        // Tidy into a narrower wall: two per row.
        notes.tidy(700.0);
        let pos: Vec<_> = notes.notes.iter().map(|n| n.pos.unwrap()).collect();
        assert_eq!(pos, vec![[16.0, 16.0], [312.0, 16.0], [16.0, 312.0]]);
    }

    #[test]
    fn bring_to_front_moves_a_note_last() {
        let mut notes = Notes::default();
        let a = notes.add(now(), None);
        let b = notes.add(now(), None);
        notes.bring_to_front(a);
        assert_eq!(notes.notes.iter().map(|n| n.id).collect::<Vec<_>>(), vec![b, a]);
    }

    #[test]
    fn title_is_the_first_non_empty_line() {
        let mut n = StickyNote::new(now(), PRESETS[0].1);
        n.text = "\n  Groceries  \nmilk".into();
        assert_eq!(n.title(), "Groceries");
    }

    #[test]
    fn merge_adds_new_notes_hidden_and_keeps_the_newest_edit() {
        let t = |m| now() + chrono::Duration::minutes(m);
        let mut mine = Notes::default();
        let shared = mine.add(t(0), None);
        mine.get_mut(shared).unwrap().text = "mine, newer".into();
        mine.get_mut(shared).unwrap().updated = t(10);
        let old_here = mine.add(t(0), None);
        mine.get_mut(old_here).unwrap().text = "old".into();

        let mut backup = mine.clone();
        backup.get_mut(shared).unwrap().text = "backup, older".into();
        backup.get_mut(shared).unwrap().updated = t(5);
        backup.get_mut(old_here).unwrap().text = "backup, newer".into();
        backup.get_mut(old_here).unwrap().updated = t(20);
        let only_in_backup = backup.add(t(0), None);
        backup.get_mut(only_in_backup).unwrap().text = "from backup".into();

        assert_eq!(mine.merge(&backup), (1, 1));
        let text = |n: &Notes, id| n.notes.iter().find(|x| x.id == id).unwrap().text.clone();
        assert_eq!(text(&mine, shared), "mine, newer");
        assert_eq!(text(&mine, old_here), "backup, newer");
        assert_eq!(text(&mine, only_in_backup), "from backup");
        assert!(!mine.notes.iter().find(|x| x.id == only_in_backup).unwrap().open);
        // Merging the same backup again changes nothing.
        assert_eq!(mine.merge(&backup), (0, 0));
    }

    #[test]
    fn reads_notes_backups_and_full_backups() {
        let mut notes = Notes::default();
        let id = notes.add(now(), None);
        notes.get_mut(id).unwrap().text = "Call mum".into();
        let notes_file = serde_json::to_string(&notes).unwrap();
        assert_eq!(parse_backup(notes_file.as_bytes()).unwrap(), notes);

        let full = format!(r#"{{"lists":[],"tasks":[],"default_list":"x","{BACKUP_KEY}":{notes_file}}}"#);
        assert_eq!(parse_backup(full.as_bytes()).unwrap(), notes);

        let tasks_only = r#"{"lists":[],"tasks":[],"default_list":"x"}"#;
        assert!(parse_backup(tasks_only.as_bytes()).unwrap_err().contains("doesn't contain"));
        assert!(parse_backup(b"not json").is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn daily_notes_backups_keep_the_newest() {
        let dir = std::env::temp_dir().join(format!("rustdo-notes-bk-{}", Uuid::new_v4()));
        let mut notes = Notes::default();
        file::write_daily_backup(&dir, &notes, now().date(), 3).unwrap();
        assert!(!dir.exists(), "no notes, no backup");
        notes.add(now(), None);
        for d in 1..=5 {
            let day = chrono::NaiveDate::from_ymd_opt(2026, 11, d).unwrap();
            file::write_daily_backup(&dir, &notes, day, 3).unwrap();
        }
        // A manual "before restore" copy shares the prefix but isn't a daily backup.
        std::fs::write(dir.join("RustDo-notes-before-restore-1.json"), "{}").unwrap();
        file::write_daily_backup(&dir, &notes, chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap(), 3).unwrap();
        let mut names: Vec<String> =
            std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(
            names,
            ["RustDo-notes-2026-11-04.json", "RustDo-notes-2026-11-05.json", "RustDo-notes-2026-11-06.json", "RustDo-notes-before-restore-1.json"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn notes_file_round_trips() {
        let dir = std::env::temp_dir().join(format!("rustdo-notes-{}", Uuid::new_v4()));
        let path = dir.join("notes.json");
        let mut notes = Notes::default();
        let id = notes.add(now(), Some([10.0, 20.0]));
        notes.get_mut(id).unwrap().text = "Call mum".into();
        file::save(&path, &notes).unwrap();
        let (back, warning) = file::load(&path);
        assert_eq!(warning, None);
        assert_eq!(back, notes);
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

impl Notes {
    /// True if the note is shared with others (it has a share on this device).
    pub fn is_shared(&self, id: uuid::Uuid) -> bool {
        self.shares.iter().any(|s| s.note == id)
    }

    /// The phone column as groups: pinned notes, then shared ones, then each section, then the rest (each
    /// in the column's order). The heading is None for the pinned group's and the rest's
    /// own label; archived notes aren't included.
    pub fn column_groups(&self) -> Vec<(Group, Vec<uuid::Uuid>)> {
        let order = self.column_order();
        let get = |id: &uuid::Uuid| self.notes.iter().find(|n| n.id == *id);
        let mut groups = Vec::new();
        let pinned: Vec<_> = order.iter().copied().filter(|id| get(id).is_some_and(|n| !n.archived && n.pinned)).collect();
        if !pinned.is_empty() {
            groups.push((Group::Pinned, pinned));
        }
        // A shared note sits under Shared rather than its section (each note shows once).
        let free = |n: &StickyNote| !n.archived && !n.pinned && !self.is_shared(n.id);
        let shared: Vec<_> = order.iter().copied().filter(|id| get(id).is_some_and(|n| !n.archived && !n.pinned && self.is_shared(n.id))).collect();
        if !shared.is_empty() {
            groups.push((Group::Shared, shared));
        }
        for sec in self.sections() {
            let ids: Vec<_> = order
                .iter()
                .copied()
                .filter(|id| get(id).is_some_and(|n| free(n) && n.section.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(&sec))))
                .collect();
            if !ids.is_empty() {
                groups.push((Group::Section(sec), ids));
            }
        }
        let rest: Vec<_> = order.iter().copied().filter(|id| get(id).is_some_and(|n| free(n) && n.section.is_none())).collect();
        if !rest.is_empty() {
            groups.push((Group::Other, rest));
        }
        groups
    }

    /// Sets the phone column's order to `ids` (the others keep theirs after them).
    pub fn arrange(&mut self, ids: &[uuid::Uuid]) {
        for (i, id) in ids.iter().enumerate() {
            if let Some(n) = self.get_mut(*id) {
                n.order = (i as i64 + 1) * 1024;
            }
        }
    }

    /// The notes as the phone column shows them: newest first, except those you arranged.
    pub fn column_order(&self) -> Vec<uuid::Uuid> {
        let mut v: Vec<&StickyNote> = self.notes.iter().rev().collect();
        v.sort_by_key(|n| n.order); // stable: notes not arranged yet keep newest first
        v.into_iter().map(|n| n.id).collect()
    }

    /// Moves a note to place `to` in the phone column (numbering the column afresh).
    pub fn move_in_column(&mut self, id: uuid::Uuid, to: usize) -> bool {
        let mut order = self.column_order();
        let Some(from) = order.iter().position(|x| *x == id) else { return false };
        order.remove(from);
        let to = to.min(order.len());
        let unchanged = from == to && self.notes.iter().all(|n| n.order != 0);
        order.insert(to, id);
        if unchanged {
            return false;
        }
        for (i, nid) in order.iter().enumerate() {
            if let Some(n) = self.get_mut(*nid) {
                n.order = (i as i64 + 1) * 1024;
            }
        }
        true
    }
}
