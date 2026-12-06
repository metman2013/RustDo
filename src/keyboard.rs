//! Android's on-screen keyboard with suggestions, autocorrect and swipe typing.
//!
//! The keyboard edits a copy of the selected text box in Java (Ime.java), because egui's
//! text boxes aren't Android text fields. Each frame, before egui runs, the keyboard's
//! latest text is compared with the copy it started from, and the difference is applied
//! to the egui text box as ordinary edits (select the changed part, type the new part).
//! After the frame, when RustDo itself changed the text or the cursor (a tap, a paste,
//! clearing a field after Enter), the copy is updated to match.
//!
//! egui doesn't hand out a text box's text, so it's read from the accessibility events a
//! text box sends when it's clicked, gains focus, changes or moves its cursor.

use eframe::egui;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Id, WidgetType};

use crate::platform::ime;

#[derive(Default)]
pub struct ImeSync {
    started: bool,
    /// The text box the keyboard is editing.
    field: Option<Id>,
    /// The text and selection (in chars) both sides agree on.
    text: String,
    sel: (usize, usize),
    /// The keyboard's last edit taken.
    version: i32,
    /// Where the keyboard put the cursor, for the next frame (after egui applied the edit).
    pending: Option<(usize, usize)>,
}

impl ImeSync {
    /// Before the frame: turns the keyboard's latest edit into egui input.
    pub fn before_frame(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if self.field.is_none() {
            return;
        }
        let edit = ime::take(self.version);
        self.apply(ctx, raw, edit);
    }

    /// Applies the keyboard's edit (or the cursor it left for this frame).
    fn apply(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput, edit: Option<(i32, usize, usize, String)>) {
        let Some(id) = self.field else { return };
        if let Some((version, a16, b16, text)) = edit {
            self.version = version;
            let (a, b) = (char_index(&text, a16), char_index(&text, b16));
            let old: Vec<char> = self.text.chars().collect();
            let new: Vec<char> = text.chars().collect();
            let mut state = TextEditState::load(ctx, id).unwrap_or_default();
            if old == new {
                // Only the cursor moved.
                state.cursor.set_char_range(Some(range(a, b)));
                state.store(ctx, id);
            } else {
                let prefix = old.iter().zip(&new).take_while(|(x, y)| x == y).count();
                let max_suffix = old.len().min(new.len()) - prefix;
                let suffix = old.iter().rev().zip(new.iter().rev()).take(max_suffix).take_while(|(x, y)| x == y).count();
                let inserted: String = new[prefix..new.len() - suffix].iter().collect();
                // Select what the keyboard replaced, then type what it put there.
                state.cursor.set_char_range(Some(range(prefix, old.len() - suffix)));
                state.store(ctx, id);
                raw.events.push(match inserted.as_str() {
                    "" => key(egui::Key::Backspace),
                    "\n" => key(egui::Key::Enter),
                    _ => egui::Event::Text(inserted),
                });
                self.pending = Some((a, b));
                ctx.request_repaint();
            }
            self.text = text;
            self.sel = (a, b);
        } else if let Some((a, b)) = self.pending.take() {
            if let Some(mut state) = TextEditState::load(ctx, id) {
                state.cursor.set_char_range(Some(range(a, b)));
                state.store(ctx, id);
            }
        }
    }

    /// After the frame: starts, updates or stops the keyboard's copy. `again`: show the
    /// keyboard again (a tap on the text box, or RustDo came back to the front).
    pub fn after_frame(&mut self, ctx: &egui::Context, again: bool) {
        if !self.started {
            self.started = true;
            ime::init(ctx);
        }
        let focused = ctx.memory(|m| m.focused()).filter(|id| TextEditState::load(ctx, *id).is_some());
        let Some(id) = focused else {
            if self.field.take().is_some() {
                ime::stop();
            }
            self.pending = None;
            return;
        };
        let text_now = ctx.output(|o| {
            o.events.iter().rev().find_map(|e| {
                let info = e.widget_info();
                if info.typ == WidgetType::TextEdit {
                    info.current_text_value.clone()
                } else {
                    None
                }
            })
        });
        let sel_now = TextEditState::load(ctx, id).and_then(|s| s.cursor.char_range()).map(|r| {
            let (a, b) = (r.primary.index, r.secondary.index);
            (a.min(b), a.max(b))
        });
        // While the keyboard is open, look for its edits now and then too, in case it
        // can't wake RustDo up by itself.
        ctx.request_repaint_after(std::time::Duration::from_millis(250));

        if self.field != Some(id) {
            let text = text_now.unwrap_or_default();
            let n = text.chars().count();
            let (a, b) = sel_now.unwrap_or((n, n));
            let (a, b) = (a.min(n), b.min(n));
            let multiline = ctx.read_response(id).is_some_and(|r| r.rect.height() > 60.0);
            ime::start(&text, utf16_index(&text, a), utf16_index(&text, b), multiline);
            self.field = Some(id);
            self.text = text;
            self.sel = (a, b);
            self.pending = None;
            return;
        }
        let mut changed = false;
        if let Some(t) = text_now {
            if t != self.text {
                self.text = t;
                changed = true;
            }
        }
        if self.pending.is_none() {
            if let Some(s) = sel_now {
                if s != self.sel {
                    self.sel = s;
                    changed = true;
                }
            }
        }
        if changed {
            let n = self.text.chars().count();
            let (a, b) = (self.sel.0.min(n), self.sel.1.min(n));
            ime::set(&self.text, utf16_index(&self.text, a), utf16_index(&self.text, b), self.version);
        }
        if again {
            ime::show();
        }
    }
}

fn range(a: usize, b: usize) -> CCursorRange {
    CCursorRange::two(CCursor::new(a), CCursor::new(b))
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }
}

/// A position in chars as Android counts it (UTF-16 units).
fn utf16_index(text: &str, chars: usize) -> usize {
    text.chars().take(chars).map(char::len_utf16).sum()
}

/// A position in UTF-16 units (Android's) as chars.
fn char_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (i, c) in text.chars().enumerate() {
        if units >= utf16 {
            return i;
        }
        units += c.len_utf16();
    }
    text.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame with a focused text box holding `text`; the keyboard's edit goes in first.
    fn frame(ctx: &egui::Context, sync: &mut ImeSync, text: &mut String, edit: Option<(i32, usize, usize, String)>) {
        let mut raw = egui::RawInput::default();
        sync.apply(ctx, &mut raw, edit);
        let id = Id::new("field");
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = ui.add(egui::TextEdit::multiline(text).id(id));
                if !r.has_focus() {
                    r.request_focus();
                }
            });
        });
    }

    #[test]
    fn applies_the_keyboards_edits() {
        let ctx = egui::Context::default();
        let mut text = String::from("Buy mlk");
        let mut sync = ImeSync::default();
        frame(&ctx, &mut sync, &mut text, None);
        frame(&ctx, &mut sync, &mut text, None);
        sync.field = Some(Id::new("field"));
        sync.text = text.clone();
        let mut v = 0;
        let mut step = |sync: &mut ImeSync, text: &mut String, new: &str, cursor: usize| {
            v += 1;
            frame(&ctx, sync, text, Some((v, cursor, cursor, new.to_string())));
            frame(&ctx, sync, text, None);
        };
        // Autocorrect replaces a word in the middle.
        step(&mut sync, &mut text, "Buy milk", 8);
        assert_eq!(text, "Buy milk");
        // Typing (composing) a new word at the end, then a suggestion picked for it.
        step(&mut sync, &mut text, "Buy milk an", 11);
        step(&mut sync, &mut text, "Buy milk and ", 13);
        assert_eq!(text, "Buy milk and ");
        // A swipe-typed word, an emoji, and a backspace.
        step(&mut sync, &mut text, "Buy milk and bread😀", 20);
        assert_eq!(text, "Buy milk and bread😀");
        step(&mut sync, &mut text, "Buy milk and bread", 18);
        assert_eq!(text, "Buy milk and bread");
        // A new line in a multi-line box.
        step(&mut sync, &mut text, "Buy milk and bread\n", 19);
        assert_eq!(text, "Buy milk and bread\n");
        // The cursor ends where the keyboard put it.
        step(&mut sync, &mut text, "Buy milk and bread\n", 4);
        let state = TextEditState::load(&ctx, Id::new("field")).unwrap();
        assert_eq!(state.cursor.char_range().unwrap().primary.index, 4);
        step(&mut sync, &mut text, "Buy oat milk and bread\n", 8);
        assert_eq!(text, "Buy oat milk and bread\n");
    }

    #[test]
    fn counts_positions_like_android() {
        let t = "a😀b";
        assert_eq!(utf16_index(t, 2), 3);
        assert_eq!(char_index(t, 3), 2);
        assert_eq!(char_index(t, 99), 3);
        assert_eq!(utf16_index("", 0), 0);
    }
}
