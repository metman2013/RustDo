//! Chores shared fairly: who did how many, and who's away (Take turns skips them, and their
//! chores can go to someone else meanwhile).
//!
//! Both live with the chores list, so everyone in it sees the same.

use crate::app::{accent, dialog_width, dialog_window, is_touch, small_btn, Tip};
use crate::i18n::{self, tr, trf};
use crate::model::{next_people_for, Store, Task, TaskList};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, NaiveTime};
use eframe::egui::{self, Align, Color32, Layout, Rect, RichText, Sense, Vec2};
use std::collections::BTreeMap;
use uuid::Uuid;

/// Counts of deleted chores are kept this long: last month is the furthest back shown.
const KEPT_DAYS: i64 = 70;

pub type Kept = BTreeMap<NaiveDate, BTreeMap<String, u32>>;

/// Whose work a task holds, and when it was done: the task itself and its subtasks.
fn credits(t: &Task) -> Vec<(NaiveDateTime, &str)> {
    let own = t.completed_at.filter(|_| t.done).into_iter().flat_map(|at| t.done_by_all().into_iter().map(move |who| (at, who)));
    let parts = t.steps.iter().filter(|s| s.done).filter_map(|s| s.done_at.map(|at| (at, s))).flat_map(|(at, s)| s.done_by_all().into_iter().map(move |who| (at, who)));
    own.chain(parts).collect()
}

fn add(counts: &mut Vec<(String, usize)>, who: &str, n: usize) {
    match counts.iter_mut().find(|(name, _)| name.eq_ignore_ascii_case(who)) {
        Some((_, c)) => *c += n,
        None => counts.push((who.to_string(), n)),
    }
}

impl TaskList {
    /// Whether someone is away on `day`.
    pub fn is_away(&self, who: &str, day: NaiveDate) -> bool {
        self.away.iter().any(|(name, back)| name.eq_ignore_ascii_case(who.trim()) && day < *back)
    }
}

impl Store {
    /// How many chores each person did from `from` up to `to` (not included), by name.
    pub fn done_between(&self, lists: &[Uuid], from: NaiveDateTime, to: NaiveDateTime) -> Vec<(String, usize)> {
        let mut counts = Vec::new();
        for t in self.tasks.iter().filter(|t| lists.contains(&t.list_id)) {
            for (at, who) in credits(t) {
                if at >= from && at < to {
                    add(&mut counts, who, 1);
                }
            }
        }
        for l in self.lists.iter().filter(|l| lists.contains(&l.id)) {
            for (_, who) in l.kept.range(from.date()..to.date()) {
                for (name, n) in who {
                    add(&mut counts, name, *n as usize);
                }
            }
        }
        counts.sort_by_key(|(name, _)| name.to_lowercase());
        counts
    }

    /// A chore that's being deleted still counts for who did it (`back`: it's put back).
    pub fn keep_count(&mut self, t: &Task, back: bool, today: NaiveDate) {
        let Some(l) = self.lists.iter_mut().find(|l| l.id == t.list_id && l.chores) else { return };
        for (at, who) in credits(t) {
            let day = l.kept.entry(at.date()).or_default();
            let n = day.entry(who.to_string()).or_default();
            *n = if back { n.saturating_sub(1) } else { *n + 1 };
            day.retain(|_, n| *n > 0);
        }
        l.kept.retain(|day, who| !who.is_empty() && (today - *day).num_days() < KEPT_DAYS);
    }

    /// Everyone in the list who's there on `day`, for passing a chore on: whoever has it now
    /// keeps their place in the order, also when they're away.
    pub fn present(&self, list: Uuid, day: NaiveDate, current: &[&str]) -> Vec<String> {
        let mut people = self.people(list);
        if let Some(l) = self.lists.iter().find(|l| l.id == list) {
            people.retain(|p| !l.is_away(p, day) || current.iter().any(|c| c.trim().eq_ignore_ascii_case(p)));
        }
        people
    }

    /// Someone is away and back on `back` (`None`: here again), in every chores list they're in.
    pub fn set_away(&mut self, who: &str, back: Option<NaiveDate>, today: NaiveDate) {
        let who = who.trim();
        let lists: Vec<Uuid> = self.lists.iter().filter(|l| l.chores).map(|l| l.id).collect();
        for id in lists {
            let there = self.people(id).iter().any(|p| p.eq_ignore_ascii_case(who));
            if let Some(l) = self.lists.iter_mut().find(|l| l.id == id) {
                l.away.retain(|name, until| !name.eq_ignore_ascii_case(who) && *until > today);
                if let Some(back) = back.filter(|b| there && *b > today) {
                    l.away.insert(who.to_string(), back);
                }
            }
        }
    }

    /// When someone who's away is back.
    pub fn away_until(&self, who: &str, today: NaiveDate) -> Option<NaiveDate> {
        self.lists.iter().filter(|l| l.chores).flat_map(|l| &l.away).filter(|(name, back)| name.eq_ignore_ascii_case(who.trim()) && **back > today).map(|(_, back)| *back).max()
    }

    /// Someone's open chores (or parts of one) that are due before `back`.
    pub fn chores_before(&self, who: &str, back: NaiveDate) -> Vec<Uuid> {
        let theirs = |t: &&Task| {
            !t.done && self.is_chores(t.list_id) && t.planned_date().is_none_or(|d| d < back) && (t.is_for(who) || t.steps.iter().any(|s| !s.done && s.is_for(who)))
        };
        self.tasks.iter().filter(theirs).map(|t| t.id).collect()
    }

    /// Gives `who`'s part in these chores to `to`, or to whoever's next. Returns how many.
    pub fn hand_over(&mut self, chores: &[Uuid], who: &str, to: Option<&str>, today: NaiveDate) -> usize {
        let mut count = 0;
        for id in chores {
            let Some(t) = self.task(*id) else { continue };
            let day = t.planned_date().unwrap_or(today).max(today);
            let next = match to {
                Some(to) => Some(to.to_string()),
                None => next_people_for(&self.present(t.list_id, day, &[who]), &[who]).and_then(|mut p| p.pop()),
            };
            let Some(next) = next.filter(|n| !n.eq_ignore_ascii_case(who)) else { continue };
            let swapped = |names: Vec<&str>| -> Option<Vec<String>> {
                names.iter().any(|n| n.eq_ignore_ascii_case(who)).then(|| {
                    let mut out: Vec<String> = Vec::new();
                    for n in names {
                        let n = if n.eq_ignore_ascii_case(who) { next.as_str() } else { n };
                        if !out.iter().any(|o| o.eq_ignore_ascii_case(n)) {
                            out.push(n.to_string());
                        }
                    }
                    out
                })
            };
            let Some(t) = self.task_mut(*id) else { continue };
            if let Some(names) = swapped(t.assignees()) {
                t.set_assignees(&names);
            }
            for s in t.steps.iter_mut().filter(|s| !s.done) {
                if let Some(names) = swapped(s.assignees()) {
                    s.set_assignees(&names);
                }
            }
            count += 1;
        }
        count
    }
}

/// Both sides changed it since the last sync (see [`crate::shopping::merge_field`]).
pub fn merge_kept(ours: Kept, theirs: Kept) -> Kept {
    let mut all = ours;
    for (day, who) in theirs {
        let d = all.entry(day).or_default();
        for (name, n) in who {
            let c = d.entry(name).or_default();
            *c = (*c).max(n);
        }
    }
    all
}

// ---------------------------------------------------------------------- the dialog

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Period {
    ThisWeek,
    LastWeek,
    ThisMonth,
    LastMonth,
}

impl Period {
    const ALL: [Period; 4] = [Self::ThisWeek, Self::LastWeek, Self::ThisMonth, Self::LastMonth];

    fn label(self) -> &'static str {
        match self {
            Self::ThisWeek => tr("This week"),
            Self::LastWeek => tr("Last week"),
            Self::ThisMonth => tr("This month"),
            Self::LastMonth => tr("Last month"),
        }
    }

    /// Its first day, and the day after its last.
    pub fn range(self, today: NaiveDate) -> (NaiveDate, NaiveDate) {
        let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
        let first = today.with_day(1).unwrap_or(today);
        match self {
            Self::ThisWeek => (monday, monday + Duration::days(7)),
            Self::LastWeek => (monday - Duration::days(7), monday),
            Self::ThisMonth => (first, first + Months::new(1)),
            Self::LastMonth => (first - Months::new(1), first),
        }
    }
}

/// "Who does what": how many chores each person did, and who's away.
pub(crate) struct Dialog {
    list: Uuid,
    /// Every chores list together.
    all: bool,
    period: Period,
    who: String,
    back: NaiveDate,
    /// Just marked away: offer to give these chores to someone else.
    hand: Option<(String, NaiveDate)>,
}

/// What came of showing it.
#[derive(Default)]
pub(crate) struct Outcome {
    pub close: bool,
    pub changed: bool,
    pub say: Option<String>,
}

impl Dialog {
    pub fn new(list: Uuid, me: &str, today: NaiveDate) -> Self {
        Self { list, all: false, period: Period::ThisWeek, who: me.trim().to_string(), back: today + Duration::days(7), hand: None }
    }

    pub fn show(&mut self, ctx: &egui::Context, store: &mut Store, today: NaiveDate, insets: [f32; 4]) -> Outcome {
        let mut out = Outcome::default();
        let chores: Vec<Uuid> = store.lists.iter().filter(|l| l.chores).map(|l| l.id).collect();
        if !chores.contains(&self.list) {
            out.close = true;
            return out;
        }
        let lists = if self.all { chores.clone() } else { vec![self.list] };
        let mut people: Vec<String> = Vec::new();
        for l in &lists {
            for p in store.people(*l) {
                if !people.iter().any(|x| x.eq_ignore_ascii_case(&p)) {
                    people.push(p);
                }
            }
        }
        people.sort_by_key(|p| p.to_lowercase());
        let me = store.settings.my_name.trim().to_string();
        let name = |p: &str| if p.eq_ignore_ascii_case(&me) { trf("{name} (you)", &[("name", &p)]) } else { p.to_string() };

        dialog_window(ctx, tr("Who does what"), insets).show(ctx, |ui| {
            let width = dialog_width(ui, 400.0);
            ui.set_width(width);
            egui::ScrollArea::vertical().max_height((ui.ctx().screen_rect().height() * 0.7).max(200.0)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for p in Period::ALL {
                        ui.selectable_value(&mut self.period, p, p.label());
                    }
                });
                if chores.len() > 1 {
                    ui.checkbox(&mut self.all, tr("All chores lists together"));
                }
                ui.add_space(4.0);
                let (from, to) = self.period.range(today);
                let mut counts = store.done_between(&lists, from.and_time(NaiveTime::MIN), to.and_time(NaiveTime::MIN));
                // Everyone has a line, also with none done.
                for p in &people {
                    add(&mut counts, p, 0);
                }
                counts.sort_by_key(|(name, _)| name.to_lowercase());
                let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
                if counts.is_empty() {
                    ui.label(RichText::new(tr("Nobody yet. Ticked-off chores count for whoever did them.")).weak());
                }
                for (who, n) in &counts {
                    bar(ui, &name(who), *n, *n as f32 / most as f32);
                }
                ui.add_space(4.0);
                if ui.checkbox(&mut store.settings.show_done_count, tr("Show this week's count above chores lists")).changed() {
                    out.changed = true;
                }

                ui.add_space(6.0);
                ui.separator();
                ui.label(RichText::new(tr("Away")).strong());
                ui.add(egui::Label::new(RichText::new(tr("Take turns skips someone who's away.")).weak()).wrap());
                let mut here_again = None;
                for p in &people {
                    if let Some(back) = store.away_until(p, today) {
                        ui.horizontal(|ui| {
                            ui.label(trf("{name}: back {date}", &[("name", &name(p)), ("date", &i18n::date_short(back, false))]));
                            if small_btn(ui, "✖").tip(tr("Here again")).clicked() {
                                here_again = Some(p.clone());
                            }
                        });
                    }
                }
                if let Some(p) = here_again {
                    store.set_away(&p, None, today);
                    self.hand = None;
                    out.changed = true;
                }
                if !people.is_empty() {
                    if !people.iter().any(|p| p.eq_ignore_ascii_case(&self.who)) {
                        self.who = people[0].clone();
                    }
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("away_who").selected_text(name(&self.who)).show_ui(ui, |ui| {
                            for p in &people {
                                if ui.selectable_label(p.eq_ignore_ascii_case(&self.who), name(p)).clicked() {
                                    self.who = p.clone();
                                }
                            }
                        });
                        ui.label(tr("is back on"));
                        ui.add(egui_extras::DatePickerButton::new(&mut self.back).id_salt("away_back"));
                        self.back = self.back.max(today + Duration::days(1));
                        if ui.button(tr("Set as away")).clicked() {
                            store.set_away(&self.who, Some(self.back), today);
                            self.hand = Some((self.who.clone(), self.back));
                            out.changed = true;
                        }
                    });
                }
                if let Some((who, back)) = self.hand.clone() {
                    let theirs = store.chores_before(&who, back);
                    let others: Vec<String> = people.iter().filter(|p| !p.eq_ignore_ascii_case(&who) && store.away_until(p, today).is_none()).cloned().collect();
                    if theirs.is_empty() || others.is_empty() {
                        self.hand = None;
                    } else {
                        ui.add_space(4.0);
                        let text = trf("{n} of {name}'s chores are due before then. Give them to:", &[("n", &theirs.len()), ("name", &who)]);
                        ui.add(egui::Label::new(text).wrap());
                        let mut to = None;
                        let mut leave = false;
                        ui.horizontal_wrapped(|ui| {
                            if others.len() > 1 && ui.button(tr("Whoever's next")).clicked() {
                                to = Some(None);
                            }
                            for o in &others {
                                if ui.button(name(o)).clicked() {
                                    to = Some(Some(o.clone()));
                                }
                            }
                            leave = ui.button(tr("Leave them")).clicked();
                        });
                        if let Some(to) = to {
                            let n = store.hand_over(&theirs, &who, to.as_deref(), today);
                            out.say = Some(i18n::plural(n, "{n} chore handed over", "{n} chores handed over"));
                            out.changed = true;
                        }
                        if leave || out.say.is_some() {
                            self.hand = None;
                        }
                    }
                }
            });
            ui.add_space(8.0);
            out.close = ui.button(tr("Close")).clicked();
        });
        out
    }
}

/// A person's line: name, a bar, and how many.
fn bar(ui: &mut egui::Ui, name: &str, n: usize, part: f32) {
    let h = if is_touch(ui) { 30.0 } else { 22.0 };
    let r = ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), h), Layout::left_to_right(Align::Center), |ui| {
        let w = ui.available_width();
        ui.allocate_ui_with_layout(Vec2::new(w * 0.34, h), Layout::left_to_right(Align::Center), |ui| {
            ui.set_width(w * 0.34);
            ui.add(egui::Label::new(name).truncate());
        });
        let (rect, _) = ui.allocate_exact_size(Vec2::new((ui.available_width() - 44.0).max(20.0), h * 0.5), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
        let filled = Rect::from_min_size(rect.min, Vec2::new(rect.width() * part, rect.height()));
        ui.painter().rect_filled(filled, 3.0, if n > 0 { accent() } else { Color32::TRANSPARENT });
        ui.label(RichText::new(n.to_string()).strong());
    });
    r.response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{name}: {n}")));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{tests_now as now, Recurrence, View};

    /// A chores list with Alex, Jo and Sam, and a weekly chore taking turns.
    fn home() -> (Store, Uuid, Uuid) {
        let mut s = Store::default();
        s.settings.my_name = "Alex".into();
        let list = s.add_list("Chores").unwrap();
        s.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        for p in ["Jo", "Sam"] {
            let id = s.add_task(&format!("{p}'s"), View::List(list), now()).unwrap();
            s.task_mut(id).unwrap().set_assignees(&[p]);
        }
        let bins = s.add_task("Bins", View::List(list), now()).unwrap();
        let t = s.task_mut(bins).unwrap();
        t.set_assignees(&["Alex"]);
        t.take_turns = true;
        t.recurrence = Recurrence::Weekly;
        t.due = Some(now().date());
        (s, list, bins)
    }

    fn day(d: i64) -> NaiveDate {
        now().date() + Duration::days(d)
    }

    #[test]
    fn turns_skip_someone_away() {
        let (mut s, _, bins) = home();
        // Jo's next, but away for the next time; back before the one after.
        s.set_away("jo", Some(day(10)), day(0));
        let next = s.set_done(bins, true, now()).unwrap();
        assert_eq!(s.task(next).unwrap().assignees(), ["Sam"]);
        let (mut s, _, bins) = home();
        s.set_away("Jo", Some(day(7)), day(0));
        let next = s.set_done(bins, true, now()).unwrap();
        assert_eq!(s.task(next).unwrap().assignees(), ["Jo"], "back that day");
        // Everyone else away: it stays.
        let (mut s, _, bins) = home();
        s.set_away("Jo", Some(day(10)), day(0));
        s.set_away("Sam", Some(day(10)), day(0));
        let next = s.set_done(bins, true, now()).unwrap();
        assert_eq!(s.task(next).unwrap().assignees(), ["Alex"]);
        s.set_away("Jo", None, day(0));
        assert_eq!((s.away_until("Jo", day(0)), s.away_until("sam", day(0))), (None, Some(day(10))));
        assert_eq!(s.away_until("Sam", day(10)), None, "back");
    }

    #[test]
    fn handing_over() {
        let (mut s, list, bins) = home();
        let later = s.add_task("Windows", View::List(list), now()).unwrap();
        let t = s.task_mut(later).unwrap();
        t.set_assignees(&["Alex"]);
        t.due = Some(day(20));
        let shared = s.add_task("Garden", View::List(list), now()).unwrap();
        s.task_mut(shared).unwrap().set_assignees(&["Alex", "Sam"]);
        s.set_away("Alex", Some(day(7)), day(0));
        let mine = s.chores_before("Alex", day(7));
        assert!(mine.contains(&bins) && mine.contains(&shared) && !mine.contains(&later));
        assert_eq!(s.clone().hand_over(&mine, "Alex", None, day(0)), 2);
        assert_eq!(s.hand_over(&mine, "Alex", Some("Sam"), day(0)), 2);
        assert_eq!(s.task(bins).unwrap().assignees(), ["Sam"]);
        assert_eq!(s.task(shared).unwrap().assignees(), ["Sam"], "once");
        assert!(s.chores_before("Alex", day(7)).is_empty());
    }

    #[test]
    fn deleted_chores_still_count() {
        let (mut s, list, bins) = home();
        s.set_done(bins, true, now());
        let week = |s: &Store| {
            let (from, to) = Period::ThisWeek.range(day(0));
            s.done_between(&[list], from.and_time(NaiveTime::MIN), to.and_time(NaiveTime::MIN))
        };
        assert_eq!(week(&s), [("Alex".to_string(), 1)]);
        let (_, t) = s.remove_task(bins).unwrap();
        s.keep_count(&t, false, day(0));
        assert_eq!(week(&s), [("Alex".to_string(), 1)]);
        s.keep_count(&t, true, day(0));
        assert!(week(&s).is_empty());
        assert!(s.lists.iter().all(|l| l.kept.is_empty()));
        // Long ago: not kept.
        s.keep_count(&t, false, day(KEPT_DAYS));
        assert!(s.lists.iter().all(|l| l.kept.is_empty()));
    }

    #[test]
    fn periods() {
        let d = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = d(2027, 1, 2);
        assert_eq!(Period::ThisWeek.range(today), (d(2026, 12, 28), d(2027, 1, 4)));
        assert_eq!(Period::LastWeek.range(today), (d(2026, 12, 21), d(2026, 12, 28)));
        assert_eq!(Period::ThisMonth.range(today), (d(2027, 1, 1), d(2027, 2, 1)));
        assert_eq!(Period::LastMonth.range(today), (d(2026, 12, 1), d(2027, 1, 1)));
        assert_eq!(Period::LastMonth.range(d(2027, 3, 31)), (d(2027, 2, 1), d(2027, 3, 1)));
    }
}
