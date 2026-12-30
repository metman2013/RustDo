//! The sticky note windows (Windows and Linux).
//!
//! Every open note is a separate borderless OS window ("deferred viewport" in egui terms):
//! it draws and saves itself, so notes keep working while the main RustDo window is
//! minimized. The notes live in one shared, locked [`Shared`] that the main window's
//! "Sticky notes" page and the note windows all read and write.

use crate::app::Tip;
use crate::backgrounds::{self, Background};
use crate::i18n::{tr, trf};
use crate::notes::{self, Notes, StickyNote, MAX_TEXT_SIZE, MIN_TEXT_SIZE, PRESETS};
use crate::pinned::{CardAction, CardList};
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, FontId, Id, Layout, Pos2, RichText, Sense, Stroke, UiBuilder, Vec2,
    ViewportBuilder, ViewportCommand, ViewportId,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use web_time::Instant;
use uuid::Uuid;

const HEADER_H: f32 = 30.0;
const SAVE_DELAY: Duration = Duration::from_millis(600);

pub struct Shared {
    pub notes: Notes,
    /// `notes.json` next to the tasks (desktop and Android; the web app uses browser storage).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    path: Option<PathBuf>,
    dirty: bool,
    last_change: Instant,
    /// Shown on the Sticky notes page (e.g. the file couldn't be read or saved).
    pub warning: Option<String>,
    /// The note asking "Delete this note?".
    confirm_delete: Option<Uuid>,
    /// Where each note window opened this session. egui only moves a window when the
    /// position it's given changes, so we keep handing it the same one and let the user
    /// drag freely; the live position is saved separately.
    spawn: HashMap<Uuid, (Option<Pos2>, Vec2)>,
    /// A just-created note on the wall whose text box should get the keyboard.
    focus: Option<Uuid>,
    /// A desktop window to bring to the front, with the cursor in it.
    window_focus: Option<Uuid>,
    /// A note just put on the desktop from the wall, for `take_created`.
    created: Option<Uuid>,
    /// Notes changed since the last automatic backup.
    backup_pending: bool,
    /// When `notes.json` was last written or read by this process: another RustDo process
    /// (the main window or the companion) saving it changes the file's time.
    file_stamp: Option<std::time::SystemTime>,
    /// The notes as this process last read or wrote them: what the other process's saves
    /// are merged against (see `notes::merge_three`). Not used on the web (one process).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    base: Notes,
    /// Pinned lists' tasks, filled in by whoever shows the cards (see pinned.rs).
    pub cards: HashMap<Uuid, CardList>,
    /// What was done on the cards, for the owner to carry out.
    pub card_actions: Vec<CardAction>,
}

pub type SharedNotes = Arc<Mutex<Shared>>;

/// Whether a warning is the "couldn't save" one (in whichever language it was made).
fn is_save_warning(w: &str) -> bool {
    let prefix = tr("Couldn't save your sticky notes: {e}").split('{').next().unwrap_or_default();
    w.starts_with(prefix) || w.starts_with("Couldn't save")
}

trait WithStamp {
    fn with_stamp(self) -> Self;
}

impl WithStamp for SharedNotes {
    /// Remembers the file time of what was just loaded.
    fn with_stamp(self) -> Self {
        {
            let mut s = lock(&self);
            s.file_stamp = s.stamp();
        }
        self
    }
}

pub fn lock(shared: &SharedNotes) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    /// Loads `notes.json` from `folder` (desktop), or starts empty in memory.
    pub fn load(folder: Option<PathBuf>) -> SharedNotes {
        *PICTURE_DIR.lock().unwrap_or_else(|e| e.into_inner()) = folder.clone();
        let path = folder.map(|f| f.join("notes.json"));
        #[cfg(not(target_arch = "wasm32"))]
        let (notes, warning) = path.as_deref().map_or((Notes::default(), None), notes::file::load);
        #[cfg(target_arch = "wasm32")]
        let (notes, warning) = notes::browser::load();
        Arc::new(Mutex::new(Shared {
            base: notes.clone(),
            notes,
            path,
            dirty: false,
            last_change: Instant::now(),
            warning,
            confirm_delete: None,
            spawn: HashMap::new(),
            focus: None,
            window_focus: None,
            created: None,
            backup_pending: false,
            file_stamp: None,
            cards: HashMap::new(),
            card_actions: Vec::new(),
        }))
        .with_stamp()
    }

    fn stamp(&self) -> Option<std::time::SystemTime> {
        let path = self.path.as_ref()?;
        std::fs::metadata(path).and_then(|m| m.modified()).ok()
    }

    /// Picks up changes another RustDo process saved (the main window and the background
    /// companion share `notes.json`), merged with ours: what we changed since we last read
    /// or wrote the file stays ours, the rest is theirs. Returns whether anything was read.
    pub fn reload_if_changed(&mut self) -> bool {
        let stamp = self.stamp();
        if stamp.is_none() || stamp == self.file_stamp {
            return false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.path {
            let (fresh, warning) = notes::file::load(path);
            if warning.is_none() {
                let merged = notes::merge_three(&self.base, &self.notes, &fresh);
                // Keep window positions for notes that are still showing.
                self.spawn.retain(|id, _| merged.notes.iter().any(|n| n.id == *id && n.open));
                self.notes = merged;
                self.base = fresh;
            }
        }
        self.file_stamp = stamp;
        true
    }

    /// Desktop, once: the notes move onto the wall in the RustDo window (0.5.6) and come
    /// off the desktop (0.5.7). Called every frame by the main window and the
    /// companion, as either may be the first to see an older notes file.
    pub fn move_to_wall_once(&mut self, was_wall: bool) {
        if notes::SUPPORTED && !(self.notes.wall_layout && self.notes.desktop_opt_in) && self.notes.move_to_wall(was_wall) {
            self.spawn.clear();
            self.changed();
            self.save_if_due(true);
        }
    }

    /// Shows or hides every note (the tray menu).
    pub fn set_all_open(&mut self, open: bool) {
        // Archived notes stay put away.
        let ids: Vec<Uuid> = self.notes.notes.iter().filter(|n| !n.archived).map(|n| n.id).collect();
        for id in ids {
            self.set_open(id, open);
        }
        self.save_if_due(true);
    }

    /// When the notes last changed in this process (for "Sync my devices").
    pub fn last_change(&self) -> Instant {
        self.last_change
    }

    pub fn changed(&mut self) {
        self.dirty = true;
        self.backup_pending = true;
        self.last_change = Instant::now();
    }

    /// Whether notes changed since this was last asked (for the automatic backup).
    pub fn take_backup_pending(&mut self) -> bool {
        std::mem::take(&mut self.backup_pending)
    }

    /// A full restore: the backup's notes replace these. A copy of the current notes is
    /// saved in `safety_dir` first (`RustDo-notes-before-restore-<time>.json`).
    pub fn replace_all(&mut self, notes: Notes, safety_dir: Option<&std::path::Path>) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = safety_dir.filter(|_| !self.notes.notes.is_empty()) {
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let copy = dir.join(format!("{}before-restore-{stamp}.json", notes::BACKUP_PREFIX));
            notes::file::save(&copy, &self.notes).map_err(|e| trf("couldn't save your current sticky notes first ({e})", &[("e", &e)]))?;
        }
        let _ = safety_dir;
        self.notes = notes;
        // A restore replaces everything: nothing on disk is merged back in.
        self.file_stamp = self.stamp();
        self.notes.repair();
        self.spawn.clear();
        self.confirm_delete = None;
        self.changed();
        self.save_if_due(true);
        Ok(())
    }

    /// A notes-only restore: adds the backup's notes without losing any here.
    /// Adds imported notes (skipping ones already here); returns how many were added.
    pub fn import(&mut self, notes: Vec<StickyNote>) -> usize {
        let added = self.notes.import(notes);
        if added > 0 {
            self.changed();
            self.save_if_due(true);
        }
        added
    }

    pub fn merge_in(&mut self, notes: &Notes) -> (usize, usize) {
        let counts = self.notes.merge(notes);
        self.changed();
        self.save_if_due(true);
        counts
    }

    /// Saves if something changed a moment ago (typing doesn't write on every key).
    /// `force` saves right away (e.g. when RustDo closes).
    pub fn save_if_due(&mut self, force: bool) {
        if !self.dirty || (!force && self.last_change.elapsed() < SAVE_DELAY) {
            return;
        }
        self.dirty = false;
        // The other process saved since we last looked: take its changes in first, so
        // writing our copy doesn't undo them.
        #[cfg(not(target_arch = "wasm32"))]
        if self.path.is_some() && self.stamp() != self.file_stamp {
            self.reload_if_changed();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.path {
            match notes::file::save(path, &self.notes) {
                Ok(()) => {
                    self.base = self.notes.clone();
                    self.file_stamp = std::fs::metadata(path).and_then(|m| m.modified()).ok();
                    if self.warning.as_deref().is_some_and(is_save_warning) {
                        self.warning = None;
                    }
                }
                Err(e) => self.warning = Some(trf("Couldn't save your sticky notes: {e}", &[("e", &e)])),
            }
        }
        #[cfg(target_arch = "wasm32")]
        match notes::browser::save(&self.notes) {
            Ok(()) => {
                if self.warning.as_deref().is_some_and(is_save_warning) {
                    self.warning = None;
                }
            }
            Err(e) => self.warning = Some(trf("Couldn't save your sticky notes: {e}", &[("e", &e)])),
        }
    }

    /// A new note on the wall, ready to type in.
    pub fn new_note(&mut self, near: Option<[f32; 2]>) -> Uuid {
        let id = self.notes.add(now(), near);
        self.focus = Some(id);
        self.changed();
        id
    }

    /// A new note on the desktop (its window's "+", or the tray), cascading from `near`
    /// (a window's place on screen). It's on the wall too.
    pub fn new_desktop_note(&mut self, near: Option<[f32; 2]>) -> Uuid {
        let id = self.notes.add(now(), None);
        if let Some(n) = self.notes.get_mut(id) {
            n.open = true;
            n.window_pos = near.map(|[x, y]| [x + 32.0, y + 32.0]);
        }
        self.window_focus = Some(id);
        self.changed();
        id
    }

    /// Puts a note on the desktop as its own window (beside `beside`, the RustDo window,
    /// the first time), or takes it off (it stays on the wall).
    pub fn show_on_desktop(&mut self, id: Uuid, on: bool, beside: Option<egui::Rect>) {
        let cascade = self.notes.notes.iter().filter(|n| n.open && !n.archived).count() as f32 * 32.0;
        if let Some(n) = self.notes.get_mut(id) {
            if on && n.window_pos.is_none() {
                n.window_pos = beside.map(|r| [r.right() - 320.0 + cascade % 160.0, r.top() + 60.0 + cascade % 160.0]);
            }
            if on {
                n.collapsed = false;
            }
        }
        self.set_open(id, on);
        if on {
            self.window_focus = Some(id);
            self.created = Some(id);
        }
        self.save_if_due(true);
    }

    /// A note put on the desktop from the wall since this was last asked (the main window
    /// tells the companion, which shows the note windows, to bring it to the front).
    pub fn take_created(&mut self) -> Option<Uuid> {
        self.created.take()
    }

    /// Brings a note's window to the front, with the cursor in it.
    pub fn focus_note(&mut self, id: Uuid) {
        if self.notes.get(id).is_some() {
            self.window_focus = Some(id);
        }
    }

    pub fn set_open(&mut self, id: Uuid, open: bool) {
        if let Some(n) = self.notes.get_mut(id) {
            if n.open != open {
                n.open = open;
                self.spawn.remove(&id);
                self.changed();
            }
        }
    }

    /// Puts a note away in the Archive (hidden from the desktop and the wall), or back.
    pub fn archive(&mut self, id: Uuid, archived: bool) {
        if let Some(n) = self.notes.get_mut(id) {
            n.archived = archived;
            if archived {
                n.open = false;
                n.pinned = false;
            }
            self.changed();
        }
    }

    pub fn delete(&mut self, id: Uuid) {
        self.notes.remove(id);
        self.spawn.remove(&id);
        self.confirm_delete = None;
        self.changed();
    }
}

/// The owner of the cards (main window or companion) hands over the pinned lists' tasks;
/// card windows that show something new are redrawn.
pub fn set_cards(ctx: &egui::Context, shared: &SharedNotes, cards: HashMap<Uuid, CardList>) {
    let mut s = lock(shared);
    if s.cards == cards {
        return;
    }
    s.cards = cards;
    for n in s.notes.notes.iter().filter(|n| n.list.is_some()) {
        ctx.request_repaint_of(viewport_id(n));
    }
}

/// Pins a list: a new card on the wall (put it on the desktop from there), or brings back
/// the card it already has. Returns whether it was newly pinned.
pub fn pin_list(shared: &SharedNotes, list: Uuid, name: &str) -> bool {
    let mut s = lock(shared);
    let existing = s.notes.card_for(list).map(|n| n.id);
    let added = match existing {
        Some(id) => {
            if let Some(n) = s.notes.get_mut(id) {
                n.archived = false;
            }
            false
        }
        None => {
            let near = s.notes.notes.iter().rev().find(|n| !n.archived).and_then(|n| n.pos);
            let mut card = crate::pinned::new_card(list, name, now());
            card.open = false;
            card.pos = near.map(|[x, y]| [x + 32.0, y + 32.0]);
            s.notes.notes.push(card);
            true
        }
    };
    s.changed();
    s.save_if_due(true);
    added
}

/// Unpins a list (removes its card).
pub fn unpin_list(shared: &SharedNotes, list: Uuid) {
    let mut s = lock(shared);
    if let Some(id) = s.notes.card_for(list).map(|n| n.id) {
        s.delete(id);
        s.save_if_due(true);
    }
}

/// A pinned list's look: the app's own (light or dark) card with an accent bar, so it
/// isn't mistaken for a sticky note. (background, text, bar)
fn card_colours(dark: bool) -> (Color32, Color32, Color32) {
    if dark {
        (Color32::from_rgb(0x26, 0x28, 0x2C), Color32::from_rgb(0xE6, 0xE6, 0xE6), Color32::from_rgb(0x25, 0x63, 0xEB))
    } else {
        (Color32::WHITE, Color32::from_rgb(0x1F, 0x29, 0x37), Color32::from_rgb(0x3B, 0x82, 0xF6))
    }
}

/// A note's colours: (background, text, top bar, top bar's text).
fn colours(ui_dark: bool, note: &StickyNote) -> (Color32, Color32, Color32, Color32) {
    if note.list.is_some() {
        let (bg, ink, bar) = card_colours(ui_dark);
        (bg, ink, bar, Color32::WHITE)
    } else {
        let ink = c32(note.ink());
        (c32(note.color), ink, c32(notes::header_color(note.color)), ink)
    }
}

/// The card's title in its top bar: "📋 Groceries  3".
fn card_title(ui: &mut egui::Ui, card: Option<&CardList>, color: Color32, size: f32) {
    let text = match card {
        Some(c) if c.open > 0 => format!("{} {}  {}", c.icon, c.name, c.open),
        Some(c) => format!("{} {}", c.icon, c.name),
        None => tr("📋 Pinned list").to_string(),
    };
    ui.add(egui::Label::new(RichText::new(text).size(size).strong().color(color)).truncate().selectable(false));
}

/// A pinned list's ⚙ menu.
fn card_menu(ui: &mut egui::Ui, note: &mut StickyNote, action: &mut NoteAction, desktop: bool, sections: &[String]) {
    ui.set_min_width(220.0);
    ui.visuals_mut().override_text_color = None;
    ui.horizontal(|ui| {
        ui.label(tr("Size:"));
        if ui.small_button("A−").tip(tr("Smaller")).clicked() {
            note.text_size = (note.text_size - 2.0).max(MIN_TEXT_SIZE);
        }
        ui.add(egui::Slider::new(&mut note.text_size, MIN_TEXT_SIZE..=MAX_TEXT_SIZE).step_by(1.0).show_value(true));
        if ui.small_button("A+").tip(tr("Bigger")).clicked() {
            note.text_size = (note.text_size + 2.0).min(MAX_TEXT_SIZE);
        }
    });
    ui.checkbox(&mut note.show_done, tr("Show completed tasks"));
    if desktop {
        opacity_slider(ui, note);
    }
    ui.separator();
    if desktop {
        ui.checkbox(&mut note.on_top, tr("📌 Keep on top of other windows"));
    } else {
        ui.checkbox(&mut note.pinned, tr("📍  Pin to the top")).on_hover_text(tr("Keeps the note above the others on the wall"));
        section_picker(ui, note, sections);
    }
    ui.separator();
    if ui.button(tr("Unpin list")).on_hover_text(tr("Removes this card (the list and its tasks stay)")).clicked() {
        *action = NoteAction::Delete;
        ui.close_menu();
    }
}

/// A pinned list's tasks: tick, star, drag a task by its title to reorder, and
/// "+ Add a task".
fn card_body(ui: &mut egui::Ui, note: &StickyNote, card: Option<&CardList>, actions: &mut Vec<CardAction>, ink: Color32) {
    let Some((list, card)) = note.list.zip(card) else {
        ui.label(RichText::new(tr("This list isn't on this device.")).color(ink));
        return;
    };
    let size = note.text_size;
    let add_id = Id::new(("card_add", note.id));
    let mut text: String = ui.ctx().data_mut(|d| d.get_temp(add_id)).unwrap_or_default();
    let r = ui.add(
        egui::TextEdit::singleline(&mut text)
            .id(Id::new(("card_add_edit", note.id)))
            .hint_text(RichText::new(tr("+ Add a task")).color(ink.gamma_multiply(0.55)))
            .font(FontId::proportional(size))
            .text_color(ink)
            .desired_width(f32::INFINITY),
    );
    crate::textmenu::text_menu(&r, &mut text);
    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !text.trim().is_empty() {
        actions.push(CardAction::Add(list, text.trim().to_string()));
        text.clear();
        r.request_focus();
    }
    ui.ctx().data_mut(|d| d.insert_temp(add_id, text));
    ui.add_space(4.0);
    let today = chrono::Local::now().date_naive();
    let star_color = Color32::from_rgb(0xF5, 0x9E, 0x0B);
    let mut shown = 0;
    let drag_id = Id::new(("card_drag", note.id));
    let mut rows: Vec<(Uuid, egui::Rect)> = Vec::new();
    for t in card.tasks.iter().filter(|t| !t.done || note.show_done) {
        shown += 1;
        let row = ui.horizontal(|ui| {
            // A round tick, like the task list's.
            let d = (size + 4.0).max(18.0);
            let (r, tick) = ui.allocate_exact_size(Vec2::splat(d), Sense::click());
            let accent = Color32::from_rgb(0x3B, 0x82, 0xF6);
            let c = r.center();
            if t.done {
                ui.painter().circle_filled(c, d / 2.0 - 1.0, accent);
                ui.painter().text(c, egui::Align2::CENTER_CENTER, "✔", FontId::proportional(d * 0.6), Color32::WHITE);
            } else {
                let ring = if tick.hovered() { accent } else { ink.gamma_multiply(0.55) };
                ui.painter().circle_stroke(c, d / 2.0 - 1.5, Stroke::new(1.5_f32, ring));
            }
            if tick.on_hover_text(if t.done { tr("Mark as not done") } else { tr("Mark as done") }).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                actions.push(CardAction::SetDone(t.id, !t.done));
            }
            let star_w = size + 10.0;
            let width = (ui.available_width() - star_w).max(40.0);
            let mut title = RichText::new(&t.title).size(size).color(if t.done { ink.gamma_multiply(0.5) } else { ink });
            if t.done {
                title = title.strikethrough();
            }
            ui.allocate_ui(Vec2::new(width, 0.0), |ui| {
                ui.set_width(width);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(title).wrap().selectable(false));
                    if let Some(due) = t.due.filter(|_| !t.done) {
                        let color = if t.overdue { Color32::from_rgb(0xDC, 0x26, 0x26) } else { ink.gamma_multiply(0.8) };
                        ui.label(RichText::new(crate::model::relative_date(due, today)).size((size - 3.0).max(10.0)).color(color));
                    }
                });
            });
            let (glyph, color) = if t.important { ("★", star_color) } else { ("☆", ink.gamma_multiply(0.5)) };
            let star = ui.add(egui::Button::new(RichText::new(glyph).size(size + 2.0).color(color)).frame(false));
            if star.on_hover_text(if t.important { tr("Remove importance") } else { tr("Mark as important") }).clicked() {
                actions.push(CardAction::SetImportant(t.id, !t.important));
            }
        });
        // Open tasks can be dragged up or down by their title (not on touch screens,
        // where a drag scrolls).
        if !t.done && !crate::app::is_touch(ui) {
            let grab = ui.interact(row.response.rect, Id::new(("card_row", note.id, t.id)), Sense::drag());
            if grab.drag_started() {
                ui.ctx().data_mut(|d| d.insert_temp(drag_id, t.id));
            }
            if grab.hovered() && !grab.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            rows.push((t.id, row.response.rect));
        }
    }
    if let Some(dragged) = ui.ctx().data(|d| d.get_temp::<Uuid>(drag_id)) {
        let (pointer, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
        let others: Vec<&(Uuid, egui::Rect)> = rows.iter().filter(|(id, _)| *id != dragged).collect();
        match pointer {
            Some(pos) if rows.iter().any(|(id, _)| *id == dragged) => {
                let to = others.iter().filter(|(_, r)| r.center().y < pos.y).count();
                let y = match others.get(to) {
                    Some((_, r)) => r.top() - 1.0,
                    None => others.last().map_or(pos.y, |(_, r)| r.bottom() + 1.0),
                };
                ui.painter().hline(ui.min_rect().x_range(), y, Stroke::new(2.0_f32, Color32::from_rgb(0x3B, 0x82, 0xF6)));
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                if released {
                    let from = rows.iter().position(|(id, _)| *id == dragged);
                    if from != Some(to) {
                        actions.push(CardAction::Move(list, dragged, to));
                    }
                    ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id));
                }
            }
            _ if released => ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id)),
            _ => {}
        }
    }
    if shown == 0 {
        ui.add_space(8.0);
        ui.label(RichText::new(if card.tasks.is_empty() { tr("No tasks yet.") } else { tr("All done!") }).color(ink.gamma_multiply(0.6)));
    }
}

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

fn c32([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// A see-through note gets a window of its own kind (made transparent when it opens), so
/// changing between solid and see-through opens it again as the other kind.
fn viewport_id(n: &StickyNote) -> ViewportId {
    ViewportId::from_hash_of(("sticky_note", n.id, see_through(n)))
}

fn see_through(n: &StickyNote) -> bool {
    n.opacity < 100
}

/// Called every frame by whoever shows the desktop notes (the companion, or the main
/// window): keeps one window per note put on the desktop.
pub fn show_windows(ctx: &egui::Context, shared: &SharedNotes) {
    if !notes::SUPPORTED {
        return;
    }
    // Build the window descriptions under the lock, then release it: the windows' own
    // drawing code takes the lock too.
    let windows: Vec<(Uuid, ViewportId, ViewportBuilder)> = {
        let mut s = lock(shared);
        s.save_if_due(false);
        let Shared { notes, spawn, .. } = &mut *s;
        notes
            .notes
            .iter()
            .filter(|n| n.open)
            .map(|n| {
                let (pos, size) =
                    *spawn.entry(n.id).or_insert_with(|| (n.window_pos.map(Pos2::from), Vec2::from(n.size)));
                // Folded: just the title bar.
                let (size, min_h) = if n.collapsed { (Vec2::new(size.x, HEADER_H), HEADER_H) } else { (size, 120.0) };
                let mut b = ViewportBuilder::default()
                    .with_title(format!("{} - {}", n.title(), tr("Sticky note")))
                    .with_app_id("rustdo")
                    .with_inner_size(size)
                    .with_min_inner_size([160.0, min_h])
                    .with_decorations(false)
                    .with_transparent(see_through(n))
                    .with_taskbar(false)
                    .with_window_level(if n.on_top {
                        egui::WindowLevel::AlwaysOnTop
                    } else {
                        egui::WindowLevel::Normal
                    });
                if let Some(pos) = pos {
                    b = b.with_position(pos);
                }
                (n.id, viewport_id(n), b)
            })
            .collect()
    };
    for (id, viewport, builder) in windows {
        let shared = shared.clone();
        ctx.show_viewport_deferred(viewport, builder, move |ctx, _class| note_window(ctx, &shared, id));
    }
}

/// One note's window.
fn note_window(ctx: &egui::Context, shared: &SharedNotes, id: Uuid) {
    let mut guard = lock(shared);
    let s = &mut *guard;
    let Some(index) = s.notes.notes.iter().position(|n| n.id == id) else {
        ctx.send_viewport_cmd(ViewportCommand::Close);
        return;
    };

    // Alt+F4 or the system's close: hide the note (it stays in the list).
    if ctx.input(|i| i.viewport().close_requested()) {
        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        s.set_open(id, false);
        s.save_if_due(true);
        ctx.request_repaint_of(ViewportId::ROOT);
        return;
    }

    // Remember where the note is and how big, to reopen it there next time.
    let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));

    // A small note grows while its 🎨 menu is open, so the menu and its colour picker fit,
    // and goes back to its own size when the menu closes. That size is what's remembered.
    let restore_id = Id::new(("note_restore_size", id));
    let restore: Option<(Vec2, Option<Pos2>)> = ctx.data(|d| d.get_temp(restore_id));
    let menu_open = ctx
        .data(|d| d.get_temp::<u64>(menu_seen_id(id)))
        .is_some_and(|pass| pass + 1 >= ctx.cumulative_pass_nr());
    match (menu_open, restore) {
        (true, None) => {
            if let Some(r) = inner {
                if r.width() < MENU_ROOM.x || r.height() < MENU_ROOM.y {
                    let grown = r.size().max(MENU_ROOM);
                    // Near the bottom or right of the screen, move up/left so it stays visible.
                    let monitor = ctx.input(|i| i.viewport().monitor_size);
                    let moved = outer.zip(monitor).and_then(|(o, m)| {
                        let extra = o.size() - r.size();
                        let to = Pos2::new(
                            o.min.x.min(m.x - grown.x - extra.x).max(0.0),
                            o.min.y.min(m.y - grown.y - extra.y - 48.0).max(0.0),
                        );
                        (to != o.min).then_some((o.min, to))
                    });
                    ctx.data_mut(|d| d.insert_temp(restore_id, (r.size(), moved.map(|(from, _)| from))));
                    if let Some((_, to)) = moved {
                        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(to));
                    }
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(grown));
                }
            }
        }
        (false, Some((size, pos))) => {
            ctx.data_mut(|d| d.remove::<(Vec2, Option<Pos2>)>(restore_id));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
            if let Some(pos) = pos {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            }
        }
        _ => {}
    }
    // While grown (or moved) for the menu, don't remember that size or place.
    let (outer, inner) = if restore.is_some() { (None, None) } else { (outer, inner) };
    {
        let note = &mut s.notes.notes[index];
        let mut moved = false;
        if let Some(r) = outer {
            let pos = [r.min.x, r.min.y];
            if note.window_pos.is_none_or(|p| (p[0] - pos[0]).abs() > 0.5 || (p[1] - pos[1]).abs() > 0.5) {
                note.window_pos = Some(pos);
                moved = true;
            }
        }
        if let Some(r) = inner.filter(|_| !note.collapsed) {
            let size = [r.width(), r.height()];
            if (note.size[0] - size[0]).abs() > 0.5 || (note.size[1] - size[1]).abs() > 0.5 {
                note.size = size;
                moved = true;
            }
        }
        if moved {
            s.changed();
        }
    }

    let note = s.notes.notes[index].clone();
    let sections = s.notes.sections();
    let (bg, ink, header, bar_ink) = colours(ctx.style().visuals.dark_mode, &note);
    // See-through: the paper and its top bar let the desktop show through; text stays solid.
    let alpha = f32::from(note.opacity.clamp(notes::MIN_OPACITY, 100)) / 100.0;
    let (bg, header) = (bg.gamma_multiply(alpha), header.gamma_multiply(alpha));
    // A pinned list: its tasks, and what's done to them.
    let is_card = note.list.is_some();
    let card = note.list.and_then(|l| s.cards.get(&l).cloned());
    let mut card_actions = Vec::new();
    let mut action = NoteAction::None;
    let mut edited = note.clone();
    let confirming = s.confirm_delete == Some(id);
    let focus_text = s.window_focus == Some(id);
    if focus_text {
        // A new note: its window comes to the front (it may have opened behind RustDo's).
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(bg)).show(ctx, |ui| {
        // Readable widgets on any note colour: cursor, selection and buttons follow the ink.
        let v = ui.visuals_mut();
        v.override_text_color = Some(ink);
        v.text_cursor.stroke = Stroke::new(2.0_f32, ink);
        v.selection.bg_fill = ink.gamma_multiply(0.25);
        v.selection.stroke = Stroke::new(1.0_f32, ink);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.fg_stroke.color = ink;
        }
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.hovered.weak_bg_fill = ink.gamma_multiply(0.12);
        v.widgets.active.weak_bg_fill = ink.gamma_multiply(0.2);

        let full = ui.max_rect();
        let paper = egui::Rect::from_min_max(full.min + Vec2::new(0.0, HEADER_H), full.max);
        paint_picture(ui, &note, paper, CornerRadius::ZERO);

        // Title bar: drag it to move the note.
        let bar = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), HEADER_H));
        let drag = ui.interact(bar, Id::new(("note_bar", id)), Sense::click_and_drag());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, header);
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        // Double-click the title bar to fold the window up to it (or open it again).
        if drag.double_clicked() && !confirming {
            action = NoteAction::Fold;
        }
        let mut bar_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(bar.shrink2(Vec2::new(4.0, 2.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        // ▾ / ▸: fold up to the title bar.
        {
            let (r, fold) = bar_ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
            let fold = fold.on_hover_text(if edited.collapsed { tr("Unfold") } else { tr("Fold up to the title bar") });
            let old = bar_ui.visuals().widgets.inactive.fg_stroke.color;
            bar_ui.visuals_mut().widgets.inactive.fg_stroke.color = bar_ink;
            bar_ui.visuals_mut().widgets.hovered.fg_stroke.color = bar_ink;
            let icon = fold.clone().with_new_rect(r.shrink(3.0));
            egui::collapsing_header::paint_default_icon(&mut bar_ui, if edited.collapsed { 0.0 } else { 1.0 }, &icon);
            bar_ui.visuals_mut().widgets.inactive.fg_stroke.color = old;
            if fold.clicked() {
                action = NoteAction::Fold;
            }
        }
        if !is_card && !edited.collapsed && bar_ui.add(egui::Button::new(RichText::new("+").size(18.0).color(ink)).frame(false)).tip(tr("New note")).clicked() {
            action = NoteAction::New;
        }
        bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if confirming {
                if let Some(delete) = delete_in_bar(ui, id, ink, Vec2::ZERO) {
                    action = if delete { NoteAction::Delete } else { NoteAction::CancelDelete };
                }
                return;
            }
            let hide_tip = tr("Take off the desktop (it stays on RustDo's Sticky notes wall)");
            if ui.add(egui::Button::new(RichText::new("✖").color(bar_ink)).frame(false)).tip(hide_tip).clicked() {
                action = NoteAction::Hide;
            }
            if is_card {
                ui.menu_button(RichText::new("⚙").color(bar_ink), |ui| card_menu(ui, &mut edited, &mut action, true, &sections))
                    .response
                    .tip(tr("Text size, completed tasks and more"));
            } else {
                ui.menu_button(RichText::new("🎨").color(ink), |ui| {
                    note_menu(ui, &mut edited, &mut action, true, &sections, false);
                })
                .response
                .on_hover_text(tr("Colour, text and more"));
            }
            if edited.on_top {
                ui.label(RichText::new("📌").color(bar_ink)).on_hover_text(tr("Kept on top of other windows"));
            }
            if is_card {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| card_title(ui, card.as_ref(), bar_ink, 15.0));
            } else if edited.collapsed {
                // Folded: the note's first line, so you know which it is.
                let title = edited.title().to_string();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(title).color(bar_ink).strong()).truncate().selectable(false));
                });
            }
        });
        if edited.collapsed {
            return;
        }

        // The text.
        let body = egui::Rect::from_min_max(full.min + Vec2::new(0.0, HEADER_H), full.max);
        let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body.shrink(10.0)).layout(Layout::top_down(Align::Min)));
        if confirming {
            // Delete and Cancel are in the top bar, where you clicked.
            body_ui.label(RichText::new(tr("Delete this note?")).strong().size(16.0));
            body_ui.label(RichText::new(tr("This can't be undone.")).small());
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                action = NoteAction::CancelDelete;
            }
        } else if is_card {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(&mut body_ui, |ui| {
                card_body(ui, &edited, card.as_ref(), &mut card_actions, ink);
            });
        } else {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(&mut body_ui, |ui| {
                if edited.is_checklist() {
                    checklist_body(ui, &mut edited, ink);
                    return;
                }
                let r = ui.add(
                    egui::TextEdit::multiline(&mut edited.text)
                        .font(FontId::proportional(edited.text_size))
                        .text_color(ink)
                        .hint_text(RichText::new(tr("Take a note…")).color(ink.gamma_multiply(0.5)))
                        .frame(false)
                        .desired_width(f32::INFINITY)
                        .desired_rows(((body.height() - 20.0) / (edited.text_size * 1.3)).max(1.0) as usize),
                );
                crate::textmenu::text_menu(&r, &mut edited.text);
                if focus_text {
                    r.request_focus();
                }
            });
        }

        // Resize grip in the bottom-right corner.
        let grip = egui::Rect::from_min_max(full.max - Vec2::splat(16.0), full.max);
        let g = ui.interact(grip, Id::new(("note_grip", id)), Sense::drag()).on_hover_cursor(CursorIcon::ResizeNwSe);
        for i in 1..=3 {
            let d = i as f32 * 4.0;
            ui.painter().line_segment(
                [grip.right_bottom() - Vec2::new(d, 2.0), grip.right_bottom() - Vec2::new(2.0, d)],
                Stroke::new(1.0_f32, ink.gamma_multiply(0.5)),
            );
        }
        if g.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast));
        }
    });

    if focus_text {
        s.window_focus = None;
    }
    if !card_actions.is_empty() {
        if let Some(c) = note.list.and_then(|l| s.cards.get_mut(&l)) {
            for a in &card_actions {
                c.preview(a);
            }
        }
        ctx.request_repaint();
        s.card_actions.extend(card_actions);
        // The owner (the main window or the companion) carries them out.
        ctx.request_repaint_of(ViewportId::ROOT);
    }
    if edited != note {
        if edited.text != note.text {
            edited.updated = now();
        }
        edited.text_size = edited.text_size.clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE);
        s.notes.notes[index] = edited;
        s.changed();
        // The main window's Sticky notes page shows titles and colours: keep it current.
        ctx.request_repaint_of(ViewportId::ROOT);
    }
    match action {
        NoteAction::None => {}
        NoteAction::New => {
            let near = s.notes.notes[index].window_pos;
            s.new_desktop_note(near);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        NoteAction::Hide => {
            s.set_open(id, false);
            s.save_if_due(true);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        NoteAction::AskDelete => s.confirm_delete = Some(id),
        NoteAction::CancelDelete => s.confirm_delete = None,
        NoteAction::Delete => {
            s.delete(id);
            s.save_if_due(true);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        NoteAction::Archive => {
            s.archive(id, true);
            s.save_if_due(true);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        // Only offered in the main window (it makes the task); not in a note window.
        NoteAction::Convert(..) | NoteAction::Share => {}
        NoteAction::Fold => {
            let n = &mut s.notes.notes[index];
            n.collapsed = !n.collapsed;
            let size = if n.collapsed { Vec2::new(n.size[0], HEADER_H) } else { Vec2::from(n.size) };
            // The window description picks the new size up (and egui resizes the window).
            if let Some(spawned) = s.spawn.get_mut(&id) {
                spawned.1 = size;
            }
            s.changed();
            s.save_if_due(true);
        }
    }
    s.save_if_due(false);
    if s.dirty {
        // Come back to save once typing pauses, even if nothing else happens.
        ctx.request_repaint_after(SAVE_DELAY);
    }
}

enum NoteAction {
    None,
    New,
    Hide,
    AskDelete,
    CancelDelete,
    Delete,
    /// Put the note away in the Archive.
    Archive,
    /// Make a task or a list from the note, keeping the note (true) or not (the main
    /// window only).
    Convert(Convert, bool),
    /// Share the note with someone (the main window only).
    Share,
    /// Fold the window up to its title bar, or open it again.
    Fold,
}

/// The 🎨 menu: note colour, text colour and size, keep on top, delete.
/// `desktop`: offer "Keep on top" (a desktop window can float above others; a note on the
/// web wall can't).
fn note_menu(ui: &mut egui::Ui, note: &mut StickyNote, action: &mut NoteAction, desktop: bool, sections: &[String], in_app: bool) {
    ui.set_min_width(220.0);
    // The menu has its own (theme) background: use normal text colours inside it.
    ui.visuals_mut().override_text_color = None;

    // Which page of the menu is showing: the options, or a colour picker. A picker takes the
    // whole menu (a note window is too small for egui's picker to pop up beside it), and the
    // menu always opens on the options page.
    let ctx = ui.ctx().clone();
    let page_id = Id::new(("note_menu_page", note.id));
    let seen_id = menu_seen_id(note.id);
    let pass = ctx.cumulative_pass_nr();
    let last_seen: Option<u64> = ctx.data(|d| d.get_temp(seen_id));
    let just_opened = last_seen.is_none_or(|last| last + 1 < pass);
    let mut page: MenuPage = if just_opened { MenuPage::Options } else { ctx.data(|d| d.get_temp(page_id)).unwrap_or_default() };
    ctx.data_mut(|d| d.insert_temp(seen_id, pass));
    // Clicking another window closes the menu (and the note shrinks back), as clicking
    // anywhere else in the note does.
    if desktop && !just_opened && ctx.input(|i| i.viewport().focused == Some(false)) {
        ui.close_menu();
    }

    match page {
        MenuPage::NoteColour | MenuPage::TextColour => {
            let (title, rgb) = if page == MenuPage::NoteColour {
                (tr("Note colour"), note.color)
            } else {
                (tr("Text colour"), note.ink())
            };
            ui.label(RichText::new(title).strong());
            // Fit the picker's square in the window; scroll if it's smaller still.
            let side = (ctx.screen_rect().height() - HEADER_H - 150.0).clamp(90.0, 200.0);
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() - HEADER_H - 60.0).show(ui, |ui| {
                ui.spacing_mut().slider_width = side;
                let mut c = c32(rgb);
                if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::Opaque) {
                    let picked = [c.r(), c.g(), c.b()];
                    if page == MenuPage::NoteColour {
                        note.color = picked;
                    } else {
                        note.text_color = Some(picked);
                    }
                }
            });
            if ui.button(tr("✔  Done")).on_hover_text(tr("Keep this colour and go back")).clicked() {
                page = MenuPage::Options;
            }
        }
        MenuPage::Options => {
            ui.label(RichText::new(tr("Note colour")).strong());
            ui.horizontal_wrapped(|ui| {
                for (name, color) in PRESETS {
                    let (rect, r) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    let selected = note.color == color;
                    ui.painter().rect_filled(rect, CornerRadius::same(4), c32(color));
                    let outline = if selected || r.hovered() { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
                    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(if selected { 2.0_f32 } else { 1.0 }, outline), egui::StrokeKind::Inside);
                    if r.on_hover_text(notes::colour_name(name)).clicked() {
                        note.color = color;
                    }
                }
            });
            if colour_row(ui, tr("Any colour:"), note.color) {
                page = MenuPage::NoteColour;
            }
            ui.separator();
            picture_row(ui, note);
            ui.separator();
            ui.label(RichText::new(tr("Text")).strong());
            let mut auto = note.text_color.is_none();
            if ui.checkbox(&mut auto, tr("Automatic colour (suits the note)")).changed() {
                note.text_color = if auto { None } else { Some(note.ink()) };
            }
            if !auto && colour_row(ui, tr("Text colour:"), note.ink()) {
                page = MenuPage::TextColour;
            }
            note_menu_rest(ui, note, action, desktop, sections, in_app);
        }
    }
    ctx.data_mut(|d| d.insert_temp(page_id, page));
}

/// Where a note's 🎨 menu records the last pass it was shown (so: whether it's open).
fn menu_seen_id(note: Uuid) -> Id {
    Id::new(("note_menu_seen", note))
}

/// The room (in points) a note window needs while its 🎨 menu is open.
const MENU_ROOM: Vec2 = Vec2::new(270.0, 530.0);

/// The pages of a note's 🎨 menu.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum MenuPage {
    #[default]
    Options,
    NoteColour,
    TextColour,
}

/// "Label: [swatch] Change…"; true when the user asks to change the colour.
fn colour_row(ui: &mut egui::Ui, label: &str, rgb: [u8; 3]) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        let (rect, swatch) = ui.allocate_exact_size(Vec2::new(32.0, 20.0), Sense::click());
        ui.painter().rect_filled(rect, CornerRadius::same(3), c32(rgb));
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0_f32, ui.visuals().weak_text_color()), egui::StrokeKind::Inside);
        let button = ui.button(tr("Change…"));
        swatch.on_hover_text(tr("Pick any colour")).clicked() | button.clicked()
    })
    .inner
}

/// Desktop windows: how see-through the paper is.
fn opacity_slider(ui: &mut egui::Ui, note: &mut StickyNote) {
    ui.horizontal(|ui| {
        ui.label(tr("See-through:"));
        let mut clear = 100 - note.opacity.clamp(notes::MIN_OPACITY, 100);
        let r = ui
            .add(egui::Slider::new(&mut clear, 0..=(100 - notes::MIN_OPACITY)).step_by(5.0).suffix(" %"))
            .on_hover_text(tr("Lets your desktop show through the note's window (the text stays solid)"));
        if r.changed() {
            note.opacity = 100 - clear;
        }
    });
}

/// Text size, keep on top and delete (the rest of the options page).
fn note_menu_rest(ui: &mut egui::Ui, note: &mut StickyNote, action: &mut NoteAction, desktop: bool, sections: &[String], in_app: bool) {
    ui.horizontal(|ui| {
        ui.label(tr("Size:"));
        if ui.small_button("A−").tip(tr("Smaller")).clicked() {
            note.text_size = (note.text_size - 2.0).max(MIN_TEXT_SIZE);
        }
        ui.add(egui::Slider::new(&mut note.text_size, MIN_TEXT_SIZE..=MAX_TEXT_SIZE).step_by(1.0).show_value(true));
        if ui.small_button("A+").tip(tr("Bigger")).clicked() {
            note.text_size = (note.text_size + 2.0).min(MAX_TEXT_SIZE);
        }
    });
    ui.separator();
    // Checklist, pinned, section.
    let mut checklist = note.is_checklist();
    if ui.checkbox(&mut checklist, tr("Checklist")).on_hover_text(tr("Each line becomes an item you can tick off")).changed() {
        note.set_checklist(checklist);
    }
    ui.checkbox(&mut note.pinned, tr("📍  Pin to the top")).on_hover_text(tr("Keeps the note above the others on the wall"));
    section_picker(ui, note, sections);
    ui.separator();
    if desktop {
        ui.checkbox(&mut note.on_top, tr("📌 Keep on top of other windows"));
        opacity_slider(ui, note);
    }
    if in_app {
        ui.menu_button(tr("✔  Task or list"), |ui| {
            let items = [
                (Convert::Task, false, tr("Turn into a task"), tr("Makes a task from this note (a checklist becomes its subtasks), and removes the note")),
                (Convert::Task, true, tr("Copy as a task"), tr("Makes a task from this note and keeps the note")),
                (Convert::List, false, tr("Turn into a list"), tr("Makes a list named after the first line, with a task for each other line (or checklist item), and removes the note")),
                (Convert::List, true, tr("Copy as a list"), tr("Makes a list from this note and keeps the note")),
            ];
            for (to, keep, label, tip) in items {
                if ui.button(label).on_hover_text(tip).clicked() {
                    *action = NoteAction::Convert(to, keep);
                    ui.close_menu();
                }
            }
        });
        if ui.button(tr("👥  Share…")).on_hover_text(tr("Share this note with someone: edits show up for both of you")).clicked() {
            *action = NoteAction::Share;
            ui.close_menu();
        }
    }
    if ui.button(tr("🗄  Archive")).on_hover_text(tr("Puts the note away; bring it back from the Archive")).clicked() {
        *action = NoteAction::Archive;
        ui.close_menu();
    }
    if ui.button(tr("🗑  Delete note…")).clicked() {
        *action = NoteAction::AskDelete;
        ui.close_menu();
    }
}

/// A note's top bar while it asks "Delete this note?": a red Delete right where the 🗑
/// (or the menu) was, so the second click is in the same place, and Cancel beside it.
/// Some(true) to delete, Some(false) to cancel. Delete waits a moment before it works, so
/// a double-click on 🗑 doesn't delete straight away.
fn delete_in_bar(ui: &mut egui::Ui, id: Uuid, ink: Color32, tap: Vec2) -> Option<bool> {
    let key = Id::new(("delete_asked", id));
    let (now, pass) = (ui.input(|i| i.time), ui.ctx().cumulative_pass_nr());
    let asked = match ui.ctx().data(|d| d.get_temp::<(f64, u64)>(key)) {
        // Still the same question (shown on the frame before).
        Some((t, p)) if p + 2 >= pass => t,
        _ => now,
    };
    ui.ctx().data_mut(|d| d.insert_temp(key, (asked, pass)));
    let ready = now - asked > 0.4;
    if !ready {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    let red = Color32::from_rgb(0xDC, 0x26, 0x26);
    let delete = ui
        .add_enabled(ready, egui::Button::new(RichText::new(tr("🗑 Delete")).color(Color32::WHITE).strong()).fill(red).min_size(tap))
        .on_hover_text(tr("This can't be undone."))
        .clicked();
    let cancel = ui.add(egui::Button::new(RichText::new(tr("Cancel")).color(ink)).frame(false).min_size(tap)).clicked();
    if delete {
        Some(true)
    } else if cancel {
        Some(false)
    } else {
        None
    }
}

/// "Section: [None ▾]": one of the sections in use, none, or a new one typed in.
fn section_picker(ui: &mut egui::Ui, note: &mut StickyNote, sections: &[String]) {
    ui.horizontal(|ui| {
        ui.label(tr("Section:"));
        let shown = note.section.clone().unwrap_or_else(|| tr("None").to_string());
        egui::ComboBox::from_id_salt(("note_section", note.id)).selected_text(shown).show_ui(ui, |ui| {
            if ui.selectable_label(note.section.is_none(), tr("None")).clicked() {
                note.section = None;
            }
            for sec in sections {
                if ui.selectable_label(note.section.as_deref() == Some(sec.as_str()), sec).clicked() {
                    note.section = Some(sec.clone());
                }
            }
        });
    });
    // A new section: type its name and press Enter.
    let new_id = Id::new(("new_section", note.id));
    let mut name: String = ui.ctx().data_mut(|d| d.get_temp(new_id)).unwrap_or_default();
    let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text(tr("+ New section")).desired_width(180.0));
    crate::textmenu::text_menu(&r, &mut name);
    crate::app::menu_keyboard_room(ui, &r);
    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !name.trim().is_empty() {
        // Same name in another case: the existing section.
        let typed = name.trim().to_string();
        note.section = Some(sections.iter().find(|s| s.eq_ignore_ascii_case(&typed)).cloned().unwrap_or(typed));
        name.clear();
    }
    ui.ctx().data_mut(|d| d.insert_temp(new_id, name));
}

/// What the Sticky notes page asks the main window to do (file dialogs live there).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageAction {
    None,
    Backup,
    Restore,
    /// Phones: the ☰ button (back to the lists).
    ShowLists,
    /// Make a task or a list from this note, and keep the note (true) or remove it.
    NoteConvert(Uuid, Convert, bool),
    /// "Share…": share this note with someone.
    ShareNote(Uuid),
    /// A note was archived (the main window offers Undo).
    Archived(Uuid),
    /// "Import from Google Keep…" (pick a Takeout zip).
    ImportKeep,
    /// "Import from Microsoft Sticky Notes" (a guide first).
    ImportMsNotes,
}

/// What was pressed in the page's top row.
#[derive(Default)]
struct Header {
    new_note: bool,
    tidy: bool,
    off_desktop: bool,
}

/// The top row, laid out like the task pages: (☰ on phones) 📝 Sticky notes, then
/// "+ New note" and a "More" menu (back up, restore, tidy up) on the right.
fn page_header(ui: &mut egui::Ui, phone: bool, can_tidy: bool, on_desktop: usize, page_action: &mut PageAction) -> Header {
    let mut out = Header::default();
    let touch = crate::app::is_touch(ui);
    ui.horizontal(|ui| {
        if phone {
            let menu = egui::Button::new(RichText::new("☰").size(if touch { 26.0 } else { 20.0 })).frame(false);
            let menu = if touch { menu.min_size(Vec2::splat(44.0)) } else { menu };
            if ui.add(menu).tip(tr("Lists")).clicked() {
                *page_action = PageAction::ShowLists;
            }
        }
        ui.label(RichText::new(tr("📝 Sticky notes")).size(if phone { 20.0 } else { 24.0 }).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let min = if touch { Vec2::new(44.0, 44.0) } else { Vec2::ZERO };
            ui.menu_button(tr("More"), |ui| {
                if can_tidy && ui.button(tr("Tidy up")).on_hover_text(tr("Line all notes up neatly")).clicked() {
                    out.tidy = true;
                    ui.close_menu();
                }
                if on_desktop > 0
                    && ui
                        .button(tr("Take all off the desktop"))
                        .on_hover_text(tr("Closes the note windows on your desktop (the notes stay here)"))
                        .clicked()
                {
                    out.off_desktop = true;
                    ui.close_menu();
                }
                if ui.button(tr("Back up notes…")).on_hover_text(tr("Save all sticky notes to a file")).clicked() {
                    *page_action = PageAction::Backup;
                    ui.close_menu();
                }
                if ui.button(tr("Restore notes…")).on_hover_text(tr("Bring notes back from a backup file (your current notes are kept)")).clicked() {
                    *page_action = PageAction::Restore;
                    ui.close_menu();
                }
                if ui
                        .button(tr("Import from Google Keep…"))
                        .on_hover_text(tr("Your Keep notes from a Google Takeout zip (takeout.google.com)"))
                        .clicked()
                {
                    *page_action = PageAction::ImportKeep;
                    ui.close_menu();
                }
                let ms_tip = if cfg!(windows) {
                    tr("Copy the notes from the Sticky Notes app on this PC")
                } else {
                    tr("The notes from the Sticky Notes app on a Windows PC")
                };
                if ui.button(tr("Import from Microsoft Sticky Notes")).on_hover_text(ms_tip).clicked() {
                    *page_action = PageAction::ImportMsNotes;
                    ui.close_menu();
                }
            });
            // Small phones: just "+" (the row is narrow), like the task pages' icon buttons.
            let short = phone && ui.available_width() < 200.0;
            let label = if short { RichText::new("+").size(22.0) } else { RichText::new(tr("+ New note")) };
            let new = egui::Button::new(label.color(Color32::WHITE)).fill(crate::app::ACCENT_FILL).min_size(min);
            if ui.add(new).on_hover_text(tr("New note")).clicked() {
                out.new_note = true;
            }
        });
    });
    out
}

/// The main window's "Sticky notes" page: the notes on a wall (a column on a phone).
pub fn notes_page(ui: &mut egui::Ui, shared: &SharedNotes, phone: bool) -> PageAction {
    wall_page(ui, shared, phone)
}

// ---------------------------------------------------------------- the wall

/// Below this width the wall becomes a column of full-width notes (dragging notes around a
/// phone screen would fight with scrolling).
const WALL_MIN_WIDTH: f32 = 560.0;
const WALL_HEADER_H: f32 = 28.0;
/// The top bar on touch screens: room for finger-sized buttons.
const WALL_HEADER_TOUCH_H: f32 = 44.0;

/// A note's size on the wall: just its top bar when it's folded.
fn wall_size(ui: &egui::Ui, note: &StickyNote) -> Vec2 {
    if note.collapsed {
        let header_h = if crate::app::is_touch(ui) { WALL_HEADER_TOUCH_H } else { WALL_HEADER_H };
        Vec2::new(note.size[0], header_h)
    } else {
        Vec2::from(note.size)
    }
}

/// The Sticky notes page: the notes themselves, on a wall you can arrange.
fn wall_page(ui: &mut egui::Ui, shared: &SharedNotes, phone: bool) -> PageAction {
    let mut page_action = PageAction::None;
    let mut s = lock(shared);
    let narrow = ui.available_width() < WALL_MIN_WIDTH;
    let on_desktop = if notes::SUPPORTED { s.notes.notes.iter().filter(|n| n.open && !n.archived).count() } else { 0 };
    let header = page_header(ui, phone, !narrow && !s.notes.notes.is_empty(), on_desktop, &mut page_action);
    if header.off_desktop {
        s.set_all_open(false);
    }
    let tidy = header.tidy;
    if header.new_note {
        let near = s.notes.notes.last().and_then(|n| n.pos);
        s.new_note(near.or(Some([-16.0, -16.0])));
    }
    let kept = if cfg!(target_os = "android") {
        tr("on this phone")
    } else if notes::SUPPORTED {
        tr("on this computer")
    } else {
        tr("in this browser")
    };
    let hint = if notes::SUPPORTED && !narrow {
        tr("Drag a note by its top bar, resize it from the corner. 🖥 puts a note on your desktop as its own window. Notes are kept on this computer and included in your backups.").to_string()
    } else if narrow {
        trf("Notes are kept {kept} and included in your backups.", &[("kept", &kept)])
    } else {
        trf("Drag a note by its top bar, resize it from the corner. Notes are kept {kept} and included in your backups.", &[("kept", &kept)])
    };
    ui.add(egui::Label::new(RichText::new(hint).weak().small()).wrap());
    if let Some(w) = &s.warning {
        ui.colored_label(crate::app::danger(), w);
    }
    ui.add_space(6.0);

    let sections = s.notes.sections();
    let archived_count = s.notes.notes.iter().filter(|n| n.archived).count();
    // Which notes are shared (their top bar shows 👥).
    let shared: std::collections::HashSet<Uuid> = s.notes.shares.iter().map(|ns| ns.note).collect();
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(SHARED_NOTES_ID), shared.clone()));
    if s.notes.notes.iter().all(|n| n.archived) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("📝").size(40.0));
            let verb = if crate::app::is_touch(ui) { tr("Tap") } else { tr("Click") };
            ui.add(egui::Label::new(RichText::new(trf("No sticky notes yet. {verb} “+ New note” to add one.", &[("verb", &verb)])).weak()).wrap());
        });
        if archived_count > 0 {
            archive_section(ui, &mut s, "");
        }
        return page_action;
    }

    // Search: only the notes holding the words, laid out together (wide walls keep
    // their own arrangement for when the search is cleared).
    let search_id = Id::new(SEARCH_ID);
    let mut search: String = ui.ctx().data(|d| d.get_temp(search_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        let width = if narrow { ui.available_width() - 34.0 } else { 280.0 };
        let r = ui.add(
            egui::TextEdit::singleline(&mut search)
                .hint_text(if crate::app::is_touch(ui) { tr("🔍 Search notes") } else { tr("🔍 Search notes  (Ctrl+F)") })
                .min_size(Vec2::new(0.0, if crate::app::is_touch(ui) { 40.0 } else { 26.0 }))
                .vertical_align(Align::Center)
                .desired_width(width),
        );
        crate::textmenu::text_menu(&r, &mut search);
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new(SEARCH_FOCUS_ID))).unwrap_or(false) {
            r.request_focus();
        }
        if !search.is_empty() && ui.add(egui::Button::new("✖").frame(false)).tip(tr("Clear the search")).clicked() {
            search.clear();
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(search_id, search.clone()));
    let query = search.trim().to_lowercase();
    let searching = !query.is_empty();
    ui.add_space(4.0);

    // Filter chips (once there's a section, a pinned or a shared note): All · Pinned · Shared · each section
    // · the notes in no section.
    let filter_id = Id::new("note_filter");
    let mut filter: NoteFilter = ui.ctx().data(|d| d.get_temp(filter_id)).unwrap_or_default();
    let any_pinned = s.notes.notes.iter().any(|n| n.pinned && !n.archived);
    let any_other = s.notes.notes.iter().any(|n| !n.archived && n.section.is_none());
    let any_shared = s.notes.notes.iter().any(|n| !n.archived && shared.contains(&n.id));
    if !sections.is_empty() || any_pinned || any_shared {
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(filter == NoteFilter::All, tr("All")).clicked() {
                filter = NoteFilter::All;
            }
            if any_pinned && ui.selectable_label(filter == NoteFilter::Pinned, tr("📍 Pinned")).clicked() {
                filter = NoteFilter::Pinned;
            }
            if any_shared && ui.selectable_label(filter == NoteFilter::Shared, tr("👥 Shared")).on_hover_text(tr("The notes you share with others")).clicked() {
                filter = NoteFilter::Shared;
            }
            for sec in &sections {
                let on = matches!(&filter, NoteFilter::Section(f) if f.eq_ignore_ascii_case(sec));
                if ui.selectable_label(on, sec).clicked() {
                    filter = NoteFilter::Section(sec.clone());
                }
            }
            if !sections.is_empty() && any_other && ui.selectable_label(filter == NoteFilter::Other, tr("Other notes")).clicked() {
                filter = NoteFilter::Other;
            }
            // Wide walls: the notes under their sections, like on a phone (or back to
            // where you placed them).
            if !narrow {
                ui.add_space(12.0);
                let tip = tr("Shows the notes under their sections, like on a phone, instead of where you placed them (that's kept for when you switch back)");
                if ui.selectable_label(s.notes.grouped, tr("☰ Group by section")).on_hover_text(tip).clicked() {
                    s.notes.grouped = !s.notes.grouped;
                    s.changed();
                }
            }
        });
        ui.add_space(4.0);
    } else {
        filter = NoteFilter::All;
    }
    // A filter with nothing left to show shows everything again.
    let gone = match &filter {
        NoteFilter::Section(f) => !sections.iter().any(|s| s.eq_ignore_ascii_case(f)),
        NoteFilter::Pinned => !any_pinned,
        NoteFilter::Shared => !any_shared,
        NoteFilter::Other => sections.is_empty() || !any_other,
        NoteFilter::All => false,
    };
    if gone {
        filter = NoteFilter::All;
    }
    ui.ctx().data_mut(|d| d.insert_temp(filter_id, filter.clone()));
    let visible = |n: &StickyNote| !n.archived && filter.matches(n, &shared) && (!searching || n.matches_query(&query));
    if searching && !s.notes.notes.iter().any(visible) {
        let archived_hits = s.notes.notes.iter().filter(|n| n.archived && n.matches_query(&query)).count();
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("🔍").size(36.0).weak());
            ui.add(egui::Label::new(RichText::new(trf("No notes match “{query}”.", &[("query", &search.trim())])).weak()).wrap());
        });
        if archived_hits > 0 {
            ui.add_space(12.0);
            archive_section(ui, &mut s, &query);
        }
        return page_action;
    }

    let wall_width = ui.available_width();
    if tidy {
        s.notes.tidy(wall_width);
        s.changed();
    }
    if !narrow && s.notes.place_unplaced(wall_width) {
        s.changed();
    }

    let mut actions: Vec<(Uuid, WallAction)> = Vec::new();
    if narrow {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let groups = s.notes.column_groups();
            // Headings only when there's something to tell apart.
            let headings = groups.len() > 1 || groups.iter().any(|(g, _)| *g != notes::Group::Other);
            let mut shown: Vec<Uuid> = Vec::new();
            let mut rects: Vec<(Uuid, egui::Rect)> = Vec::new();
            for (group, ids) in groups {
                let ids: Vec<Uuid> = ids.into_iter().filter(|id| s.notes.get(*id).is_some_and(visible)).collect();
                if ids.is_empty() {
                    continue;
                }
                if headings && filter == NoteFilter::All && !searching && group_heading(ui, &mut s, &group, ids.len()) {
                    continue;
                }
                for id in ids {
                    let Shared { notes, confirm_delete, focus, cards, card_actions, .. } = &mut *s;
                    let Some(note) = notes.get_mut(id) else { continue };
                    let height = if note.collapsed { wall_size(ui, note).y } else { note.size[1].clamp(140.0, 420.0) };
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
                    let focus_this = *focus == Some(id);
                    let card = note.list.and_then(|l| cards.get(&l));
                    if let Some(a) = wall_card(ui, note, rect, *confirm_delete == Some(id), focus_this, false, &sections, card, card_actions) {
                        actions.push((id, a));
                    }
                    if focus_this {
                        *focus = None;
                    }
                    rects.push((id, rect));
                    shown.push(id);
                    ui.add_space(10.0);
                }
            }
            // A note being dragged by its handle: show where it will go, move it on release.
            let drag_id = Id::new("note_drag");
            if let Some(dragged) = ui.ctx().data(|d| d.get_temp::<Uuid>(drag_id)) {
                let (pointer, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
                match pointer {
                    Some(pos) if shown.contains(&dragged) => {
                        let others: Vec<&(Uuid, egui::Rect)> = rects.iter().filter(|(id, _)| *id != dragged).collect();
                        let to = others.iter().filter(|(_, r)| r.center().y < pos.y).count();
                        let y = match others.get(to) {
                            Some((_, r)) => r.top() - 5.0,
                            None => others.last().map_or(pos.y, |(_, r)| r.bottom() + 5.0),
                        };
                        ui.painter().hline(ui.min_rect().x_range(), y, Stroke::new(3.0_f32, Color32::from_rgb(0x3B, 0x82, 0xF6)));
                        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                        edge_scroll(ui, pos);
                        if released {
                            // The new order of what's shown (a note stays in its group).
                            let mut seq: Vec<Uuid> = shown.iter().copied().filter(|id| *id != dragged).collect();
                            seq.insert(to.min(seq.len()), dragged);
                            s.notes.arrange(&seq);
                            s.changed();
                            ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id));
                        }
                    }
                    _ if released => ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id)),
                    _ => {}
                }
            }
            if archived_count > 0 {
                ui.add_space(8.0);
                archive_section(ui, &mut s, &query);
            }
        });
    } else if searching || filter != NoteFilter::All || (s.notes.grouped && (!sections.is_empty() || any_pinned || any_shared)) {
        // The matching (or filtered) notes side by side, in reading order of the wall, at
        // their own sizes; or, grouped, under their sections. They can't be moved here (the
        // wall's arrangement is kept for later).
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let by_position = |s: &Shared, ids: Vec<Uuid>| {
                let mut ids: Vec<(Uuid, [f32; 2])> = ids.into_iter().filter_map(|id| s.notes.get(id).map(|n| (id, n.pos.unwrap_or([0.0, 0.0])))).collect();
                ids.sort_by(|a, b| (a.1[1], a.1[0]).partial_cmp(&(b.1[1], b.1[0])).unwrap_or(std::cmp::Ordering::Equal));
                ids.into_iter().map(|(id, _)| id).collect::<Vec<Uuid>>()
            };
            if searching || filter != NoteFilter::All {
                let ids = by_position(&s, s.notes.notes.iter().filter(|n| visible(n)).map(|n| n.id).collect());
                flow_notes(ui, &mut s, ids, &sections, &mut actions);
            } else {
                for (group, ids) in s.notes.column_groups() {
                    let ids: Vec<Uuid> = ids.into_iter().filter(|id| s.notes.get(*id).is_some_and(visible)).collect();
                    if ids.is_empty() || group_heading(ui, &mut s, &group, ids.len()) {
                        continue;
                    }
                    let ids = by_position(&s, ids);
                    flow_notes(ui, &mut s, ids, &sections, &mut actions);
                }
            }
            archive_section(ui, &mut s, &query);
        });
    } else {
        // Dragging is for moving and resizing notes, so the wall scrolls with the wheel and
        // scrollbars only (drag-to-scroll would move the wall under the note being dragged).
        egui::ScrollArea::both().auto_shrink([false; 2]).drag_to_scroll(false).show(ui, |ui| {
            // The wall grows to hold every note, and is at least as big as the page.
            let extent = s.notes.notes.iter().filter(|n| !n.archived).fold(ui.available_size(), |acc, n| {
                let [x, y] = n.pos.unwrap_or([0.0, 0.0]);
                let size = wall_size(ui, n);
                acc.max(Vec2::new(x + size.x + notes::WALL_GAP, y + size.y + notes::WALL_GAP))
            });
            let (wall, _) = ui.allocate_exact_size(extent, Sense::hover());
            // A faint dot grid, like a board.
            let dot = ui.visuals().weak_text_color().gamma_multiply(0.25);
            let mut y = wall.top() + 24.0;
            while y < wall.bottom() {
                let mut x = wall.left() + 24.0;
                while x < wall.right() {
                    ui.painter().circle_filled(Pos2::new(x, y), 1.0, dot);
                    x += 24.0;
                }
                y += 24.0;
            }
            // Bottom note first, so the top note is drawn (and takes clicks) last. Pinned
            // notes stay on top of the others.
            let mut ids: Vec<Uuid> = s.notes.notes.iter().filter(|n| !n.archived && filter.matches(n, &shared)).map(|n| n.id).collect();
            // The note in front (just made or clicked) is on top of them all.
            let front = s.notes.notes.iter().rev().find(|n| !n.archived && filter.matches(n, &shared)).map(|n| n.id);
            ids.sort_by_key(|id| if Some(*id) == front { 2 } else { u8::from(s.notes.get(*id).is_some_and(|n| n.pinned)) });
            for id in ids {
                let Shared { notes, confirm_delete, focus, cards, card_actions, .. } = &mut *s;
                let Some(note) = notes.get_mut(id) else { continue };
                let [x, y] = note.pos.unwrap_or([0.0, 0.0]);
                let rect = egui::Rect::from_min_size(wall.min + Vec2::new(x, y), wall_size(ui, note));
                let focus_this = *focus == Some(id);
                let card = note.list.and_then(|l| cards.get(&l));
                if let Some(a) = wall_card(ui, note, rect, *confirm_delete == Some(id), focus_this, true, &sections, card, card_actions) {
                    actions.push((id, a));
                }
                if focus_this {
                    *focus = None;
                }
            }
            if archived_count > 0 {
                ui.add_space(8.0);
                archive_section(ui, &mut s, &query);
            }
        });
    }

    for (id, action) in actions {
        match action {
            WallAction::Edited => s.changed(),
            WallAction::Moved => {
                s.notes.bring_to_front(id);
                s.changed();
            }
            WallAction::Front => {
                if s.notes.notes.last().map(|n| n.id) != Some(id) {
                    s.notes.bring_to_front(id);
                    s.changed();
                }
            }
            WallAction::New => {
                let near = s.notes.notes.iter().find(|n| n.id == id).and_then(|n| n.pos);
                s.new_note(near);
            }
            WallAction::AskDelete => s.confirm_delete = Some(id),
            WallAction::CancelDelete => s.confirm_delete = None,
            WallAction::Delete => s.delete(id),
            WallAction::Archive => {
                s.archive(id, true);
                page_action = PageAction::Archived(id);
            }
            WallAction::Convert(to, keep) => page_action = PageAction::NoteConvert(id, to, keep),
            WallAction::Share => page_action = PageAction::ShareNote(id),
            WallAction::Desktop(on) => {
                let beside = ui.ctx().input(|i| i.viewport().outer_rect);
                s.show_on_desktop(id, on, beside);
            }
        }
    }
    s.save_if_due(false);
    if s.dirty {
        ui.ctx().request_repaint_after(SAVE_DELAY);
    }
    page_action
}

enum WallAction {
    /// Put on the desktop (true) or take off it.
    Desktop(bool),
    Edited,
    Moved,
    Front,
    New,
    AskDelete,
    CancelDelete,
    Delete,
    Archive,
    Convert(Convert, bool),
    Share,
}

/// What a note can become.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Convert {
    /// One task: the first line its title, the rest its notes (a checklist: its subtasks).
    Task,
    /// A new list: the first line its name, each other line (or checklist item) a task.
    List,
}

/// One note on the wall (or, on a phone, in the column). `movable`: drag the top bar to
/// move it and the corner to resize it.
#[allow(clippy::too_many_arguments)]
fn wall_card(
    ui: &mut egui::Ui,
    note: &mut StickyNote,
    rect: egui::Rect,
    confirming: bool,
    focus_text: bool,
    movable: bool,
    sections: &[String],
    list_card: Option<&CardList>,
    card_actions: &mut Vec<CardAction>,
) -> Option<WallAction> {
    let id = note.id;
    let is_card = note.list.is_some();
    let (bg, ink, header, bar_ink) = colours(ui.visuals().dark_mode, note);
    let mut action = None;
    let before = note.clone();

    // Shadow, paper and top bar.
    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect.translate(Vec2::new(2.0, 3.0)), radius, Color32::from_black_alpha(60));
    ui.painter().rect_filled(rect, radius, bg);
    let touch = crate::app::is_touch(ui);
    let header_h = if touch { WALL_HEADER_TOUCH_H } else { WALL_HEADER_H };
    let folded = note.collapsed;
    let bar = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_h));
    if !folded {
        paint_picture(ui, note, egui::Rect::from_min_max(bar.left_bottom(), rect.max), CornerRadius { nw: 0, ne: 0, sw: 6, se: 6 });
    }
    ui.painter().rect_filled(bar, if folded { radius } else { CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 } }, header);

    // Clicking anywhere on the note brings it to the front (checked before the widgets).
    if movable && ui.input(|i| i.pointer.primary_pressed()) && ui.rect_contains_pointer(rect) {
        action = Some(WallAction::Front);
    }
    // Double-click (or double-tap) the top bar to fold the note up to it, or open it again.
    let bar_sense = if movable { Sense::click_and_drag() } else { Sense::click() };
    let bar_resp = ui.interact(bar, Id::new(("wall_bar", id)), bar_sense);
    if movable {
        let drag = bar_resp.clone().on_hover_cursor(CursorIcon::Grab);
        if drag.dragged() && !drag.drag_started() {
            let d = drag.drag_delta();
            let [x, y] = note.pos.unwrap_or([0.0, 0.0]);
            note.pos = Some([(x + d.x).max(0.0), (y + d.y).max(0.0)]);
        }
    }
    let mut fold = bar_resp.double_clicked() && !confirming;

    // Its own id: automatic ids follow the drawing order, which changes when a note comes to
    // the front, so a click could land on (or be lost to) the note beside it.
    let mut card = ui.new_child(UiBuilder::new().id_salt(("wall_card_ui", id)).max_rect(rect).layout(Layout::top_down(Align::Min)));
    let v = card.visuals_mut();
    v.override_text_color = Some(ink);
    v.text_cursor.stroke = Stroke::new(2.0_f32, ink);
    v.selection.bg_fill = ink.gamma_multiply(0.25);
    v.selection.stroke = Stroke::new(1.0_f32, ink);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = ink;
    }
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = ink.gamma_multiply(0.12);
    v.widgets.active.weak_bg_fill = ink.gamma_multiply(0.2);

    let mut bar_ui = card.new_child(
        UiBuilder::new().id_salt("bar").max_rect(bar.shrink2(Vec2::new(4.0, 1.0))).layout(Layout::left_to_right(Align::Center)),
    );
    // Touch: bigger icons with finger-sized (44 pt) tap areas.
    let (icon_size, plus_size, tap) = if touch { (22.0, 26.0, Vec2::new(44.0, 40.0)) } else { (14.0, 17.0, Vec2::ZERO) };
    // ▾ / ▸: fold up to the top bar.
    {
        let size = if touch { Vec2::new(36.0, 40.0) } else { Vec2::splat(20.0) };
        // Its own id: the cards' bars are built alike, so automatic ids would collide.
        let (r, _) = bar_ui.allocate_exact_size(size, Sense::hover());
        let button = bar_ui.interact(r, Id::new(("wall_fold", id)), Sense::click());
        let button = button.tip(if folded { tr("Unfold") } else { tr("Fold up to the title bar") });
        bar_ui.visuals_mut().widgets.inactive.fg_stroke.color = bar_ink;
        bar_ui.visuals_mut().widgets.hovered.fg_stroke.color = bar_ink;
        let side = if touch { 18.0 } else { 14.0 };
        let icon = button.clone().with_new_rect(egui::Rect::from_center_size(r.center(), Vec2::splat(side)));
        egui::collapsing_header::paint_default_icon(&mut bar_ui, if folded { 0.0 } else { 1.0 }, &icon);
        bar_ui.visuals_mut().widgets.inactive.fg_stroke.color = ink;
        bar_ui.visuals_mut().widgets.hovered.fg_stroke.color = ink;
        if button.clicked() {
            fold = true;
        }
    }
    if !is_card && !folded && bar_ui.add(egui::Button::new(RichText::new("+").size(plus_size).color(ink)).frame(false).min_size(tap)).tip(tr("New note")).clicked() {
        action = Some(WallAction::New);
    }
    bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if confirming && !is_card {
            if let Some(delete) = delete_in_bar(ui, id, ink, tap) {
                action = Some(if delete { WallAction::Delete } else { WallAction::CancelDelete });
            }
            return;
        }
        let mut menu_action = NoteAction::None;
        if touch {
            ui.spacing_mut().button_padding = Vec2::new(10.0, 6.0);
        }
        if is_card {
            ui.menu_button(RichText::new("⚙").size(icon_size).color(bar_ink), |ui| card_menu(ui, note, &mut menu_action, false, sections))
                .response
                .tip(tr("Text size, completed tasks and more"));
        } else {
            if ui.add(egui::Button::new(RichText::new("🗑").size(icon_size).color(ink)).frame(false).min_size(tap)).on_hover_text(tr("Delete note")).clicked() {
                action = Some(WallAction::AskDelete);
            }
            ui.menu_button(RichText::new("🎨").size(icon_size).color(ink), |ui| note_menu(ui, note, &mut menu_action, false, sections, true))
                .response
                .on_hover_text(tr("Colour and text"));
        }
        // Windows and Linux: 🖥 puts the note on the desktop as its own window (lit while
        // it's there), or takes it off.
        if notes::SUPPORTED {
            let on = note.open;
            let color = if on { Color32::from_rgb(0x25, 0x63, 0xEB) } else { bar_ink.gamma_multiply(0.75) };
            let button = egui::Button::new(RichText::new("🖥").size(icon_size).color(color)).frame(on).min_size(tap);
            let tip = if on { tr("On your desktop. Click to take it off (it stays here).") } else { tr("Put on your desktop, as its own window") };
            if ui.add(button).on_hover_text(tip).clicked() {
                action = Some(WallAction::Desktop(!on));
            }
        }
        // The phone column: a ≡ handle drags the note up or down (the rest scrolls). Not
        // in a wide wall's search results, which keep no order of their own.
        if !movable && !ui.ctx().data(|d| d.get_temp::<bool>(Id::new(SEARCH_FLOW_ID))).unwrap_or(false) {
            let size = if touch { tap } else { Vec2::new(24.0, 20.0) };
            let (r, handle) = ui.allocate_exact_size(size, Sense::drag());
            let handle = handle.on_hover_text(tr("Drag to move the note up or down")).on_hover_cursor(CursorIcon::Grab);
            let color = if handle.dragged() { bar_ink } else { bar_ink.gamma_multiply(0.6) };
            for dy in [-5.0, 0.0, 5.0] {
                ui.painter().hline((r.center().x - 8.0)..=(r.center().x + 8.0), r.center().y + dy, Stroke::new(2.0_f32, color));
            }
            if handle.drag_started() {
                ui.ctx().data_mut(|d| d.insert_temp(Id::new("note_drag"), id));
            }
        }
        let shared = ui.ctx().data(|d| d.get_temp::<std::collections::HashSet<Uuid>>(Id::new(SHARED_NOTES_ID))).is_some_and(|s| s.contains(&id));
        if shared && !is_card {
            ui.label(RichText::new("👥").size(icon_size).color(bar_ink)).on_hover_text(tr("Shared: edits show up for everyone it's shared with"));
        }
        if is_card {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| card_title(ui, list_card, bar_ink, if touch { 17.0 } else { 14.0 }));
        } else if folded {
            // Folded: the note's first line, so you know which it is.
            let title = note.title().to_string();
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(title).color(bar_ink).strong()).truncate().selectable(false));
            });
        }
        match menu_action {
            NoteAction::AskDelete => action = Some(WallAction::AskDelete),
            NoteAction::Delete => action = Some(WallAction::Delete),
            NoteAction::Archive => action = Some(WallAction::Archive),
            NoteAction::Convert(to, keep) => action = Some(WallAction::Convert(to, keep)),
            NoteAction::Share => action = Some(WallAction::Share),
            _ => {}
        }
    });

    if fold {
        note.collapsed = !note.collapsed;
        ui.ctx().request_repaint();
    }
    if folded {
        return wall_card_changed(note, &before, action);
    }

    let body = egui::Rect::from_min_max(rect.min + Vec2::new(0.0, header_h), rect.max);
    // The phone column: swipe a note sideways (starting below its top bar) to archive it.
    if !movable && touch {
        let swipe_id = Id::new(("note_swipe", id));
        let (down, origin, pos) = ui.input(|i| (i.pointer.primary_down(), i.pointer.press_origin(), i.pointer.interact_pos()));
        let threshold = (rect.width() * 0.35).max(90.0);
        if down && origin.is_some_and(|o| body.contains(o)) {
            if let (Some(o), Some(p)) = (origin, pos) {
                let d = p - o;
                if d.x.abs() > 24.0 && d.x.abs() > d.y.abs() * 1.5 {
                    ui.ctx().data_mut(|m| m.insert_temp(swipe_id, d.x));
                }
            }
        }
        if let Some(dx) = ui.ctx().data(|m| m.get_temp::<f32>(swipe_id)) {
            if down {
                let w = dx.abs().min(rect.width());
                let strip = if dx > 0.0 {
                    egui::Rect::from_min_size(rect.min, Vec2::new(w, rect.height()))
                } else {
                    egui::Rect::from_min_max(Pos2::new(rect.right() - w, rect.top()), rect.max)
                };
                let gray = if dx.abs() >= threshold { Color32::from_gray(90) } else { Color32::from_gray(140) };
                ui.painter().rect_filled(strip, CornerRadius::same(6), gray);
                if w > 40.0 {
                    ui.painter().text(strip.center(), egui::Align2::CENTER_CENTER, "🗄", FontId::proportional(24.0), Color32::WHITE);
                }
                ui.ctx().request_repaint();
            } else {
                ui.ctx().data_mut(|m| m.remove::<f32>(swipe_id));
                if dx.abs() >= threshold {
                    action = Some(WallAction::Archive);
                }
            }
        }
    }
    let mut body_ui = card.new_child(UiBuilder::new().id_salt("body").max_rect(body.shrink(10.0)).layout(Layout::top_down(Align::Min)));
    if confirming {
        // Delete and Cancel are in the top bar, where the 🗑 was.
        body_ui.label(RichText::new(tr("Delete this note?")).strong().size(16.0));
        body_ui.label(RichText::new(tr("This can't be undone.")).small());
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            action = Some(WallAction::CancelDelete);
        }
    } else if is_card {
        crate::app::page_above_keyboard(&mut body_ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("wall_card", id)).auto_shrink([false; 2]).show(ui, |ui| {
                card_body(ui, note, list_card, card_actions, ink);
            });
        });
    } else {
        // Touch, while you're not typing in it: a drag scrolls the note (a text box would
        // take it to select text, and egui then jumps the note and the page to follow the
        // selection). A tap puts the cursor where you tapped and starts typing.
        let edit_id = Id::new(("wall_edit", id));
        let reading = touch && !focus_text && !ui.memory(|m| m.has_focus(edit_id));
        crate::app::page_above_keyboard(&mut body_ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("wall_text", id))
            .auto_shrink([false; 2])
            .drag_to_scroll(reading)
            .show(ui, |ui| {
            if note.is_checklist() {
                checklist_body(ui, note, ink);
                return;
            }
            let out = egui::TextEdit::multiline(&mut note.text)
                .id(edit_id)
                .interactive(!reading)
                .font(FontId::proportional(note.text_size))
                .text_color(ink)
                .hint_text(RichText::new(tr("Take a note…")).color(ink.gamma_multiply(0.5)))
                .frame(false)
                .desired_width(f32::INFINITY)
                .desired_rows(((body.height() - 20.0) / (note.text_size * 1.3)).max(1.0) as usize)
                .show(ui);
            let r = if reading {
                let tap = ui.interact(out.response.rect, edit_id.with("tap"), Sense::click());
                if tap.clicked() {
                    if let Some(pos) = tap.interact_pointer_pos() {
                        let cursor = out.galley.cursor_from_pos(pos - out.galley_pos);
                        let mut state = out.state.clone();
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cursor.ccursor)));
                        state.store(ui.ctx(), edit_id);
                    }
                    ui.memory_mut(|m| m.request_focus(edit_id));
                }
                // Long-press still offers Cut, Copy, Paste and Select all for this note.
                let mut r = tap;
                r.id = edit_id;
                r
            } else {
                out.response
            };
            crate::textmenu::text_menu(&r, &mut note.text);
            if focus_text {
                r.request_focus();
            }
        });
        });
    }

    // Resize from the bottom-right corner.
    // Touch: a finger-sized corner (the lines are drawn bigger to match).
    let grip_size = if touch { 40.0 } else { 18.0 };
    let grip = egui::Rect::from_min_max(rect.max - Vec2::splat(grip_size), rect.max);
    if movable {
        let step = if touch { 7.0 } else { 4.0 };
        for i in 1..=3 {
            let d = i as f32 * step;
            ui.painter().line_segment(
                [grip.right_bottom() - Vec2::new(d, 3.0), grip.right_bottom() - Vec2::new(3.0, d)],
                Stroke::new(if touch { 1.5_f32 } else { 1.0 }, ink.gamma_multiply(0.5)),
            );
        }
        let g = ui.interact(grip, Id::new(("wall_grip", id)), Sense::drag()).on_hover_cursor(CursorIcon::ResizeNwSe);
        // Not on the frame the drag starts: a finger (or a fast mouse) lands without a hover
        // first, and that frame's "movement" is the jump from wherever the pointer was.
        if g.dragged() && !g.drag_started() {
            let d = g.drag_delta();
            note.size = [(note.size[0] + d.x).max(160.0), (note.size[1] + d.y).max(120.0)];
        }
    }

    wall_card_changed(note, &before, action)
}

/// After a wall card is drawn: what to do if the note changed.
fn wall_card_changed(note: &mut StickyNote, before: &StickyNote, mut action: Option<WallAction>) -> Option<WallAction> {
    if *note != *before {
        if note.text != before.text {
            note.updated = now();
        }
        note.text_size = note.text_size.clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE);
        let moved = note.pos != before.pos || note.size != before.size;
        // A note that was clicked (to the front) and then dragged or typed in: save it,
        // and keep it on top.
        let to_front = matches!(action, Some(WallAction::Front));
        if action.is_none() || to_front {
            action = Some(if moved || to_front { WallAction::Moved } else { WallAction::Edited });
        }
    }
    action
}

// ------------------------------------------------------------------ pictures

/// The data folder (pictures live in its `Backgrounds` folder, shared with the app's
/// backgrounds, so they sync the same way). None on the web: browser storage.
static PICTURE_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

fn picture_dir() -> Option<PathBuf> {
    PICTURE_DIR.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// How strongly the note colour tints its picture (so the text stays readable).
const PICTURE_TINT: f32 = 0.55;

/// Loaded note pictures: key → texture, or when loading last failed (a picture that
/// hasn't arrived from another device yet is tried again now and then).
#[derive(Clone, Default)]
struct PictureCache(HashMap<String, Result<egui::TextureHandle, f64>>);

fn picture_texture(ctx: &egui::Context, picture: &Background) -> Option<egui::TextureHandle> {
    let key = match picture {
        Background::None => return None,
        Background::Builtin(id) => format!("note-builtin:{id}"),
        Background::Custom(id) => format!("note-custom:{id}"),
    };
    let now = ctx.input(|i| i.time);
    let cache_id = Id::new("note_picture_cache");
    let cached = ctx.data_mut(|d| d.get_temp_mut_or_default::<PictureCache>(cache_id).0.get(&key).cloned());
    match cached {
        Some(Ok(t)) => return Some(t),
        Some(Err(at)) if now - at < 5.0 => return None,
        _ => {}
    }
    let image = match picture {
        Background::None => None,
        Background::Builtin(id) => backgrounds::builtin(id).map(|b| {
            let (w, h) = (240, 240);
            egui::ColorImage::from_rgba_unmultiplied([w, h], &backgrounds::render_builtin(b, w, h))
        }),
        Background::Custom(id) => backgrounds::load_one(picture_dir().as_deref(), id)
            .and_then(|jpeg| backgrounds::decode(&jpeg))
            .map(|(w, h, px)| egui::ColorImage::from_rgba_unmultiplied([w, h], &px)),
    };
    let entry = match image {
        Some(image) => Ok(ctx.load_texture(&key, image, egui::TextureOptions::LINEAR)),
        None => Err(now),
    };
    ctx.data_mut(|d| d.get_temp_mut_or_default::<PictureCache>(cache_id).0.insert(key, entry.clone()));
    entry.ok()
}

/// Forgets a loaded picture (it was replaced or removed).
pub fn forget_picture(ctx: &egui::Context, id: &str) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<PictureCache>(Id::new("note_picture_cache")).0.retain(|k, _| !k.ends_with(id)));
}

/// The note's picture (if it has one) over `rect`, tinted with the note colour.
fn paint_picture(ui: &egui::Ui, note: &StickyNote, rect: egui::Rect, corner: CornerRadius) {
    let Some(picture) = &note.picture else { return };
    let Some(texture) = picture_texture(ui.ctx(), picture) else { return };
    let uv = crate::app::cover_uv(texture.size_vec2(), rect.size());
    let p = ui.painter();
    p.add(egui::epaint::RectShape::filled(rect, corner, Color32::WHITE).with_texture(texture.id(), uv));
    let [r, g, b] = note.color;
    p.rect_filled(rect, corner, Color32::from_rgba_unmultiplied(r, g, b, (PICTURE_TINT * 255.0) as u8));
}

/// Asks the app to pick a picture for a note (the web and Android pick it themselves).
#[cfg_attr(not(any(target_arch = "wasm32", target_os = "android")), allow(dead_code))]
fn request_picture(ctx: &egui::Context, note: Uuid) {
    ctx.data_mut(|d| d.insert_temp(Id::new("note_picture_request"), Some(note)));
}

/// The note that wants a picture picked, if one asked since last time.
pub fn take_picture_request(ctx: &egui::Context) -> Option<Uuid> {
    ctx.data_mut(|d| d.remove_temp::<Option<Uuid>>(Id::new("note_picture_request")).flatten())
}

/// Stores a picked picture (shrunk to a JPEG copy) in the pictures folder; its id.
pub fn store_picture(bytes: &[u8]) -> Result<String, String> {
    let jpeg = backgrounds::prepare(bytes)?;
    let id = backgrounds::image_id(&jpeg);
    backgrounds::save(picture_dir().as_deref(), &id, &jpeg)?;
    Ok(id)
}

/// "Picture: none, the built-in ones, your pictures, + Picture…" in a note's 🎨 menu.
fn picture_row(ui: &mut egui::Ui, note: &mut StickyNote) {
    ui.label(RichText::new(tr("Picture")).strong());
    let mut choices: Vec<(Option<Background>, String)> = vec![(None, tr("No picture").to_string())];
    for b in &backgrounds::BUILTINS {
        choices.push((Some(Background::Builtin(b.id.to_string())), backgrounds::builtin_name(b.id).to_string()));
    }
    for id in backgrounds::list_ids(picture_dir().as_deref()) {
        choices.push((Some(Background::Custom(id)), tr("Your picture").to_string()));
    }
    let size = Vec2::new(36.0, 28.0);
    ui.horizontal_wrapped(|ui| {
        for (value, name) in choices {
            let (rect, r) = ui.allocate_exact_size(size, Sense::click());
            let corner = CornerRadius::same(4);
            let texture = value.as_ref().and_then(|v| picture_texture(ui.ctx(), v));
            match &texture {
                Some(t) => {
                    let uv = crate::app::cover_uv(t.size_vec2(), rect.size());
                    ui.painter().add(egui::epaint::RectShape::filled(rect, corner, Color32::WHITE).with_texture(t.id(), uv));
                }
                None => {
                    ui.painter().rect_filled(rect, corner, c32(note.color));
                    if value.is_none() {
                        ui.painter().line_segment([rect.left_bottom() + Vec2::new(5.0, -5.0), rect.right_top() + Vec2::new(-5.0, 5.0)], Stroke::new(1.5_f32, c32(note.ink())));
                    }
                }
            }
            let selected = note.picture == value;
            let outline = if selected || r.hovered() { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
            ui.painter().rect_stroke(rect, corner, Stroke::new(if selected { 2.0_f32 } else { 1.0 }, outline), egui::StrokeKind::Inside);
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, name.as_str()));
            if r.on_hover_text(name).clicked() {
                note.picture = value;
            }
        }
    });
    if ui.button(tr("+ Picture…")).on_hover_text(tr("Use one of your own pictures on this note")).clicked() {
        pick_picture(ui, note);
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn pick_picture(ui: &mut egui::Ui, note: &mut StickyNote) {
    let _ = ui;
    let picked = rfd::FileDialog::new()
        .set_title(tr("Pick a picture"))
        .add_filter(tr("Pictures"), &["jpg", "jpeg", "png"])
        .pick_file();
    let Some(path) = picked else { return };
    match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|bytes| store_picture(&bytes)) {
        Ok(id) => note.picture = Some(Background::Custom(id)),
        Err(e) => {
            let _ = rfd::MessageDialog::new()
                .set_title("RustDo")
                .set_description(trf("Couldn't use that picture: {e}", &[("e", &e)]))
                .show();
        }
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn pick_picture(ui: &mut egui::Ui, note: &mut StickyNote) {
    request_picture(ui.ctx(), note.id);
    ui.close_menu();
}

/// While something is dragged near the top or bottom of a scrolling list, scroll it, so
/// it can be carried further than the screen shows.
pub fn edge_scroll(ui: &mut egui::Ui, pos: Pos2) {
    let clip = ui.clip_rect();
    let zone = 70.0;
    let speed = if pos.y > clip.bottom() - zone {
        -(pos.y - (clip.bottom() - zone)).min(zone) * 0.25
    } else if pos.y < clip.top() + zone {
        (clip.top() + zone - pos.y).min(zone) * 0.25
    } else {
        0.0
    };
    if speed != 0.0 {
        ui.scroll_with_delta(Vec2::new(0.0, speed));
        ui.ctx().request_repaint();
    }
}

/// A checklist note: its heading, then each item with a tick box. Enter adds an item
/// below; an emptied item goes away when you leave it; "+ Add item" at the end.
/// Returns whether anything changed.
fn checklist_body(ui: &mut egui::Ui, note: &mut StickyNote, ink: Color32) -> bool {
    let id = note.id;
    let size = note.text_size;
    let mut items = note.items();
    let mut changed = false;
    let focus_id = Id::new(("check_focus", id));
    let want_focus: Option<usize> = ui.ctx().data_mut(|d| d.remove_temp(focus_id));
    if let Some(h) = note.heading() {
        ui.label(RichText::new(h).size(size).strong().color(ink));
    }
    let mut insert_after: Option<usize> = None;
    let mut remove: Option<usize> = None;
    for (i, item) in items.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if ui.add(egui::Checkbox::without_text(&mut item.done)).changed() {
                changed = true;
            }
            let color = if item.done { ink.gamma_multiply(0.5) } else { ink };
            let r = ui.add(
                egui::TextEdit::singleline(&mut item.text)
                    .id(Id::new(("check_item", id, i)))
                    .font(FontId::proportional(size))
                    .text_color(color)
                    .frame(false)
                    .desired_width(f32::INFINITY),
            );
            let menu_changed = crate::textmenu::text_menu(&r, &mut item.text);
            if want_focus == Some(i) {
                r.request_focus();
            }
            if r.changed() || menu_changed {
                changed = true;
            }
            if r.lost_focus() {
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    insert_after = Some(i);
                } else if item.text.trim().is_empty() {
                    remove = Some(i);
                }
            }
        });
    }
    if let Some(i) = insert_after {
        items.insert(i + 1, notes::CheckItem { text: String::new(), done: false });
        ui.ctx().data_mut(|d| d.insert_temp(focus_id, i + 1));
        changed = true;
    } else if let Some(i) = remove {
        if items.len() > 1 {
            items.remove(i);
            changed = true;
        }
    }
    // "+ Add item": type and press Enter.
    let add_id = Id::new(("check_add", id));
    let mut new_item: String = ui.ctx().data_mut(|d| d.get_temp(add_id)).unwrap_or_default();
    let r = ui.add(
        egui::TextEdit::singleline(&mut new_item)
            .hint_text(RichText::new(tr("+ Add item")).color(ink.gamma_multiply(0.5)))
            .font(FontId::proportional(size))
            .text_color(ink)
            .frame(false)
            .desired_width(f32::INFINITY),
    );
    crate::textmenu::text_menu(&r, &mut new_item);
    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !new_item.trim().is_empty() {
        items.push(notes::CheckItem { text: new_item.trim().to_string(), done: false });
        new_item.clear();
        r.request_focus();
        changed = true;
    }
    ui.ctx().data_mut(|d| d.insert_temp(add_id, new_item));
    if changed {
        note.set_items(&items);
    }
    changed
}

const SEARCH_ID: &str = "note_search";
const SEARCH_FOCUS_ID: &str = "note_search_focus";
/// The shared notes (a set of ids), for the wall cards.
const SHARED_NOTES_ID: &str = "rustdo_shared_notes";
const SEARCH_FLOW_ID: &str = "note_search_flow";

/// Opens the Sticky notes page's search with `query` in it (from the sidebar's search).
pub fn set_search(ctx: &egui::Context, query: &str) {
    ctx.data_mut(|d| d.insert_temp(Id::new(SEARCH_ID), query.to_string()));
}

/// Puts the cursor in the Sticky notes page's search box (Ctrl+F on that page).
pub fn focus_search(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(Id::new(SEARCH_FOCUS_ID), true));
}

/// Clears the Sticky notes page's search; false if there was nothing to clear (Esc, Back).
pub fn clear_search(ctx: &egui::Context) -> bool {
    let id = Id::new(SEARCH_ID);
    let had = ctx.data(|d| d.get_temp::<String>(id)).is_some_and(|q| !q.is_empty());
    if had {
        ctx.data_mut(|d| d.insert_temp(id, String::new()));
    }
    had
}

/// Notes side by side at their own sizes, wrapping onto new rows (search results, a
/// filter, and the grouped wall).
fn flow_notes(ui: &mut egui::Ui, s: &mut Shared, ids: Vec<Uuid>, sections: &[String], actions: &mut Vec<(Uuid, WallAction)>) {
    let gap = notes::WALL_GAP;
    let width = ui.available_width();
    let mut places: Vec<(Uuid, egui::Rect)> = Vec::new();
    let (mut x, mut y, mut row_h) = (0.0_f32, 0.0_f32, 0.0_f32);
    for id in ids {
        let Some(note) = s.notes.get(id) else { continue };
        let size = wall_size(ui, note).min(Vec2::new(width, f32::INFINITY));
        if x > 0.0 && x + size.x > width {
            x = 0.0;
            y += row_h + gap;
            row_h = 0.0;
        }
        places.push((id, egui::Rect::from_min_size(Pos2::new(x, y), size)));
        x += size.x + gap;
        row_h = row_h.max(size.y);
    }
    let (area, _) = ui.allocate_exact_size(Vec2::new(width, y + row_h + gap), Sense::hover());
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(SEARCH_FLOW_ID), true));
    for (id, rect) in places {
        let Shared { notes, confirm_delete, focus, cards, card_actions, .. } = &mut *s;
        let Some(note) = notes.get_mut(id) else { continue };
        let rect = rect.translate(area.min.to_vec2());
        let focus_this = *focus == Some(id);
        let card = note.list.and_then(|l| cards.get(&l));
        if let Some(a) = wall_card(ui, note, rect, *confirm_delete == Some(id), focus_this, false, sections, card, card_actions) {
            actions.push((id, a));
        }
        if focus_this {
            *focus = None;
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(SEARCH_FLOW_ID), false));
}

/// A group's heading (📍 Pinned, a section, Other notes); click it to fold the group away
/// or show it again. True while folded.
fn group_heading(ui: &mut egui::Ui, s: &mut Shared, group: &notes::Group, count: usize) -> bool {
    let title = match group {
        notes::Group::Pinned => tr("📍 Pinned").to_string(),
        notes::Group::Shared => tr("👥 Shared").to_string(),
        notes::Group::Section(name) => name.clone(),
        notes::Group::Other => tr("Other notes").to_string(),
    };
    ui.add_space(4.0);
    let key = group.key();
    let folded = s.notes.collapsed_groups.contains(&key);
    let label = if folded { format!("{title}  ({count})") } else { title };
    let row = ui
        .horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            let icon = ui.interact(r, Id::new(("group_icon", &key)), Sense::hover());
            egui::collapsing_header::paint_default_icon(ui, if folded { 0.0 } else { 1.0 }, &icon);
            ui.add(egui::Label::new(RichText::new(label.as_str()).strong().weak()).selectable(false));
        })
        .response;
    let row = ui.interact(row.rect, Id::new(("group_heading", &key)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    row.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, !folded, &label));
    if row.clicked() {
        if folded {
            s.notes.collapsed_groups.retain(|k| *k != key);
        } else {
            s.notes.collapsed_groups.push(key);
        }
        s.changed();
    }
    folded
}

/// Which notes the wall shows.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum NoteFilter {
    #[default]
    All,
    Pinned,
    /// The notes shared with others.
    Shared,
    Section(String),
    /// The notes in no section.
    Other,
}

impl NoteFilter {
    fn matches(&self, n: &StickyNote, shared: &std::collections::HashSet<Uuid>) -> bool {
        match self {
            Self::All => true,
            Self::Pinned => n.pinned,
            Self::Shared => shared.contains(&n.id),
            Self::Section(s) => n.section.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(s)),
            Self::Other => n.section.is_none(),
        }
    }
}

/// "🗄 Archive (3)": the notes put away, folded up; restore or delete each.
/// While searching (`query` not empty), only the archived notes that match, opened up.
fn archive_section(ui: &mut egui::Ui, s: &mut Shared, query: &str) {
    let archived: Vec<(Uuid, String)> = s
        .notes
        .notes
        .iter()
        .filter(|n| n.archived && (query.is_empty() || n.matches_query(query)))
        .map(|n| (n.id, n.title().to_string()))
        .collect();
    if archived.is_empty() {
        return;
    }
    let mut restore = None;
    let mut delete = None;
    egui::CollapsingHeader::new(RichText::new(trf("🗄 Archive ({n})", &[("n", &archived.len())])).strong())
        .id_salt("note_archive")
        .default_open(false)
        .open((!query.is_empty()).then_some(true))
        .show(ui, |ui| {
            for (id, title) in &archived {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(title.as_str()).truncate());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("🗑").on_hover_text(tr("Delete note")).clicked() {
                            delete = Some(*id);
                        }
                        if ui.button(tr("Restore")).on_hover_text(tr("Put it back on the wall")).clicked() {
                            restore = Some(*id);
                        }
                    });
                });
            }
        });
    if let Some(id) = restore {
        s.archive(id, false);
    }
    if let Some(id) = delete {
        s.delete(id);
    }
}
