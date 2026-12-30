//! Right-click (or long-press) on any text field: Cut, Copy, Paste and Select all, like
//! other apps' text boxes. egui's text fields have no menu of their own (Ctrl+X, C and V
//! work, but not on phones, and not for people who reach for the mouse).

use crate::i18n::tr;
use crate::platform;
use eframe::egui::{self, text::CCursor, text::CCursorRange, text_edit::TextEditState};

/// Adds the menu to the text field `r` showing `text`. Returns true when the menu changed
/// the text (Cut, or a Paste arriving), for fields that save on `changed()`.
pub fn text_menu(r: &egui::Response, text: &mut String) -> bool {
    let ctx = r.ctx.clone();
    let id = r.id;
    let paste_key = id.with("rustdo_menu_paste");
    let mut changed = false;
    crate::app::keep_above_keyboard(r);

    // The clipboard is read a moment after Paste is picked (in the browser it may first
    // ask): put the text in where the cursor was, replacing a selection.
    if let Some(pasted) = platform::take_paste_from(&ctx, paste_key) {
        let multiline = ctx.data(|d| d.get_temp::<bool>(id.with("rustdo_menu_multiline"))).unwrap_or(true);
        let pasted = if multiline { pasted.replace("\r\n", "\n") } else { pasted.replace(['\r', '\n'], " ").trim().to_string() };
        let mut state = TextEditState::load(&ctx, id).unwrap_or_default();
        let (a, b) = selection(&state, text);
        text.replace_range(byte(text, a)..byte(text, b), &pasted);
        state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a + pasted.chars().count()))));
        state.store(&ctx, id);
        ctx.memory_mut(|m| m.request_focus(id));
        changed = true;
    }

    // The emoji picker was asked for: once the field has the keyboard again, open it.
    let emoji_key = id.with("rustdo_emoji_picker");
    if let Some(asked) = ctx.data(|d| d.get_temp::<u64>(emoji_key)) {
        if r.has_focus() {
            ctx.data_mut(|d| d.remove::<u64>(emoji_key));
            platform::open_emoji_picker();
        } else if ctx.cumulative_pass_nr() > asked + 10 {
            ctx.data_mut(|d| d.remove::<u64>(emoji_key));
        } else {
            ctx.memory_mut(|m| m.request_focus(id));
            ctx.request_repaint();
        }
    }

    // A right-click moves the field's cursor (egui places it on any press), which would
    // lose the selection the menu is for: remember the selection from before, while no
    // right button is down and the menu isn't open.
    let kept_id = id.with("rustdo_menu_selection");
    let open_id = id.with("rustdo_menu_open");
    let pass = ctx.cumulative_pass_nr();
    let menu_was_open = ctx.data(|d| d.get_temp::<u64>(open_id)).is_some_and(|p| p + 1 >= pass);
    let right_button = ctx.input(|i| i.pointer.secondary_down() || i.pointer.secondary_released());
    if !menu_was_open && !right_button {
        if let Some(state) = TextEditState::load(&ctx, id) {
            ctx.data_mut(|d| d.insert_temp(kept_id, selection(&state, text)));
        }
    }

    r.context_menu(|ui| {
        ui.set_min_width(140.0);
        ctx.data_mut(|d| d.insert_temp(open_id, pass));
        let mut state = TextEditState::load(&ctx, id).unwrap_or_default();
        let n = text.chars().count();
        let (a, b) = ctx.data(|d| d.get_temp::<(usize, usize)>(kept_id)).map_or_else(|| selection(&state, text), |(a, b)| (a.min(n), b.min(n)));
        if !menu_was_open {
            // Show it selected again while the menu is open.
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            state.clone().store(&ctx, id);
        }
        let selected = a < b;
        if ui.add_enabled(selected, egui::Button::new(tr("✂ Cut"))).clicked() {
            platform::copy_text(&ctx, text[byte(text, a)..byte(text, b)].to_string());
            text.replace_range(byte(text, a)..byte(text, b), "");
            state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a))));
            state.clone().store(&ctx, id);
            ctx.memory_mut(|m| m.request_focus(id));
            changed = true;
            ui.close_menu();
        }
        if ui.add_enabled(selected || !text.is_empty(), egui::Button::new(tr("📄 Copy"))).on_hover_text(tr("The selected text, or all of it")).clicked() {
            let copied = if selected { &text[byte(text, a)..byte(text, b)] } else { text.as_str() };
            platform::copy_text(&ctx, copied.to_string());
            ui.close_menu();
        }
        if ui.button(tr("📋 Paste")).clicked() {
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            state.clone().store(&ctx, id);
            ctx.data_mut(|d| d.insert_temp(id.with("rustdo_menu_multiline"), r.rect.height() > 40.0 || text.contains('\n')));
            platform::request_paste_into(&ctx, paste_key);
            ui.close_menu();
        }
        if platform::HAS_EMOJI_PICKER && ui.button(tr("😀 Emoji…")).on_hover_text(tr("Win + . also opens it")).clicked() {
            // Typed where the cursor was.
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            state.clone().store(&ctx, id);
            request_emoji_picker(&ctx, id);
            ui.close_menu();
        }
        if ui.add_enabled(!text.is_empty(), egui::Button::new(tr("Select all"))).clicked() {
            let n = text.chars().count();
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
            state.store(&ctx, id);
            ctx.memory_mut(|m| m.request_focus(id));
            ui.close_menu();
        }
    });
    changed
}

/// Opens the device's emoji picker for the text field `id` (once it has the keyboard back,
/// e.g. after a click on an emoji button took it away). The field must use `text_menu`.
pub fn request_emoji_picker(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.insert_temp(id.with("rustdo_emoji_picker"), ctx.cumulative_pass_nr()));
    ctx.memory_mut(|m| m.request_focus(id));
    ctx.request_repaint();
}

/// The selection as character positions, start first (the end of the text when the field
/// was never clicked).
fn selection(state: &TextEditState, text: &str) -> (usize, usize) {
    let n = text.chars().count();
    match state.cursor.char_range() {
        Some(range) => {
            let [a, b] = range.sorted();
            (a.index.min(n), b.index.min(n))
        }
        None => (n, n),
    }
}

/// The byte offset of character `i` in `text`.
fn byte(text: &str, i: usize) -> usize {
    text.char_indices().nth(i).map_or(text.len(), |(b, _)| b)
}
