//! The week view: seven days with what's due and whose it is, for all lists or one.
//! Tasks move to another day by dragging them there, or from their menu.

use crate::app::{accent, check_button, danger, is_touch, names_text, Action, Tip};
use crate::i18n::{self, tr, trf};
use crate::model::{Store, Task};
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{self, Align, CursorIcon, Id, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use uuid::Uuid;

/// Wide enough for seven columns (in points, so bigger text gets there later).
const COLUMNS_FROM: f32 = 860.0;

/// What the week page shows. Only for as long as RustDo is open.
#[derive(Default)]
pub(crate) struct Shown {
    /// Weeks from now.
    pub ahead: i64,
    /// One list, or all.
    pub list: Option<Uuid>,
    /// Just yours, and those for anyone.
    pub mine: bool,
    /// A new task is for this day (today otherwise).
    pub add_to: Option<NaiveDate>,
}

impl Shown {
    /// The first of the seven days: today, or a week on from that.
    pub fn first(&self, today: NaiveDate) -> NaiveDate {
        today + Duration::days(7 * self.ahead)
    }

    /// The day a new task is for.
    pub fn new_day(&self, today: NaiveDate) -> NaiveDate {
        let first = self.first(today);
        self.add_to.filter(|d| (0..7).contains(&(*d - first).num_days())).unwrap_or(first)
    }
}

/// Seven days from `first` with their open tasks. Late ones are with today.
pub(crate) fn days<'a>(store: &'a Store, shown: &Shown, today: NaiveDate) -> Vec<(NaiveDate, Vec<&'a Task>)> {
    let first = shown.first(today);
    let me = store.settings.my_name.trim();
    let mut out: Vec<(NaiveDate, Vec<&Task>)> = (0..7).map(|i| (first + Duration::days(i), Vec::new())).collect();
    for t in store.tasks.iter().filter(|t| !t.done && shown.list.is_none_or(|l| t.list_id == l)) {
        if shown.mine && !t.assignees().is_empty() && !t.is_for(me) {
            continue;
        }
        let Some(day) = t.planned_date() else { continue };
        let i = (day.max(today) - first).num_days();
        if (0..7).contains(&i) {
            out[i as usize].1.push(t);
        }
    }
    for (_, tasks) in &mut out {
        tasks.sort_by_key(|t| (t.planned_date(), !t.important, t.reminder.map(|r| r.time()), t.title.to_lowercase()));
    }
    out
}

/// "Today", "Tomorrow", or the day's name.
fn day_name(day: NaiveDate, today: NaiveDate) -> String {
    match (day - today).num_days() {
        0 => tr("Today").to_string(),
        1 => tr("Tomorrow").to_string(),
        _ => i18n::weekday(day),
    }
}

/// "Jan 2", without the day's name.
fn day_date(day: NaiveDate) -> String {
    let date = i18n::date_short(day, false);
    date.split_once(' ').map_or(date.as_str(), |(_, d)| d).to_string()
}

/// Above the days: which week, which list, whose.
pub(crate) fn bar(ui: &mut egui::Ui, store: &Store, shown: &mut Shown, today: NaiveDate) {
    if shown.list.is_some_and(|l| !store.lists.iter().any(|x| x.id == l)) {
        shown.list = None;
    }
    let side = if is_touch(ui) { 44.0 } else { 26.0 };
    ui.horizontal_wrapped(|ui| {
        let arrow = |ui: &mut egui::Ui, text: &str, tip: &str, on: bool| ui.add_enabled(on, egui::Button::new(text).min_size(Vec2::splat(side))).tip(tip).clicked();
        if arrow(ui, "⏴", tr("The week before"), shown.ahead > 0) {
            shown.ahead -= 1;
        }
        let first = shown.first(today);
        let range = format!("{} – {}", day_date(first), day_date(first + Duration::days(6)));
        if ui.add(egui::Label::new(range).sense(Sense::click())).on_hover_text(tr("Back to today")).clicked() {
            shown.ahead = 0;
        }
        if arrow(ui, "⏵", tr("The week after"), shown.ahead < 52) {
            shown.ahead += 1;
        }
        let name = shown.list.map_or(tr("All lists").to_string(), |l| store.list_name(l).to_string());
        egui::ComboBox::from_id_salt("week_list").selected_text(name).width(if is_touch(ui) { 90.0 } else { 120.0 }).truncate().show_ui(ui, |ui| {
            ui.selectable_value(&mut shown.list, None, tr("All lists"));
            for l in store.lists.iter().filter(|l| !l.is_shopping()) {
                ui.selectable_value(&mut shown.list, Some(l.id), &l.name);
            }
        });
        // Only where someone has been given something.
        let me = store.settings.my_name.trim();
        if !me.is_empty() && (shown.mine || store.tasks.iter().any(|t| !t.done && !t.assignees().is_empty())) {
            ui.toggle_value(&mut shown.mine, tr("Mine")).on_hover_text(tr("Your chores, and those for anyone"));
        }
    });
}

/// The days: seven columns when there's room, under each other otherwise. `row` draws a task
/// as in any list.
pub(crate) fn page(
    ui: &mut egui::Ui,
    store: &Store,
    shown: &mut Shown,
    selected: Option<Uuid>,
    today: NaiveDate,
    actions: &mut Vec<Action>,
    row: &mut dyn FnMut(&mut egui::Ui, &Task, &mut Vec<Action>) -> egui::Response,
) -> bool {
    let days = days(store, shown, today);
    let mut add = false;
    let drag_id = drag_id();
    let dragged: Option<Uuid> = ui.data(|d| d.get_temp(drag_id));
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let mut areas: Vec<(NaiveDate, Rect)> = Vec::new();
    let wide = ui.available_width() >= COLUMNS_FROM;

    let mut header = |ui: &mut egui::Ui, day: NaiveDate, count: usize, short: bool| {
        ui.horizontal(|ui| {
            let now = day == today;
            let name = if short && (day - today).num_days() != 0 { i18n::weekday_short(day.weekday().num_days_from_monday() as usize) } else { day_name(day, today) };
            let mut text = RichText::new(name).strong();
            if now {
                text = text.color(accent());
            }
            ui.label(text);
            ui.label(RichText::new(if short { day.day().to_string() } else { day_date(day) }).weak());
            if count > 0 && !short {
                ui.label(RichText::new(count.to_string()).weak());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let size = if is_touch(ui) { Vec2::new(44.0, 36.0) } else { Vec2::splat(22.0) };
                let b = ui.add(egui::Button::new("+").frame(false).min_size(size)).tip(&trf("Add a task for {day}", &[("day", &day_name(day, today))]));
                if b.clicked() {
                    shown.add_to = Some(day);
                    add = true;
                }
            });
        });
    };

    if wide {
        let gap = 6.0;
        let w = (ui.available_width() - 6.0 * gap) / 7.0;
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (day, tasks) in &days {
                let r = ui.allocate_ui_with_layout(Vec2::new(w, height), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(w);
                    ui.set_min_height(height - 4.0);
                    let rect = ui.max_rect();
                    ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
                    egui::Frame::new().inner_margin(6.0).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        header(ui, *day, tasks.len(), true);
                        for t in tasks {
                            note_drag(&tile(ui, store, t, selected == Some(t.id), today, actions), t.id);
                        }
                    });
                });
                areas.push((*day, r.response.rect));
            }
        });
    } else {
        for (day, tasks) in &days {
            let r = ui.scope(|ui| {
                ui.add_space(4.0);
                header(ui, *day, tasks.len(), false);
                for t in tasks {
                    let r = row(ui, t, actions);
                    if !is_touch(ui) {
                        note_drag(&r, t.id);
                    }
                }
                if tasks.is_empty() {
                    ui.separator();
                }
            });
            areas.push((*day, r.response.rect));
        }
        ui.add_space(40.0);
    }

    if let Some(id) = dragged {
        // The gaps between days belong to one of them too.
        let over = pointer.filter(|p| ui.clip_rect().contains(*p)).and_then(|p| {
            if wide { areas.iter().find(|(_, r)| r.expand(4.0).contains(p)) } else { areas.iter().rev().find(|(_, r)| r.top() <= p.y).or(areas.first()) }
        });
        if let Some((_, r)) = over {
            ui.painter().rect_stroke(*r, 6.0, Stroke::new(2.0_f32, accent()), egui::StrokeKind::Inside);
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if let (Some(p), false) = (pointer, wide) {
            crate::notes_ui::edge_scroll(ui, p);
        }
        // What's being dragged, at the pointer.
        if let (Some(p), Some(t)) = (pointer, store.task(id)) {
            let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, drag_id));
            let galley = painter.layout_no_wrap(t.title.chars().take(40).collect(), egui::FontId::proportional(14.0), ui.visuals().strong_text_color());
            let size = galley.size() + Vec2::new(16.0, 10.0);
            let x = (p.x + 12.0).min(ui.ctx().screen_rect().right() - size.x - 4.0);
            let rect = Rect::from_min_size(Pos2::new(x, p.y - 34.0), size);
            painter.rect(rect, 6.0, ui.visuals().window_fill, Stroke::new(1.0_f32, accent()), egui::StrokeKind::Inside);
            painter.galley(rect.min + Vec2::new(8.0, 5.0), galley, ui.visuals().text_color());
        }
        if ui.input(|i| !i.pointer.primary_down()) {
            if let Some((day, _)) = over {
                actions.push(Action::MoveToDay(id, *day));
            }
            ui.data_mut(|d| d.remove::<Uuid>(drag_id));
        }
        ui.ctx().request_repaint();
    }
    add
}

pub(crate) fn drag_id() -> Id {
    Id::new(("task_drag", crate::model::View::Week))
}

fn note_drag(r: &egui::Response, task: Uuid) {
    if r.drag_started() {
        r.ctx.data_mut(|d| d.insert_temp(drag_id(), task));
    }
}

/// A task in a column: its circle and title (on as many lines as it takes), then whose it is
/// and which list.
fn tile(ui: &mut egui::Ui, store: &Store, t: &Task, selected: bool, today: NaiveDate, actions: &mut Vec<Action>) -> egui::Response {
    let vis = ui.visuals().clone();
    let late = t.is_overdue(today);
    let me = store.settings.my_name.trim();
    let who = t.assignees();
    let mine = !me.is_empty() && t.is_for(me);
    let fill = if selected { vis.selection.bg_fill.gamma_multiply(0.35) } else { vis.widgets.inactive.weak_bg_fill };
    let mut frame = egui::Frame::new().fill(fill).corner_radius(5.0).inner_margin(5.0);
    if late {
        frame = frame.stroke(Stroke::new(1.0_f32, danger()));
    }
    let mut ticked = false;
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ticked = check_button(ui, false, 16.0).clicked();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(egui::Label::new(RichText::new(t.label())).wrap().selectable(false));
                let mut meta: Vec<String> = Vec::new();
                if let Some(r) = t.reminder.filter(|r| !t.reminder_fired && Some(r.date()) == t.planned_date()) {
                    meta.push(crate::model::format_time(r, store.settings.clock_24h));
                }
                if let Some(due) = t.due.filter(|_| late) {
                    meta.push(crate::model::relative_date(due, today));
                }
                if t.recurrence != crate::model::Recurrence::Never {
                    meta.push("🔁".into());
                }
                if !who.is_empty() {
                    let text = RichText::new(format!("👤 {}", names_text(&who))).small();
                    ui.add(egui::Label::new(if mine { text.color(accent()) } else { text.weak() }).wrap().selectable(false));
                }
                if store.lists.len() > 1 {
                    meta.push(store.list_name(t.list_id).to_string());
                }
                let text = RichText::new(meta.join(" · ")).small();
                ui.add(egui::Label::new(if late { text.color(danger()) } else { text.weak() }).wrap().selectable(false));
            });
        });
    });
    let rect = inner.response.rect;
    // Beside the circle, so that keeps its own clicks.
    let body = Rect::from_min_max(Pos2::new(rect.left() + 26.0, rect.top()), rect.max);
    let r = ui.interact(body, Id::new(("week_tile", t.id)), Sense::click_and_drag());
    let spoken = std::iter::once(t.label()).chain((!who.is_empty()).then(|| names_text(&who))).collect::<Vec<_>>().join(", ");
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &spoken));
    if r.hovered() {
        ui.painter().rect_stroke(rect, 5.0, Stroke::new(1.0_f32, accent().gamma_multiply(0.6)), egui::StrokeKind::Inside);
    }
    if ticked {
        actions.push(Action::SwipeDone(t.id));
    } else if r.clicked() {
        actions.push(Action::Select(t.id));
    }
    r.context_menu(|ui| {
        move_menu(ui, t, today, actions);
        if ui.button(tr("✔  Mark as completed")).clicked() {
            actions.push(Action::SwipeDone(t.id));
            ui.close_menu();
        }
        ui.separator();
        if ui.button(RichText::new(tr("🗑  Delete task")).color(danger())).clicked() {
            actions.push(Action::Delete(t.id));
            ui.close_menu();
        }
    });
    r
}

/// "Move to day": the next seven days.
pub(crate) fn move_menu(ui: &mut egui::Ui, t: &Task, today: NaiveDate, actions: &mut Vec<Action>) {
    ui.menu_button(tr("📅  Move to day"), |ui| {
        for i in 0..8 {
            let day = today + Duration::days(i);
            let label = match i {
                0 | 1 => day_name(day, today),
                _ => i18n::date_short(day, false),
            };
            if ui.selectable_label(t.planned_date() == Some(day), label).clicked() {
                actions.push(Action::MoveToDay(t.id, day));
                ui.close_menu();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{tests_now as now, View};

    #[test]
    fn a_week_by_day() {
        let mut s = Store::default();
        let today = now().date();
        s.settings.my_name = "Kim".into();
        let add = |s: &mut Store, title: &str, days: Option<i64>, who: &[&str]| {
            let id = s.add_task(title, View::All, now()).unwrap();
            let t = s.task_mut(id).unwrap();
            t.due = days.map(|d| today + Duration::days(d));
            t.set_assignees(who);
            id
        };
        add(&mut s, "Late", Some(-3), &[]);
        add(&mut s, "Bins", Some(1), &["Sam"]);
        add(&mut s, "Plants", Some(1), &["kim"]);
        add(&mut s, "Someday", None, &[]);
        let next = add(&mut s, "Next week", Some(7), &[]);
        let titles = |s: &Store, shown: &Shown| days(s, shown, today).into_iter().map(|(_, t)| t.iter().map(|t| t.title.clone()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut shown = Shown::default();
        let all = titles(&s, &shown);
        assert_eq!((all[0].join(","), all[1].join(",")), ("Late".into(), "Bins,Plants".into()));
        assert!(all[2..].iter().all(Vec::is_empty));
        shown.mine = true;
        assert_eq!(titles(&s, &shown)[1], ["Plants"]);
        shown.ahead = 1;
        // Late ones don't come along to the next week.
        assert_eq!(titles(&s, &shown).concat(), ["Next week"]);
        assert_eq!(shown.new_day(today), today + Duration::days(7));
        shown.add_to = Some(today + Duration::days(9));
        assert_eq!(shown.new_day(today), today + Duration::days(9));
        assert!(s.view_contains(View::Week, s.task(next).unwrap(), today + Duration::days(1)));
        assert!(!s.view_contains(View::Week, s.task(next).unwrap(), today));
        shown.list = Some(Uuid::new_v4());
        assert!(titles(&s, &shown).concat().is_empty());
    }

    #[test]
    fn moving_to_a_day_takes_the_reminder_along() {
        let mut s = Store::default();
        let today = now().date();
        let day = |d: i64| today + Duration::days(d);
        let id = s.add_task("Call", View::All, now()).unwrap();
        // The evening before.
        let t = s.task_mut(id).unwrap();
        t.due = Some(day(2));
        t.reminder = Some(day(1).and_hms_opt(18, 0, 0).unwrap());
        assert!(s.move_to_day(id, day(5), now()));
        let t = s.task(id).unwrap();
        assert_eq!((t.due, t.reminder), (Some(day(5)), day(4).and_hms_opt(18, 0, 0)));
        assert!(!s.move_to_day(id, day(5), now()));
        // Only a reminder: that moves, and there's still no due date.
        let t = s.task_mut(id).unwrap();
        t.due = None;
        t.reminder_fired = true;
        assert!(s.move_to_day(id, day(1), now()));
        let t = s.task(id).unwrap();
        assert_eq!((t.due, t.reminder, t.reminder_fired), (None, day(1).and_hms_opt(18, 0, 0), false));
    }
}
