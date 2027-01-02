//! The screens of a shopping list: its items by aisle, the basket, what to buy again, and an
//! item's details.

use crate::app::{accent, back_button, card, check_button, danger, empty_state, field_height, is_touch, paint_check, section_header, swipe, Action, Swipe, Tip};
use crate::i18n::{tr, trf};
use crate::model::{Store, Task, View};
use crate::shopping::Aisle;
use eframe::egui::{self, Align, CursorIcon, FontId, Id, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use uuid::Uuid;

/// How many things to buy again show before "Show all".
const SOME: usize = 12;

/// The list itself: open items by aisle, the basket, and what to buy again.
pub(crate) fn items(ui: &mut egui::Ui, store: &Store, list: Uuid, selected: Option<Uuid>, actions: &mut Vec<Action>) {
    let Some(l) = store.lists.iter().find(|l| l.id == list) else { return };
    let mut open: Vec<&Task> = store.tasks.iter().filter(|t| t.list_id == list && !t.done).collect();
    store.sort_for(View::List(list), &mut open);
    let mut basket: Vec<&Task> = store.tasks.iter().filter(|t| t.list_id == list && t.done).collect();
    basket.sort_by_key(|t| std::cmp::Reverse(t.completed_at));

    if open.is_empty() && basket.is_empty() {
        empty_state(ui, icon(), tr("Nothing to buy. Add something above, with how much if you like: “Milk 2” or “500 g flour”."));
        ui.add_space(24.0);
    } else if open.is_empty() {
        empty_state(ui, "✔", tr("Everything's in the basket."));
        ui.add_space(24.0);
    }
    let mut aisle = None;
    for t in open {
        let a = l.aisle_of(&t.title);
        if aisle != Some(a) {
            aisle = Some(a);
            ui.add_space(6.0);
            ui.label(RichText::new(a.label()).strong().color(accent()));
        }
        row(ui, t, a, selected == Some(t.id), store, actions);
    }

    if !basket.is_empty() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            section_header(ui, tr("In the basket"), basket.len());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(tr("Clear")).on_hover_text(tr("Done shopping: takes these off the list. They stay under Buy again.")).clicked() {
                    actions.push(Action::ClearBasket(list));
                }
            });
        });
        for t in basket {
            row(ui, t, l.aisle_of(&t.title), selected == Some(t.id), store, actions);
        }
    }

    let again = store.buy_again(list, "");
    if !again.is_empty() {
        ui.add_space(10.0);
        section_header(ui, tr("Buy again"), again.len());
        ui.add_space(2.0);
        let all_id = Id::new(("buy_again_all", list));
        let all = ui.data(|d| d.get_temp::<bool>(all_id)).unwrap_or(false);
        ui.horizontal_wrapped(|ui| {
            for b in again.iter().take(if all { usize::MAX } else { SOME }) {
                suggestion(ui, list, &b.name, None, actions);
            }
            if again.len() > SOME {
                let text = if all { tr("Show fewer") } else { tr("Show all") };
                if ui.add(egui::Button::new(RichText::new(text).color(accent())).frame(false)).clicked() {
                    ui.data_mut(|d| d.insert_temp(all_id, !all));
                }
            }
        });
        ui.add_space(12.0);
    }
}

/// While typing: bought before and starting with that, one tap away. Nothing when there's
/// nothing to suggest, so the list keeps its room. Returns whether one was chosen.
pub(crate) fn suggestions(ui: &mut egui::Ui, store: &Store, list: Uuid, typed: &str, actions: &mut Vec<Action>) -> bool {
    let found = store.buy_again(list, typed);
    if typed.trim().is_empty() || found.is_empty() {
        return false;
    }
    let quantity = crate::shopping::split_typed(typed).1;
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| found.iter().take(5).fold(false, |hit, b| suggestion(ui, list, &b.name, quantity.as_deref(), actions) || hit)).inner
}

fn suggestion(ui: &mut egui::Ui, list: Uuid, name: &str, quantity: Option<&str>, actions: &mut Vec<Action>) -> bool {
    let min = if is_touch(ui) { Vec2::new(0.0, 40.0) } else { Vec2::ZERO };
    let r = ui.add(egui::Button::new(format!("+ {name}")).min_size(min).wrap_mode(egui::TextWrapMode::Truncate));
    let chosen = r.clicked();
    if chosen {
        actions.push(Action::BuyAgain(list, name.to_string(), quantity.map(str::to_string)));
    }
    r.context_menu(|ui| {
        if ui.button(tr("Don't suggest this")).clicked() {
            actions.push(Action::ForgetBought(list, name.to_string()));
            ui.close_menu();
        }
    });
    chosen
}

/// One item: a tap anywhere on it puts it in the basket (or back); ⋯ opens its details.
fn row(ui: &mut egui::Ui, t: &Task, aisle: Aisle, selected: bool, store: &Store, actions: &mut Vec<Action>) {
    let vis = ui.visuals().clone();
    let weak = vis.weak_text_color();
    let touch = is_touch(ui);
    let (height, size, radius, inset, text_gap, more_w): (f32, f32, f32, f32, f32, f32) = if touch { (54.0, 18.0, 13.0, 28.0, 56.0, 48.0) } else { (40.0, 15.0, 9.5, 22.0, 44.0, 32.0) };
    // At 200% text the row grows with it.
    let line = ui.fonts(|f| f.row_height(&FontId::proportional(size)));
    let height = height.max(line + 16.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    let bg = if selected {
        vis.selection.bg_fill.gamma_multiply(0.35)
    } else if resp.hovered() {
        vis.widgets.hovered.weak_bg_fill
    } else {
        vis.faint_bg_color
    };
    ui.painter().rect_filled(rect, 6.0, if t.done { bg.gamma_multiply(0.6) } else { bg });
    let more_rect = Rect::from_min_max(Pos2::new(rect.right() - more_w, rect.top()), rect.max);
    let more = ui.interact(more_rect, Id::new(("item_more", t.id)), Sense::click());
    let dot = if more.hovered() { accent() } else { weak };
    for dx in [-5.0, 0.0, 5.0] {
        ui.painter().circle_filled(more_rect.center() + Vec2::new(dx, 0.0), 1.6, dot);
    }
    more.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, trf("Details: {title}", &[("title", &t.title)])));
    let label = t.label();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, t.done, &label));
    paint_check(ui.painter(), Pos2::new(rect.left() + inset, rect.center().y), radius, t.done, resp.hovered() && !more.hovered(), &vis);

    // The quantity at the right, then as much of the name as fits.
    let color = if t.done { weak } else { vis.text_color() };
    let mut right = more_rect.left() - 4.0;
    if let Some(q) = t.quantity.as_deref().filter(|q| !q.trim().is_empty()) {
        let mut job = LayoutJob::simple_singleline(q.to_string(), FontId::proportional(size), if t.done { weak } else { accent() });
        job.wrap = TextWrapping::truncate_at_width(rect.width() * 0.35);
        let galley = ui.fonts(|f| f.layout_job(job));
        right -= galley.size().x;
        ui.painter().galley(Pos2::new(right, rect.center().y - galley.size().y / 2.0), galley, color);
        right -= 10.0;
    }
    let left = rect.left() + text_gap;
    let mut job = LayoutJob::single_section(
        t.title.clone(),
        TextFormat {
            font_id: FontId::proportional(size),
            color,
            strikethrough: if t.done { Stroke::new(1.0_f32, weak) } else { Stroke::NONE },
            ..Default::default()
        },
    );
    // A note ("the blue one") follows the name, fainter.
    if let Some(note) = t.notes.lines().find(|l| !l.trim().is_empty()) {
        job.append(note.trim(), 10.0, TextFormat { font_id: FontId::proportional(size * 0.8), color: weak, valign: Align::Center, ..Default::default() });
    }
    job.wrap = TextWrapping::truncate_at_width((right - left).max(10.0));
    let galley = ui.fonts(|f| f.layout_job(job));
    ui.painter().galley(Pos2::new(left, rect.center().y - galley.size().y / 2.0), galley, color);

    match swipe(ui, rect, t.id, |p| more_rect.contains(p)) {
        Some(Swipe::Right) => actions.push(Action::ToggleDone(t.id)),
        Some(Swipe::Left) => actions.push(Action::Delete(t.id)),
        None => {}
    }
    if more.tip(tr("Details")).clicked() {
        actions.push(Action::Select(t.id));
    } else if resp.clone().on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.push(Action::ToggleDone(t.id));
    }
    resp.context_menu(|ui| {
        ui.menu_button(tr("Aisle"), |ui| {
            for a in Aisle::ALL {
                if ui.selectable_label(a == aisle, a.label()).clicked() {
                    actions.push(Action::MoveAisle(t.id, a));
                    ui.close_menu();
                }
            }
        });
        if ui.button(tr("✏  Details")).clicked() {
            actions.push(Action::Select(t.id));
            ui.close_menu();
        }
        if store.lists.len() > 1 {
            ui.menu_button(tr("➡  Move to list"), |ui| {
                for l in store.lists.iter().filter(|l| l.id != t.list_id) {
                    if ui.button(&l.name).clicked() {
                        actions.push(Action::MoveToList(t.id, l.id));
                        ui.close_menu();
                    }
                }
            });
        }
        ui.separator();
        if ui.button(RichText::new(tr("🗑  Take off the list")).color(danger())).clicked() {
            actions.push(Action::Delete(t.id));
            ui.close_menu();
        }
    });
}

/// What was done in an item's details.
#[derive(Default)]
pub(crate) struct Details {
    pub changed: bool,
    pub close: bool,
    pub toggle_done: bool,
    pub delete: bool,
    pub aisle: Option<Aisle>,
}

/// An item's details: its name, how much, which aisle, its list and a note.
pub(crate) fn details(ui: &mut egui::Ui, task: &mut Task, aisle: Aisle, lists: &[(Uuid, String)], narrow: bool) -> Details {
    let mut out = Details::default();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if narrow {
            out.close = back_button(ui, tr("Back")).clicked();
            return;
        }
        ui.label(RichText::new(tr("Details")).weak());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            out.close = ui.button("✖").tip(tr("Close (Esc)")).clicked();
        });
    });
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                out.toggle_done = check_button(ui, task.done, 22.0).clicked();
                let r = ui.add(egui::TextEdit::singleline(&mut task.title).font(FontId::proportional(18.0)).frame(false).desired_width(ui.available_width()));
                out.changed |= r.changed() | crate::textmenu::text_menu(&r, &mut task.title);
            });
        });
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("How much")).strong());
                let b = field_height(ui).y.max(26.0);
                let mut text = task.quantity.clone().unwrap_or_default();
                let before = text.clone();
                let step = |ui: &mut egui::Ui, text: &mut String, by: f64| {
                    let r = ui.add(egui::Button::new(if by < 0.0 { "−" } else { "+" }).min_size(Vec2::splat(b)));
                    if r.on_hover_text(if by < 0.0 { tr("Less") } else { tr("More") }).clicked() {
                        *text = stepped(text, by);
                    }
                };
                step(ui, &mut text, -1.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .id(Id::new(("item_quantity", task.id)))
                        .hint_text("1")
                        .desired_width(90.0)
                        .min_size(Vec2::new(0.0, b))
                        .vertical_align(Align::Center)
                        .horizontal_align(Align::Center),
                );
                crate::textmenu::text_menu(&r, &mut text);
                step(ui, &mut text, 1.0);
                if text != before {
                    task.quantity = (!text.trim().is_empty()).then_some(text);
                    out.changed = true;
                }
            });
        });
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Aisle")).strong());
                let mut a = aisle;
                egui::ComboBox::from_id_salt("item_aisle").height(420.0).selected_text(a.label()).show_ui(ui, |ui| {
                    for choice in Aisle::ALL {
                        ui.selectable_value(&mut a, choice, choice.label());
                    }
                });
                out.aisle = (a != aisle).then_some(a);
            });
            ui.label(RichText::new(tr("RustDo remembers it for next time.")).weak().small());
        });
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("☰   List")).strong());
                let current = lists.iter().find(|(id, _)| *id == task.list_id).map_or("", |(_, n)| n);
                let mut list = task.list_id;
                egui::ComboBox::from_id_salt("move_list").selected_text(current).show_ui(ui, |ui| {
                    for (id, name) in lists {
                        ui.selectable_value(&mut list, *id, name);
                    }
                });
                if list != task.list_id {
                    task.list_id = list;
                    out.changed = true;
                }
            });
        });
        card(ui, |ui| {
            let r = ui.add(egui::TextEdit::multiline(&mut task.notes).hint_text(tr("Add note")).desired_rows(4).frame(false).desired_width(f32::INFINITY));
            out.changed |= r.changed() | crate::textmenu::text_menu(&r, &mut task.notes);
        });
        ui.add_space(4.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            out.delete = ui.add(egui::Button::new(RichText::new(tr("🗑  Take off the list")).color(danger()))).clicked();
        });
    });
    out
}

/// A quantity one more or less: "2" → "3", "500 g" → "600 g". Something without a number
/// counts as one.
fn stepped(text: &str, by: f64) -> String {
    let text = text.trim();
    let end = text.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(text.len());
    let (number, unit) = text.split_at(end);
    let comma = number.contains(',');
    let n: f64 = match number.replace(',', ".").parse() {
        Ok(n) => n,
        Err(_) if text.is_empty() => 1.0,
        Err(_) => return text.to_string(),
    };
    // Grams and the like move in bigger steps.
    let size = if n + by.min(0.0) >= 1000.0 { 500.0 } else if n + by.min(0.0) >= 100.0 { 100.0 } else if n + by.min(0.0) >= 50.0 { 10.0 } else { 1.0 };
    let next = n + by * size;
    if next <= 0.0 || (next == 1.0 && unit.trim().is_empty()) {
        return if unit.trim().is_empty() { String::new() } else { text.to_string() };
    }
    let mut shown = format!("{}", (next * 100.0).round() / 100.0);
    if comma {
        shown = shown.replace('.', ",");
    }
    format!("{shown}{unit}")
}

/// Shopping lists' icon: 🛒 where the device's own emojis draw it (egui's font doesn't have it).
pub(crate) fn icon() -> &'static str {
    if crate::emoji::active() { "🛒" } else { "📦" }
}

#[cfg(test)]
mod tests {
    use super::stepped;

    #[test]
    fn quantity_steps() {
        for (from, by, to) in [
            ("", 1.0, "2"),
            ("2", 1.0, "3"),
            ("2", -1.0, ""),
            ("", -1.0, ""),
            ("500 g", 1.0, "600 g"),
            ("100 g", -1.0, "90 g"),
            ("1,5 l", 1.0, "2,5 l"),
            ("1 kg", -1.0, "1 kg"),
            ("3 packs", -1.0, "2 packs"),
            ("a few", 1.0, "a few"),
        ] {
            assert_eq!(stepped(from, by), to, "{from} {by}");
        }
    }
}
