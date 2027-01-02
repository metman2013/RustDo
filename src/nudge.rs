//! Nudges: "Sam gave you: Bins · tomorrow", and the morning summary.
//!
//! Whoever gives a chore to someone notes it on the task ([`Given`]), so the other person's
//! devices know it's new for them, and from whom: never for something you did yourself, and
//! not for a repeat that stays with the same person.
//!
//! While RustDo is open it sees them arrive. While it's closed the background helper
//! (Windows, Linux) or a job Android runs about every 15 minutes asks for the changes to the
//! shared lists and works out what they would change, without saving anything: RustDo itself
//! takes them in when it's opened. What was shown is kept in a small file next to the tasks,
//! so nothing is shown twice on a device.

use crate::i18n::{self, tr, trf};
use crate::model::{relative_date, Given, Store};
use chrono::{NaiveDate, NaiveDateTime};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Older than this, it's no news.
const FRESH_DAYS: i64 = 3;
/// More than this at once are shown as one.
const MOST: usize = 3;
/// How many shown ones are remembered.
const KEPT: usize = 300;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Nudge {
    pub key: String,
    pub title: String,
    pub body: String,
}

/// Who each open task is for (its subtasks' people too).
pub type People = HashMap<Uuid, Vec<String>>;

fn people_of(t: &crate::model::Task) -> Vec<String> {
    let steps = t.steps.iter().filter(|s| !s.done).flat_map(|s| s.assignees());
    let mut out: Vec<String> = t.assignees().into_iter().chain(steps).map(|n| n.trim().to_lowercase()).collect();
    out.sort();
    out.dedup();
    out
}

pub fn people(store: &Store) -> People {
    store.tasks.iter().filter(|t| !t.done).map(|t| (t.id, people_of(t))).filter(|(_, p)| !p.is_empty()).collect()
}

/// Notes who gave away what changed hands on this device since `known` (which is brought up
/// to date). A repeat's next one has its own note already.
pub fn note_given(store: &mut Store, known: &mut People, now: NaiveDateTime) {
    let me = store.settings.my_name.trim().to_string();
    for t in store.tasks.iter_mut().filter(|t| !t.done) {
        let people = people_of(t);
        let before = known.get(&t.id);
        if before.is_none() && t.given.as_ref().is_some_and(|g| g.turn || g.again) {
            continue;
        }
        if people.iter().any(|p| !before.is_some_and(|b| b.contains(p))) {
            t.given = Some(Given { by: me.clone(), at: now, turn: false, again: false });
        }
    }
    *known = self::people(store);
}

/// What's newly yours in `store`, compared with who had what `before`.
pub fn new_for_me(before: &People, store: &Store, now: NaiveDateTime) -> Vec<Nudge> {
    let me = store.settings.my_name.trim().to_lowercase();
    if me.is_empty() || !store.settings.nudges {
        return Vec::new();
    }
    store
        .tasks
        .iter()
        .filter(|t| !t.done && !before.get(&t.id).is_some_and(|p| p.contains(&me)) && people_of(t).contains(&me))
        .filter_map(|t| {
            let g = t.given.as_ref()?;
            if g.again || g.by.trim().to_lowercase() == me || (now - g.at).num_days() >= FRESH_DAYS {
                return None;
            }
            let task = [("name", &g.by as &dyn std::fmt::Display), ("task", &t.title)];
            let title = match (g.turn, g.by.trim().is_empty()) {
                (true, _) => trf("Your turn: {task}", &task[1..]),
                (false, true) => trf("New for you: {task}", &task[1..]),
                (false, false) => trf("{name} gave you: {task}", &task),
            };
            let list = store.lists.iter().find(|l| l.id == t.list_id).map(|l| l.name.clone()).unwrap_or_default();
            let body = match t.planned_date() {
                Some(d) => format!("{list} · {}", relative_date(d, now.date())),
                None => list,
            };
            Some(Nudge { key: format!("{}@{}", t.id, g.at), title, body })
        })
        .collect()
}

/// The morning summary for `today`: what's yours or anyone's and due, or in My Day.
pub fn morning(store: &Store, today: NaiveDate) -> Option<Nudge> {
    let me = store.settings.my_name.trim();
    let due: Vec<&str> = store
        .tasks
        .iter()
        .filter(|t| !t.done && (t.my_day == Some(today) || t.planned_date().is_some_and(|d| d <= today)))
        .filter(|t| t.assignees().is_empty() || t.is_for(me) || t.steps.iter().any(|s| !s.done && s.is_for(me)))
        .map(|t| t.title.as_str())
        .collect();
    (!due.is_empty()).then(|| Nudge {
        key: format!("morning@{today}"),
        title: i18n::plural(due.len(), "{n} thing to do today", "{n} things to do today"),
        body: titles(&due),
    })
}

/// Whether the morning summary is due: from its time on, for two hours.
pub fn is_morning(store: &Store, now: NaiveDateTime) -> bool {
    store.settings.morning.is_some_and(|at| {
        let passed = now - now.date().and_time(at);
        passed >= chrono::Duration::zero() && passed < chrono::Duration::hours(2)
    })
}

fn titles(all: &[&str]) -> String {
    let mut out = all.iter().take(5).copied().collect::<Vec<_>>().join(", ");
    if all.len() > 5 {
        out += " …";
    }
    out
}

/// Several at once become one.
fn together(list: Vec<Nudge>, tasks: &Store) -> Vec<Nudge> {
    if list.len() <= MOST {
        return list;
    }
    let ids: HashSet<&str> = list.iter().filter_map(|n| n.key.split('@').next()).collect();
    let names: Vec<&str> = tasks.tasks.iter().filter(|t| ids.contains(t.id.to_string().as_str())).map(|t| t.title.as_str()).collect();
    vec![Nudge { key: list[0].key.clone(), title: i18n::plural(list.len(), "{n} new one for you", "{n} new ones for you"), body: titles(&names) }]
}

/// Which nudges this device showed already.
#[derive(Debug, Default)]
pub struct Seen {
    keys: Vec<String>,
    /// Where they're kept (the web app has its own storage).
    #[cfg(not(target_arch = "wasm32"))]
    place: Option<std::path::PathBuf>,
}

impl Seen {
    /// Read from next to the tasks file.
    pub fn load(tasks: &std::path::Path) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = tasks;
        let mut me = Self {
            #[cfg(not(target_arch = "wasm32"))]
            place: Some(tasks.with_file_name("nudged.json")),
            ..Self::default()
        };
        me.read();
        me
    }

    fn read(&mut self) {
        #[cfg(target_arch = "wasm32")]
        let text = web_sys::window().and_then(|w| w.local_storage().ok()?).and_then(|s| s.get_item("rustdo.nudged").ok()?);
        #[cfg(not(target_arch = "wasm32"))]
        let text = self.place.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
        if let Some(keys) = text.and_then(|t| serde_json::from_str(&t).ok()) {
            self.keys = keys;
        }
    }

    /// Those not shown yet, which now count as shown.
    pub fn fresh(&mut self, store: &Store, mut list: Vec<Nudge>) -> Vec<Nudge> {
        if list.is_empty() {
            return list;
        }
        self.read(); // the background helper may have shown some
        list.retain(|n| !self.keys.contains(&n.key));
        if list.is_empty() {
            return list;
        }
        self.keys.extend(list.iter().map(|n| n.key.clone()));
        let old = self.keys.len().saturating_sub(KEPT);
        self.keys.drain(..old);
        let text = serde_json::to_string(&self.keys).unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok()?) {
            let _ = s.set_item("rustdo.nudged", &text);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = &self.place {
            let _ = std::fs::write(p, text);
        }
        together(list, store)
    }
}

/// Whether there's anything to ask for while RustDo is closed.
pub fn worth_looking(store: &Store) -> bool {
    store.settings.nudges && !store.settings.my_name.trim().is_empty() && store.shares.iter().any(|s| s.rev > 0)
}

/// `store` as it would be after the shared lists' latest changes. Nothing is sent or saved.
/// Waits for the answers, `wait` at most.
#[cfg(not(target_arch = "wasm32"))]
pub fn look(store: &Store, wait: std::time::Duration) -> Store {
    use crate::sync::{self, Done, Job};
    let mut after = store.clone();
    let now = chrono::Utc::now().timestamp_millis();
    let jobs: Vec<Job> = store
        .shares
        .iter()
        .filter(|s| s.rev > 0)
        .map(|s| {
            let mut out = sync::outgoing(store, s, now);
            out.request.changes.clear();
            out.sent.clear();
            Job::Sync { hub: s.hub.clone(), out }
        })
        .collect();
    let Ok(answers) = sync::run(jobs, eframe::egui::Context::default()).recv_timeout(wait) else { return after };
    for done in answers {
        let Done::Synced(out, Ok(resp)) = done else { continue };
        let Some(mut share) = store.shares.iter().find(|s| s.list_id == out.list_id).cloned() else { continue };
        if resp.list_id == out.list_id {
            sync::apply(&mut after, &mut share, &out, &resp);
        }
    }
    after
}

/// One look while RustDo is closed: what to show now.
#[cfg(not(target_arch = "wasm32"))]
pub fn closed(tasks: &std::path::Path, store: &Store, lists: bool, summary: bool, wait: std::time::Duration) -> Vec<Nudge> {
    let now = chrono::Local::now().naive_local();
    let lists = lists && worth_looking(store);
    let after = if lists { look(store, wait) } else { store.clone() };
    let mut found = if lists { new_for_me(&people(store), &after, now) } else { Vec::new() };
    let mut seen = Seen::load(tasks);
    found = seen.fresh(&after, found);
    if summary {
        found.extend(seen.fresh(&after, morning(&after, now.date()).into_iter().collect()));
    }
    found
}

/// Windows and Linux: the background helper's part, on its own thread. Looks every 15
/// minutes while RustDo's window is closed (open, RustDo sees everything itself).
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn helper_loop() {
    use std::time::{Duration, Instant};
    const EVERY: Duration = Duration::from_secs(15 * 60);
    let path = crate::storage::data_path();
    let mut looked: Option<Instant> = None;
    loop {
        std::thread::sleep(Duration::from_secs(20));
        if crate::companion::app_is_open() {
            looked = None;
            continue;
        }
        let Some(store) = std::fs::read(&path).ok().and_then(|b| crate::storage::parse_backup(&b).ok()) else { continue };
        let lists = looked.is_none_or(|t| t.elapsed() >= EVERY);
        let summary = is_morning(&store, chrono::Local::now().naive_local());
        if !lists && !summary {
            continue;
        }
        if lists {
            looked = Some(Instant::now());
        }
        for n in closed(&path, &store, lists, summary, Duration::from_secs(20)) {
            crate::notify::show(&n.title, &n.body);
        }
    }
}

/// Android: called by Nudges.java (RustDo's window may never have been open in this process,
/// so nothing here may need it). Gives back what to show, as JSON.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_io_github_metman2013_rustdo_Nudges_look<'a>(
    mut env: jni::JNIEnv<'a>,
    _class: jni::objects::JClass<'a>,
    tasks: jni::objects::JString<'a>,
    locale: jni::objects::JString<'a>,
    lists: jni::sys::jboolean,
    summary: jni::sys::jboolean,
) -> jni::sys::jstring {
    let text = |env: &mut jni::JNIEnv, s: &jni::objects::JString| env.get_string(s).map(String::from).unwrap_or_default();
    let (tasks, locale) = (std::path::PathBuf::from(text(&mut env, &tasks)), text(&mut env, &locale));
    let found = std::panic::catch_unwind(|| {
        let store = std::fs::read(&tasks).ok().and_then(|b| crate::storage::parse_backup(&b).ok())?;
        i18n::set_with(store.settings.language, Some(&locale));
        Some(closed(&tasks, &store, lists != 0, summary != 0, std::time::Duration::from_secs(8)))
    });
    let json = serde_json::to_string(&found.ok().flatten().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// The label of a nudge for the app's own message line.
pub fn line(n: &Nudge) -> String {
    format!("{} ({})", n.title, n.body)
}

/// The times to choose from for the morning summary.
pub fn morning_times() -> Vec<chrono::NaiveTime> {
    (10..=22).filter_map(|half| chrono::NaiveTime::from_hms_opt(half / 2, half % 2 * 30, 0)).collect()
}

/// What the switch in Settings says below it.
pub fn note() -> &'static str {
    if cfg!(target_os = "android") {
        tr("When RustDo is closed, your phone checks about every 15 minutes.")
    } else if cfg!(target_arch = "wasm32") {
        tr("Shown while this app is open (browsers can't notify a closed web page).")
    } else {
        tr("When RustDo is closed, its background helper checks every 15 minutes.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Recurrence, View};

    fn at(day: u32, h: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2027, 1, day).unwrap().and_hms_opt(h, 0, 0).unwrap()
    }

    /// Alex's and Sam's copies of one chores list.
    fn two() -> (Store, Store, Uuid) {
        let mut alex = Store::new();
        let list = alex.add_list("House").unwrap();
        alex.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        alex.settings.my_name = "Alex".into();
        let mut sam = alex.clone();
        sam.settings.my_name = "sam".into();
        (alex, sam, list)
    }

    #[test]
    fn only_what_someone_else_gave_you() {
        let (mut alex, mut sam, list) = two();
        let mut known = people(&alex);
        let bins = alex.add_task("Bins", View::List(list), at(4, 9)).unwrap();
        alex.task_mut(bins).unwrap().set_assignees(&["Sam"]);
        alex.task_mut(bins).unwrap().due = Some(at(5, 0).date());
        let own = alex.add_task("Dishes", View::List(list), at(4, 9)).unwrap();
        alex.task_mut(own).unwrap().set_assignees(&["Alex"]);
        alex.add_task("Anyone's", View::List(list), at(4, 9)).unwrap();
        note_given(&mut alex, &mut known, at(4, 9));
        assert_eq!(new_for_me(&People::new(), &alex, at(4, 9)), [], "nothing of your own");

        let before = people(&sam);
        sam.tasks = alex.tasks.clone();
        let n = new_for_me(&before, &sam, at(4, 10));
        assert_eq!(n.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["Alex gave you: Bins"]);
        assert_eq!(n[0].body, "House · Tomorrow");
        assert_eq!(new_for_me(&people(&sam), &sam, at(4, 10)), [], "already yours");
        assert_eq!(new_for_me(&before, &sam, at(9, 10)), [], "old news");

        // A later change that leaves the people alone doesn't make it new again.
        let first = alex.task(bins).unwrap().given.clone();
        alex.task_mut(bins).unwrap().title = "Bins out".into();
        note_given(&mut alex, &mut known, at(4, 12));
        assert_eq!(alex.task(bins).unwrap().given, first);

        sam.settings.nudges = false;
        assert_eq!(new_for_me(&before, &sam, at(4, 10)), [], "switched off");
    }

    #[test]
    fn turns_are_news_and_the_same_persons_repeat_is_not() {
        let (mut alex, mut sam, list) = two();
        for (title, turns, who) in [("Bins", true, "Alex"), ("Plants", false, "Sam")] {
            let id = alex.add_task(title, View::List(list), at(4, 8)).unwrap();
            let t = alex.task_mut(id).unwrap();
            t.set_assignees(&[who]);
            t.take_turns = turns;
            t.recurrence = Recurrence::Weekly;
            t.due = Some(at(4, 0).date());
        }
        let mut known = people(&alex);
        sam.tasks = alex.tasks.clone();
        let before = people(&sam);
        for id in alex.tasks.iter().map(|t| t.id).collect::<Vec<_>>() {
            alex.set_done(id, true, at(4, 9));
        }
        note_given(&mut alex, &mut known, at(4, 9));
        sam.tasks = alex.tasks.clone();
        let titles: Vec<String> = new_for_me(&before, &sam, at(4, 10)).into_iter().map(|n| n.title).collect();
        assert_eq!(titles, ["Your turn: Bins"]);
    }

    #[test]
    fn many_are_one_and_none_comes_twice() {
        let (mut alex, mut sam, list) = two();
        let mut known = people(&alex);
        for i in 0..5 {
            let id = alex.add_task(&format!("Chore {i}"), View::List(list), at(4, 9)).unwrap();
            alex.task_mut(id).unwrap().set_assignees(&["Sam"]);
        }
        note_given(&mut alex, &mut known, at(4, 9));
        sam.tasks = alex.tasks;
        let dir = std::env::temp_dir().join(format!("rustdo-nudge-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let found = new_for_me(&People::new(), &sam, at(4, 9));
        let shown = Seen::load(&dir.join("tasks.json")).fresh(&sam, found.clone());
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].title, "5 new ones for you");
        assert!(Seen::load(&dir.join("tasks.json")).fresh(&sam, found).is_empty(), "remembered on disk");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_morning_summary() {
        let (mut alex, _, list) = two();
        assert!(!is_morning(&alex, at(4, 8)), "off unless chosen");
        alex.settings.morning = chrono::NaiveTime::from_hms_opt(7, 30, 0);
        assert!(is_morning(&alex, at(4, 8)) && !is_morning(&alex, at(4, 7)) && !is_morning(&alex, at(4, 10)));
        assert_eq!(morning(&alex, at(4, 0).date()), None, "nothing to do: no message");
        for (title, who, due) in [("Bins", "Alex", 4), ("Plants", "Sam", 4), ("Late", "", 2), ("Later", "Alex", 6)] {
            let id = alex.add_task(title, View::List(list), at(1, 8)).unwrap();
            alex.task_mut(id).unwrap().set_assignees(&[who]);
            alex.task_mut(id).unwrap().due = Some(at(due, 0).date());
        }
        let n = morning(&alex, at(4, 0).date()).unwrap();
        assert_eq!(n.title, "2 things to do today");
        assert!(n.body.contains("Bins") && n.body.contains("Late") && !n.body.contains("Plants"));
    }
}
