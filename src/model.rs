//! Core data model and business rules. No UI code lives here so it can be unit-tested.

use crate::i18n::{plural, tr, trf};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Timelike, Weekday};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Recurrence {
    #[default]
    Never,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    Yearly,
}

impl Recurrence {
    pub const ALL: [Recurrence; 6] = [
        Self::Never,
        Self::Daily,
        Self::Weekdays,
        Self::Weekly,
        Self::Monthly,
        Self::Yearly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Never => tr("Doesn't repeat"),
            Self::Daily => tr("Daily"),
            Self::Weekdays => tr("Weekdays"),
            Self::Weekly => tr("Weekly"),
            Self::Monthly => tr("Monthly"),
            Self::Yearly => tr("Yearly"),
        }
    }

    /// The next occurrence strictly after `from`, every `every` days, weeks, months or
    /// years (1 = each one). Weekdays ignores `every`.
    pub fn next_after_every(self, from: NaiveDate, every: u32) -> Option<NaiveDate> {
        let n = every.max(1);
        match self {
            Self::Daily => from.checked_add_signed(Duration::days(n as i64)),
            Self::Weekly => from.checked_add_signed(Duration::weeks(n as i64)),
            Self::Monthly => from.checked_add_months(Months::new(n)),
            Self::Yearly => from.checked_add_months(Months::new(n.saturating_mul(12))),
            Self::Never | Self::Weekdays => self.next_after(from),
        }
    }

    /// Weekly on chosen days (`days`: bit 0 = Monday … bit 6 = Sunday), every `every` weeks:
    /// the next chosen day strictly after `from`, in `from`'s week or a week `every` weeks on.
    pub fn next_on_days(from: NaiveDate, every: u32, days: u8) -> Option<NaiveDate> {
        let days = days & 0x7f;
        if days == 0 {
            return Self::Weekly.next_after_every(from, every);
        }
        let every = every.max(1) as i64;
        let monday = |d: NaiveDate| d - Duration::days(d.weekday().num_days_from_monday() as i64);
        let week0 = monday(from);
        (1..=7 * every + 7).map(|i| from + Duration::days(i)).find(|d| {
            let on = days & (1 << d.weekday().num_days_from_monday()) != 0;
            on && ((monday(*d) - week0).num_days() / 7) % every == 0
        })
    }

    /// Whether "every N" applies (not to Doesn't repeat or Weekdays).
    pub fn has_interval(self) -> bool {
        matches!(self, Self::Daily | Self::Weekly | Self::Monthly | Self::Yearly)
    }

    /// "Every 2 weeks", or the plain label when it's every one.
    pub fn label_every(self, every: u32) -> String {
        if every <= 1 || !self.has_interval() {
            return self.label().to_string();
        }
        let n = every as usize;
        match self {
            Self::Daily => plural(n, "Every day", "Every {n} days"),
            Self::Weekly => plural(n, "Every week", "Every {n} weeks"),
            Self::Monthly => plural(n, "Every month", "Every {n} months"),
            Self::Yearly => plural(n, "Every year", "Every {n} years"),
            _ => self.label().to_string(),
        }
    }

    /// The next occurrence strictly after `from`.
    pub fn next_after(self, from: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Never => None,
            Self::Daily => Some(from + Duration::days(1)),
            Self::Weekdays => {
                let mut d = from + Duration::days(1);
                while matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
                    d += Duration::days(1);
                }
                Some(d)
            }
            Self::Weekly => Some(from + Duration::weeks(1)),
            // chrono clamps to the last valid day (Jan 31 -> Feb 28/29).
            Self::Monthly => from.checked_add_months(Months::new(1)),
            Self::Yearly => from.checked_add_months(Months::new(12)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortMode {
    #[default]
    Created,
    DueDate,
    Alphabetical,
    Importance,
    /// Your own order: drag tasks (or Move up / down) to arrange them.
    Manual,
}

impl SortMode {
    pub const ALL: [SortMode; 5] = [
        Self::Manual,
        Self::Created,
        Self::DueDate,
        Self::Alphabetical,
        Self::Importance,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Created => tr("Newest first"),
            Self::DueDate => tr("Due date"),
            Self::Alphabetical => tr("Alphabetical"),
            Self::Importance => tr("Importance"),
            Self::Manual => tr("My order"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

fn yes() -> bool {
    true
}

fn full_size() -> f32 {
    1.0
}

fn is_full_size(v: &f32) -> bool {
    *v == 1.0
}

fn default_dim() -> f32 {
    0.45
}

fn is_no_background(b: &crate::backgrounds::Background) -> bool {
    *b == crate::backgrounds::Background::None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub sort: SortMode,
    #[serde(default)]
    pub theme: ThemeChoice,
    /// Look for a newer release on GitHub at most once a day (desktop and Android).
    #[serde(default = "yes")]
    pub check_updates: bool,
    #[serde(default)]
    pub last_update_check: Option<NaiveDateTime>,
    /// Windows: check on every launch and install a newer version straight away.
    #[serde(default = "yes")]
    pub auto_update: bool,
    /// System notifications for reminders (Windows: even when RustDo is closed).
    #[serde(default = "yes")]
    pub notifications: bool,
    /// Desktop: an extra folder (e.g. in OneDrive) that also receives the daily backups.
    #[serde(default)]
    pub backup_dir: Option<String>,
    /// When the user last exported a backup by hand (the web app reminds after 30 days).
    #[serde(default)]
    pub last_export: Option<NaiveDateTime>,
    /// Desktop: the folder the last manual export was saved to (the next export starts there).
    #[serde(default)]
    pub last_export_dir: Option<String>,
    /// Android: round the display scale to a whole number so text is drawn on exact
    /// pixels. Phones with a fractional density (e.g. 2.625x) otherwise get uneven,
    /// slightly blurry letters.
    #[serde(default = "yes")]
    pub crisp_text: bool,
    /// Accessibility: how big everything is drawn, 1.0 to 2.0 (100% to 200%).
    #[serde(default = "full_size", skip_serializing_if = "is_full_size")]
    pub text_scale: f32,
    /// Web app: speak the control that has focus (egui's screen reader, in the browser's voice).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read_aloud: bool,
    /// Show and enter times on a 24-hour clock (21:30) instead of 12-hour with AM/PM (9:30 PM).
    #[serde(default)]
    pub clock_24h: bool,
    /// Above a chores list: how many chores each person did this week.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub show_done_count: bool,
    /// Tell you when someone gives you something in a shared list.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub nudges: bool,
    /// When the morning summary comes (`None`: it doesn't). This device's own choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub morning: Option<chrono::NaiveTime>,
    /// The newest version whose "What's new" the user has seen (shown once after updates).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_version: Option<String>,
    /// Desktop: keep sticky notes (and, on Windows, reminders) running in the background
    /// companion, with a tray icon, after the main window closes.
    #[serde(default = "yes")]
    pub companion: bool,
    /// Desktop: start the companion when the user signs in.
    #[serde(default = "yes")]
    pub companion_autostart: bool,
    /// Windows: keep showing reminders after RustDo is closed (the background helper runs
    /// for them, with its tray icon).
    #[serde(default = "yes")]
    pub background_reminders: bool,
    /// The "RustDo keeps running in the tray" message was shown when closing the window.
    #[serde(default)]
    pub close_hint_seen: bool,
    /// Web app: the "RustDo is also an app" banner was closed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub apps_banner_closed: bool,
    /// 0.5.4–0.5.5, desktop: sticky notes were on a wall in the RustDo window rather than
    /// desktop windows. Only read once, when the notes move to the wall for good.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub notes_wall: bool,
    /// Windows: the version an automatic update last tried to install. If RustDo starts
    /// again still older than that, the update didn't finish, so don't retry it on its own
    /// (that would close RustDo at every start); offer "Update & restart" instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_attempt: Option<String>,
    /// Settings › Language.
    #[serde(default)]
    pub language: crate::i18n::Language,
    /// The background behind the tasks (Settings › Appearance).
    #[serde(default, skip_serializing_if = "is_no_background")]
    pub background: crate::backgrounds::Background,
    /// How much the background is toned down behind the tasks (0 = not at all, 0.9 = a lot).
    #[serde(default = "default_dim")]
    pub background_dim: f32,
    /// Lists with their own background (else they use [`Settings::background`]).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub list_backgrounds: std::collections::BTreeMap<Uuid, crate::backgrounds::Background>,
    /// The RustDo Hub used for family sharing, e.g. `http://192.168.1.20:7979`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<String>,
    /// Your name in chores lists ("who does it", "done by").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub my_name: String,
    /// Chores lists: only the chores for this day are shown. This device's own choice (not
    /// synced), so one person can keep to today while another sees everything.
    #[serde(default, skip_serializing_if = "ChoreDay::is_any")]
    pub chore_day: ChoreDay,
    /// Chores lists: a repeating chore shows up this many days before it's due (`None`:
    /// always). A chore's own `show_before` goes first. This device's own choice too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chores_ahead: Option<u32>,
    /// Lists saved as templates (`None`: never any, so devices without them agree with
    /// versions from before 0.7.16).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub templates: Option<Vec<crate::templates::Template>>,
}

/// `Task::show_before` for a chore that always shows, whatever the setting.
pub const ALWAYS_SHOWN: u32 = 36500;

/// How long before its due date a repeating chore shows up, to pick from.
pub const SHOW_BEFORE: [u32; 8] = [0, 1, 2, 3, 5, 7, 14, 30];

pub fn show_before_label(days: Option<u32>) -> String {
    match days {
        None | Some(ALWAYS_SHOWN..) => tr("Always").into(),
        Some(0) => tr("On the day").into(),
        Some(n) => crate::i18n::plural(n as usize, "{n} day before", "{n} days before"),
    }
}

/// Which day's chores a chores list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChoreDay {
    #[default]
    Any,
    /// Due today or overdue, or in My Day.
    Today,
    Tomorrow,
    /// The next such day from today (0 = Monday).
    Weekday(u8),
    /// The next seven days, and overdue.
    Week,
    NoDate,
}

impl ChoreDay {
    pub fn is_any(&self) -> bool {
        *self == Self::Any
    }

    /// What there is to pick from: the days of the coming week by name.
    pub fn choices(today: NaiveDate) -> Vec<Self> {
        let mut out = vec![Self::Any, Self::Today, Self::Tomorrow, Self::Week, Self::NoDate];
        out.extend((2..7).map(|n| Self::Weekday((today + Duration::days(n)).weekday().num_days_from_monday() as u8)));
        out
    }

    /// The day meant, if it's a single one.
    fn date(self, today: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Today => Some(today),
            Self::Tomorrow => Some(today + Duration::days(1)),
            Self::Weekday(day) => {
                let ahead = (7 + (day % 7) as i64 - today.weekday().num_days_from_monday() as i64) % 7;
                Some(today + Duration::days(ahead))
            }
            Self::Any | Self::Week | Self::NoDate => None,
        }
    }

    pub fn label(self, today: NaiveDate) -> String {
        match self {
            Self::Any => tr("Any day").into(),
            Self::Today => tr("Today").into(),
            Self::Tomorrow => tr("Tomorrow").into(),
            Self::Weekday(_) => self.date(today).map(crate::i18n::weekday).unwrap_or_default(),
            Self::Week => tr("Next 7 days").into(),
            Self::NoDate => tr("No date").into(),
        }
    }

    pub fn shows(self, task: &Task, today: NaiveDate) -> bool {
        let date = task.planned_date();
        match self {
            Self::Any => true,
            Self::NoDate => date.is_none(),
            Self::Week => task.in_my_day(today) || date.is_some_and(|d| d < today + Duration::days(7)),
            _ => {
                let Some(day) = self.date(today) else { return true };
                // Overdue chores are today's to do.
                date == Some(day) || (day == today && (task.in_my_day(today) || date.is_some_and(|d| d < today)))
            }
        }
    }

    /// The due date a chore added here gets, so that it shows.
    pub fn due_for_new(self, today: NaiveDate) -> Option<NaiveDate> {
        if self == Self::Week { Some(today) } else { self.date(today) }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sort: SortMode::default(),
            theme: ThemeChoice::default(),
            check_updates: true,
            last_update_check: None,
            auto_update: true,
            notifications: true,
            backup_dir: None,
            last_export: None,
            last_export_dir: None,
            crisp_text: true,
            text_scale: 1.0,
            read_aloud: false,
            clock_24h: false,
            show_done_count: true,
            nudges: true,
            morning: None,
            last_seen_version: None,
            update_attempt: None,
            companion: true,
            companion_autostart: true,
            background_reminders: true,
            close_hint_seen: false,
            apps_banner_closed: false,
            notes_wall: false,
            language: crate::i18n::Language::Automatic,
            background: crate::backgrounds::Background::None,
            background_dim: default_dim(),
            list_backgrounds: std::collections::BTreeMap::new(),
            hub: None,
            my_name: String::new(),
            chore_day: ChoreDay::Any,
            chores_ahead: None,
            templates: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub done: bool,
    /// Chores: who does this part. With several people, the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// Chores: the others who do this part too.
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "also_assigned")]
    pub also: Vec<String>,
    /// Chores: who ticked it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_by: Option<String>,
    /// Chores: the others credited with it (a part several people share).
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "done_by_also")]
    pub done_also: Vec<String>,
    /// Chores: when it was ticked off (for the week's count).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_at: Option<NaiveDateTime>,
    /// Chores: stays with the same person when the chore takes turns (it doesn't move on).
    #[serde(default, skip_serializing_if = "std::ops::Not::not", rename = "keeps_person")]
    pub stays: bool,
    /// Fields from a newer RustDo, kept as they are.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Step {
    /// Chores: everyone on this part, each name once.
    pub fn assignees(&self) -> Vec<&str> {
        names_of(&self.assignee, &self.also)
    }

    pub fn is_for(&self, name: &str) -> bool {
        self.assignees().iter().any(|a| a.eq_ignore_ascii_case(name.trim()))
    }

    pub fn set_assignees<S: AsRef<str>>(&mut self, names: &[S]) {
        set_names(&mut self.assignee, &mut self.also, names);
    }

    pub fn toggle_assignee(&mut self, name: &str) {
        toggle_name(&mut self.assignee, &mut self.also, name);
    }

    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            done: false,
            assignee: None,
            also: Vec::new(),
            done_by: None,
            done_also: Vec::new(),
            done_at: None,
            stays: false,
            extra: serde_json::Map::new(),
        }
    }

    /// Ticks it off or back on; on a chores list (`who` = your name, maybe empty) it notes
    /// who gets the credit (the people it's for, else you) and when.
    pub fn set_done(&mut self, done: bool, chores: Option<&str>, now: NaiveDateTime) {
        self.done = done;
        if let Some(me) = chores {
            let credit = if done { credit_for(&self.assignees(), me) } else { Vec::new() };
            set_names(&mut self.done_by, &mut self.done_also, &credit);
            self.done_at = done.then_some(now);
        }
    }

    /// Chores: everyone credited with it.
    pub fn done_by_all(&self) -> Vec<&str> {
        names_of(&self.done_by, &self.done_also)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskList {
    pub id: Uuid,
    pub name: String,
    /// A chores list: tasks say who does them and when they were last done, can take
    /// turns between people, and repeat counting from when they're done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chores: bool,
    /// A shopping list: items with a quantity, by aisle, ticked into the basket (see
    /// [`crate::shopping`]). Not together with `chores`, which wins.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shopping: bool,
    /// Shopping: what was bought before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bought: Vec<crate::shopping::Bought>,
    /// Shopping: items put in another aisle than the guessed one (name → aisle).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub aisles: std::collections::BTreeMap<String, String>,
    /// Chores: who's away, and the day they're back (see [`crate::fair`]).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub away: std::collections::BTreeMap<String, NaiveDate>,
    /// Chores: what deleted ones counted for, by day and person.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub kept: crate::fair::Kept,
    /// Fields from a newer RustDo, kept and synced as they are.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TaskList {
    pub fn new(id: Uuid, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            chores: false,
            shopping: false,
            bought: Vec::new(),
            aisles: Default::default(),
            away: Default::default(),
            kept: Default::default(),
            extra: serde_json::Map::new(),
        }
    }

    pub fn is_shopping(&self) -> bool {
        self.shopping && !self.chores
    }

    /// What others see of it (its id and place in the menu aside). Only what's set, so a
    /// plain list's data (and its fingerprint) is the same in every version.
    pub fn shared_data(&self) -> serde_json::Value {
        let mut v = serde_json::Map::from_iter(self.extra.clone());
        v.insert("name".into(), self.name.clone().into());
        if self.chores {
            v.insert("chores".into(), true.into());
        }
        if self.shopping {
            v.insert("shopping".into(), true.into());
        }
        if !self.bought.is_empty() {
            v.insert("bought".into(), serde_json::to_value(&self.bought).unwrap_or_default());
        }
        if !self.aisles.is_empty() {
            v.insert("aisles".into(), serde_json::to_value(&self.aisles).unwrap_or_default());
        }
        if !self.away.is_empty() {
            v.insert("away".into(), serde_json::to_value(&self.away).unwrap_or_default());
        }
        if !self.kept.is_empty() {
            v.insert("kept".into(), serde_json::to_value(&self.kept).unwrap_or_default());
        }
        v.into()
    }

    /// Takes over another device's copy of [`Self::shared_data`]. Returns whether anything
    /// changed.
    pub fn take_shared_data(&mut self, data: &serde_json::Value) -> bool {
        let before = self.clone();
        if let Some(name) = data.get("name").and_then(|n| n.as_str()) {
            self.name = name.to_string();
        }
        self.chores = data.get("chores").and_then(|c| c.as_bool()).unwrap_or(false);
        self.shopping = data.get("shopping").and_then(|c| c.as_bool()).unwrap_or(false);
        self.bought = data.get("bought").and_then(|b| serde_json::from_value(b.clone()).ok()).unwrap_or_default();
        self.aisles = data.get("aisles").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
        self.away = data.get("away").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
        self.kept = data.get("kept").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
        self.extra = data.as_object().cloned().unwrap_or_default();
        // `pos`: its place in the menu, in an account's lists.
        for known in ["id", "name", "chores", "shopping", "bought", "aisles", "away", "kept", "pos"] {
            self.extra.remove(known);
        }
        self.extra.retain(|_, v| !v.is_null());
        *self != before
    }
}

/// A task changed hands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Given {
    /// Your name, on the device where it happened ("" without one).
    pub by: String,
    pub at: NaiveDateTime,
    /// Take turns passed it on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub turn: bool,
    /// The next time of a repeat that stays with the same people.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub list_id: Uuid,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub important: bool,
    /// The day this task was added to "My Day". My Day resets automatically each day.
    #[serde(default)]
    pub my_day: Option<NaiveDate>,
    #[serde(default)]
    pub due: Option<NaiveDate>,
    #[serde(default)]
    pub reminder: Option<NaiveDateTime>,
    #[serde(default)]
    pub reminder_fired: bool,
    #[serde(default)]
    pub recurrence: Recurrence,
    #[serde(default)]
    pub steps: Vec<Step>,
    pub created: NaiveDateTime,
    #[serde(default)]
    pub completed_at: Option<NaiveDateTime>,
    /// Where an imported task came from (e.g. `mstodo:<graph id>`), so re-importing
    /// the same export doesn't create duplicates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// Repeats every this many days / weeks / months / years (with `recurrence`); 1 is
    /// each one. A separate number, so older RustDo versions still read the task (as
    /// plain weekly, monthly, …) instead of failing on a new kind of repeat.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub repeat_every: u32,
    /// Weekly on these days only (bit 0 = Monday … bit 6 = Sunday; 0 = the same day each
    /// time). Older versions keep it as it is and repeat it plain weekly.
    #[serde(default, skip_serializing_if = "no_days")]
    pub repeat_days: u8,
    /// Place in "My order" (smaller first; 0 = not placed yet, shown first, newest first).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub position: i64,
    /// Chores: who does it (a name as people typed it). With several people, the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// Chores: the others who do it too (a shared chore). Older RustDo versions keep this
    /// as it is and show only `assignee`.
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "also_assigned")]
    pub also: Vec<String>,
    /// Chores: who ticked it off (gets the credit). With several people, the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_by: Option<String>,
    /// Chores: the others credited with it (a shared chore).
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "done_by_also")]
    pub done_also: Vec<String>,
    /// Chores: once done, the next time goes to the next person.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub take_turns: bool,
    /// Who gave it to the people who have it now, and when (see nudge.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<Given>,
    /// Repeats count from the day it was done, not from its due date.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat_from_done: bool,
    /// Chores: a repeating one shows up this many days before it's due (`ALWAYS_SHOWN`:
    /// always; `None`: as set for chores lists on each device).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_before: Option<u32>,
    /// Shopping: how much of it ("2", "500 g").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    /// Fields from a newer RustDo, kept as they are so saving here (or syncing a shared
    /// list) doesn't drop them.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

fn no_days(d: &u8) -> bool {
    *d == 0
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

fn one() -> u32 {
    1
}

fn is_yes(v: &bool) -> bool {
    *v
}

fn is_one(n: &u32) -> bool {
    *n <= 1
}

impl Task {
    pub fn new(title: impl Into<String>, list_id: Uuid, now: NaiveDateTime) -> Self {
        Self {
            id: Uuid::new_v4(),
            list_id,
            title: title.into(),
            notes: String::new(),
            done: false,
            important: false,
            my_day: None,
            due: None,
            reminder: None,
            reminder_fired: false,
            recurrence: Recurrence::Never,
            steps: Vec::new(),
            created: now,
            completed_at: None,
            source_id: None,
            repeat_every: 1,
            repeat_days: 0,
            position: 0,
            assignee: None,
            also: Vec::new(),
            done_by: None,
            done_also: Vec::new(),
            take_turns: false,
            given: None,
            repeat_from_done: false,
            show_before: None,
            quantity: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Its title, with the quantity of something to buy: "Milk (2)".
    pub fn label(&self) -> String {
        match self.quantity.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            Some(q) => format!("{} ({q})", self.title),
            None => self.title.clone(),
        }
    }

    /// Chores: everyone it's for (first `assignee`, then `also`), each name once.
    pub fn assignees(&self) -> Vec<&str> {
        names_of(&self.assignee, &self.also)
    }

    /// The next date it repeats on after `from` (its kind, every N, and weekly days).
    pub fn next_repeat(&self, from: NaiveDate) -> Option<NaiveDate> {
        if self.recurrence == Recurrence::Weekly && self.repeat_days & 0x7f != 0 {
            Recurrence::next_on_days(from, self.repeat_every, self.repeat_days)
        } else {
            self.recurrence.next_after_every(from, self.repeat_every)
        }
    }

    /// The days a weekly task repeats on, if chosen (Monday first, as indexes 0–6).
    pub fn repeat_weekdays(&self) -> Vec<usize> {
        if self.recurrence != Recurrence::Weekly {
            return Vec::new();
        }
        (0..7).filter(|i| self.repeat_days & (1 << i) != 0).collect()
    }

    /// "Weekly", "Every 2 weeks", "Weekly on Mon, Thu", "Every 2 weeks on Sat".
    pub fn repeat_label(&self) -> String {
        let days = self.repeat_weekdays();
        if days.is_empty() {
            return self.recurrence.label_every(self.repeat_every);
        }
        let names = days.iter().map(|d| crate::i18n::weekday_short(*d)).collect::<Vec<_>>().join(", ");
        if self.repeat_every <= 1 {
            trf("Weekly on {days}", &[("days", &names)])
        } else {
            trf("Every {n} weeks on {days}", &[("n", &self.repeat_every), ("days", &names)])
        }
    }

    /// Chores: everyone credited with doing it.
    pub fn done_by_all(&self) -> Vec<&str> {
        names_of(&self.done_by, &self.done_also)
    }

    /// Chores: is it (also) for this person?
    pub fn is_for(&self, name: &str) -> bool {
        self.assignees().iter().any(|a| a.eq_ignore_ascii_case(name.trim()))
    }

    /// Chores: gives it to these people (none: anyone).
    pub fn set_assignees<S: AsRef<str>>(&mut self, names: &[S]) {
        set_names(&mut self.assignee, &mut self.also, names);
    }

    /// Chores: adds this person, or takes them off if they're already on it.
    pub fn toggle_assignee(&mut self, name: &str) {
        toggle_name(&mut self.assignee, &mut self.also, name);
    }

    pub fn in_my_day(&self, today: NaiveDate) -> bool {
        self.my_day == Some(today)
    }

    pub fn is_overdue(&self, today: NaiveDate) -> bool {
        !self.done && self.due.is_some_and(|d| d < today)
    }

    /// A repeating chore that isn't due for a while, so a chores list leaves it out.
    /// `ahead` is the device's setting.
    pub fn is_upcoming(&self, ahead: Option<u32>, today: NaiveDate) -> bool {
        let (Some(days), Some(due)) = (self.show_before.or(ahead), self.planned_date()) else { return false };
        // A reminder before the due date brings it up as well.
        let first = self.reminder.map_or(due, |r| r.date().min(due));
        !self.done && self.recurrence != Recurrence::Never && !self.in_my_day(today) && first > today && (due - today).num_days() > days as i64
    }

    /// The date a task shows up under in the Planned view.
    pub fn planned_date(&self) -> Option<NaiveDate> {
        self.due.or(self.reminder.map(|r| r.date()))
    }

    /// `query` must already be lowercase.
    pub fn matches_query(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(query)
            || self.notes.to_lowercase().contains(query)
            || self
                .steps
                .iter()
                .any(|s| s.title.to_lowercase().contains(query))
    }

    /// Moves a subtask so it ends up at `to` among the subtasks (0 = first). False if it
    /// isn't there or doesn't move.
    pub fn move_step(&mut self, step: Uuid, to: usize) -> bool {
        let Some(from) = self.steps.iter().position(|s| s.id == step) else { return false };
        let to = to.min(self.steps.len() - 1);
        if from == to {
            return false;
        }
        let s = self.steps.remove(from);
        self.steps.insert(to, s);
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    MyDay,
    Important,
    Planned,
    /// The next seven days.
    Week,
    All,
    Completed,
    List(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlannedBucket {
    Overdue,
    Today,
    Tomorrow,
    NextSevenDays,
    Later,
}

impl PlannedBucket {
    pub const ALL: [PlannedBucket; 5] = [
        Self::Overdue,
        Self::Today,
        Self::Tomorrow,
        Self::NextSevenDays,
        Self::Later,
    ];

    pub fn of(date: NaiveDate, today: NaiveDate) -> Self {
        let days = (date - today).num_days();
        match days {
            d if d < 0 => Self::Overdue,
            0 => Self::Today,
            1 => Self::Tomorrow,
            2..=7 => Self::NextSevenDays,
            _ => Self::Later,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Overdue => tr("Earlier"),
            Self::Today => tr("Today"),
            Self::Tomorrow => tr("Tomorrow"),
            Self::NextSevenDays => tr("Next 7 days"),
            Self::Later => tr("Later"),
        }
    }
}

fn default_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Store {
    #[serde(default = "default_version")]
    pub version: u32,
    pub default_list: Uuid,
    pub lists: Vec<TaskList>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub settings: Settings,
    /// Lists shared with family and friends through a RustDo Hub.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<crate::sync::Share>,
    /// "Sync my devices": this device's link to the person's account on their hub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<crate::account::Account>,
    /// The household this device is in: lists shared with it show up for everyone in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub household: Option<crate::sync::Household>,
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

/// Whose turn is after `current` among `people` (in their order, starting over at the end).
/// Nobody yet: the first person. `None` with fewer than two people.
/// Taking turns with a shared chore: each person on it moves on to the next one (Alex and
/// Sam, then Sam and Jo, ...). `None` when that would put someone on it twice, or when it
/// would be the same people.
pub fn next_group(people: &[String], current: &[String]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for c in current {
        let n = next_in_turn(people, Some(c))?;
        if out.iter().any(|o| o.eq_ignore_ascii_case(&n)) {
            return None;
        }
        out.push(n);
    }
    // The same people (only the order changed): nothing moves on.
    if out.iter().all(|o| current.iter().any(|c| c.trim().eq_ignore_ascii_case(o))) {
        return None;
    }
    Some(out)
}

/// Taking turns: who's on it next time. One person: the next one; several: each moves on
/// one place (`next_group`). `None` when it stays as it is (nobody on it, or no one to move to).
pub fn next_people_for(people: &[String], current: &[&str]) -> Option<Vec<String>> {
    match current {
        [] => None,
        [one] => next_in_turn(people, Some(one)).map(|p| vec![p]),
        many => next_group(people, &many.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
    }
}

/// Who gets the credit for a chore ticked off on your device: the people it's for, or you
/// when it's anyone's (nobody, if you haven't set your name).
fn credit_for(assignees: &[&str], me: &str) -> Vec<String> {
    if assignees.is_empty() {
        let me = me.trim();
        if me.is_empty() { Vec::new() } else { vec![me.to_string()] }
    } else {
        assignees.iter().map(|a| a.to_string()).collect()
    }
}

/// `assignee` then `also`, trimmed, each name once (any case).
fn names_of<'a>(first: &'a Option<String>, also: &'a [String]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for n in first.iter().chain(also) {
        let n = n.trim();
        if !n.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(n)) {
            out.push(n);
        }
    }
    out
}

fn set_names<S: AsRef<str>>(first: &mut Option<String>, also: &mut Vec<String>, names: &[S]) {
    let mut out: Vec<String> = Vec::new();
    for n in names {
        let n = n.as_ref().trim();
        if !n.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(n)) {
            out.push(n.to_string());
        }
    }
    let mut it = out.into_iter();
    *first = it.next();
    *also = it.collect();
}

fn toggle_name(first: &mut Option<String>, also: &mut Vec<String>, name: &str) {
    let mut names: Vec<String> = names_of(first, also).into_iter().map(str::to_string).collect();
    if let Some(i) = names.iter().position(|n| n.eq_ignore_ascii_case(name.trim())) {
        names.remove(i);
    } else {
        names.push(name.trim().to_string());
    }
    set_names(first, also, &names);
}

pub fn next_in_turn(people: &[String], current: Option<&str>) -> Option<String> {
    if people.len() < 2 {
        return None;
    }
    let at = current.and_then(|c| people.iter().position(|p| p.eq_ignore_ascii_case(c.trim())));
    Some(match at {
        Some(i) => people[(i + 1) % people.len()].clone(),
        None => people[0].clone(),
    })
}

impl Store {
    pub fn new() -> Self {
        let id = Uuid::new_v4();
        Self {
            version: 1,
            default_list: id,
            lists: vec![TaskList::new(id, tr("Tasks"))],
            tasks: Vec::new(),
            // A new install: the clock people of this language expect.
            settings: Settings { clock_24h: crate::i18n::prefers_24h(), ..Settings::default() },
            shares: Vec::new(),
            account: None,
            household: None,
        }
    }

    /// Make a loaded store internally consistent (e.g. after hand-editing the JSON).
    pub fn repair(&mut self) {
        if !self.lists.iter().any(|l| l.id == self.default_list) {
            if let Some(first) = self.lists.first() {
                self.default_list = first.id;
            } else {
                let id = Uuid::new_v4();
                self.lists.push(TaskList::new(id, tr("Tasks")));
                self.default_list = id;
            }
        }
        let default = self.default_list;
        let known: Vec<Uuid> = self.lists.iter().map(|l| l.id).collect();
        self.shares.retain(|s| known.contains(&s.list_id));
        for t in &mut self.tasks {
            if !known.contains(&t.list_id) {
                t.list_id = default;
            }
        }
    }

    /// Ticks a subtask off (or back on); on a chores list it says who did it.
    pub fn set_step_done(&mut self, task: Uuid, step: Uuid, done: bool, now: NaiveDateTime) -> bool {
        let chores = self.task(task).is_some_and(|t| self.is_chores(t.list_id));
        let me = self.settings.my_name.trim().to_string();
        let Some(s) = self.task_mut(task).and_then(|t| t.steps.iter_mut().find(|s| s.id == step)) else { return false };
        if s.done == done {
            return false;
        }
        s.set_done(done, chores.then_some(me.as_str()), now);
        true
    }

    /// Whether a list is a chores list.
    pub fn is_chores(&self, list: Uuid) -> bool {
        self.lists.iter().any(|l| l.id == list && l.chores)
    }

    /// The people in a chores list: everyone a task there was given to or done by, and you;
    /// in alphabetical order (case ignored), each name once.
    pub fn people(&self, list: Uuid) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        let me = self.settings.my_name.trim();
        let all = self
            .tasks
            .iter()
            .filter(|t| t.list_id == list)
            .flat_map(|t| {
                [t.assignee.as_deref(), t.done_by.as_deref()]
                    .into_iter()
                    .chain(t.also.iter().chain(&t.done_also).map(|a| Some(a.as_str())))
                    .collect::<Vec<_>>()
                    .into_iter()
                    .chain(t.steps.iter().flat_map(|s| {
                        [s.assignee.as_deref(), s.done_by.as_deref()].into_iter().chain(s.also.iter().chain(&s.done_also).map(|a| Some(a.as_str())))
                    }))
            })
            .flatten()
            .chain((!me.is_empty()).then_some(me));
        for n in all {
            let n = n.trim();
            if !n.is_empty() && !names.iter().any(|x| x.eq_ignore_ascii_case(n)) {
                names.push(n.to_string());
            }
        }
        names.sort_by_key(|n| n.to_lowercase());
        names
    }

    /// When a chore was last done, and by whom: the newest completed task in the list with
    /// the same title (a repeating chore leaves one behind each time).
    pub fn last_done(&self, task: &Task) -> Option<(NaiveDateTime, Vec<&str>)> {
        let title = task.title.trim();
        self.tasks
            .iter()
            .filter(|t| t.list_id == task.list_id && t.done && t.id != task.id && t.title.trim().eq_ignore_ascii_case(title))
            .filter_map(|t| t.completed_at.map(|at| (at, t.done_by_all())))
            .max_by_key(|(at, _)| *at)
    }

    /// Chores done in a list since `since`, per person (people with none left out), most first.
    pub fn tally(&self, list: Uuid, since: NaiveDateTime) -> Vec<(String, usize)> {
        self.done_between(&[list], since, NaiveDateTime::MAX)
    }

    pub fn list_name(&self, id: Uuid) -> &str {
        self.lists
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.name.as_str())
            .unwrap_or("Tasks")
    }

    pub fn add_list(&mut self, name: &str) -> Option<Uuid> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = Uuid::new_v4();
        self.lists.push(TaskList::new(id, name));
        Some(id)
    }

    /// Moves a list to position `to` in the menu (counted without the list itself).
    /// Returns whether the order changed.
    pub fn move_list(&mut self, id: Uuid, to: usize) -> bool {
        let Some(from) = self.lists.iter().position(|l| l.id == id) else { return false };
        let to = to.min(self.lists.len() - 1);
        if from == to {
            return false;
        }
        let list = self.lists.remove(from);
        self.lists.insert(to, list);
        true
    }

    /// Moves a task to place `to` among `shown` (the tasks as they're listed now, the moved
    /// one included) and switches to "My order". Usually only the moved task changes; the
    /// shown tasks are numbered first if they aren't in a clear order yet (e.g. the first
    /// time, or after sorting another way).
    pub fn move_task(&mut self, shown: &[Uuid], id: Uuid, to: usize) -> bool {
        const GAP: i64 = 1024;
        let pos = |store: &Store, id: Uuid| store.task(id).map_or(0, |t| t.position);
        let Some(from) = shown.iter().position(|x| *x == id) else { return false };
        let mut order: Vec<Uuid> = shown.to_vec();
        let ordered = self.settings.sort == SortMode::Manual
            && order.windows(2).all(|w| pos(self, w[0]) + 1 < pos(self, w[1]));
        if !ordered {
            for (i, tid) in order.iter().enumerate() {
                if let Some(t) = self.task_mut(*tid) {
                    t.position = (i as i64 + 1) * GAP;
                }
            }
        }
        self.settings.sort = SortMode::Manual;
        order.remove(from);
        let to = to.min(order.len());
        if to == from && ordered {
            return false;
        }
        let before = to.checked_sub(1).map(|i| pos(self, order[i]));
        let after = order.get(to).map(|t| pos(self, *t));
        let new = match (before, after) {
            (Some(b), Some(a)) if a - b >= 2 => b + (a - b) / 2,
            (Some(_), Some(_)) => {
                // No room left between them: number everything again, then place it.
                order.insert(to, id);
                for (i, tid) in order.iter().enumerate() {
                    if let Some(t) = self.task_mut(*tid) {
                        t.position = (i as i64 + 1) * GAP;
                    }
                }
                return true;
            }
            (Some(b), None) => b + GAP,
            (None, Some(a)) => a - GAP,
            (None, None) => GAP,
        };
        if let Some(t) = self.task_mut(id) {
            // 0 means "not placed yet" (new tasks): step past it.
            t.position = if new == 0 { -1 } else { new };
        }
        true
    }

    pub fn rename_list(&mut self, id: Uuid, name: &str) -> bool {
        let name = name.trim();
        match self.lists.iter_mut().find(|l| l.id == id) {
            Some(l) if !name.is_empty() => {
                l.name = name.to_string();
                true
            }
            _ => false,
        }
    }

    /// Deletes a list and all of its tasks. The default list cannot be deleted.
    pub fn delete_list(&mut self, id: Uuid) -> bool {
        if id == self.default_list || !self.lists.iter().any(|l| l.id == id) {
            return false;
        }
        self.lists.retain(|l| l.id != id);
        self.tasks.retain(|t| t.list_id != id);
        // Deleting a shared list only removes it from this device; others keep theirs.
        self.shares.retain(|s| s.list_id != id);
        true
    }

    pub fn task(&self, id: Uuid) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn task_mut(&mut self, id: Uuid) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    /// Moves a task to another list, at the top of it (in "My order"). Returns where it
    /// was (list, position), for Undo; `None` if it's already there or doesn't exist.
    pub fn move_to_list(&mut self, id: Uuid, list: Uuid) -> Option<(Uuid, i64)> {
        if !self.lists.iter().any(|l| l.id == list) {
            return None;
        }
        let was = self.task(id).filter(|t| t.list_id != list).map(|t| (t.list_id, t.position))?;
        let top = self.tasks.iter().filter(|t| t.list_id == list && t.id != id).map(|t| t.position).min().unwrap_or(0).min(0);
        let t = self.task_mut(id)?;
        t.list_id = list;
        t.position = top - 1024;
        Some(was)
    }

    /// Adds a task in the context of `view`, the way Microsoft To Do does:
    /// adding from My Day puts it in My Day, from Important marks it important, etc.
    pub fn add_task(&mut self, title: &str, view: View, now: NaiveDateTime) -> Option<Uuid> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let list_id = match view {
            View::List(id) if self.lists.iter().any(|l| l.id == id) => id,
            _ => self.default_list,
        };
        if view == View::List(list_id) && self.is_shopping(list_id) {
            return self.add_item(list_id, title, now);
        }
        let mut task = Task::new(title, list_id, now);
        match view {
            View::MyDay => task.my_day = Some(now.date()),
            View::Important => task.important = true,
            View::Planned | View::Week => task.due = Some(now.date()),
            _ => {}
        }
        let id = task.id;
        self.tasks.insert(0, task);
        Some(id)
    }

    /// Marks a task done or not done. Completing a repeating task creates its next
    /// occurrence, whose id is returned.
    pub fn set_done(&mut self, id: Uuid, done: bool, now: NaiveDateTime) -> Option<Uuid> {
        let idx = self.tasks.iter().position(|t| t.id == id)?;
        let chores = self.is_chores(self.tasks[idx].list_id);
        let me = self.settings.my_name.trim().to_string();
        // Who's next when it takes turns (worked out before the task is borrowed).
        let turns = done && chores && self.tasks[idx].take_turns;
        // When it's due next: whoever is away then is passed over.
        let next_day = {
            let t = &self.tasks[idx];
            let base = if t.repeat_from_done { now.date() } else { t.planned_date().unwrap_or(now.date()) };
            t.next_repeat(base).unwrap_or(now.date())
        };
        let people = if turns { self.present(self.tasks[idx].list_id, next_day, &self.tasks[idx].assignees()) } else { Vec::new() };
        // A subtask's person can be someone else, who keeps their place too.
        let step_people: Vec<Vec<String>> = if turns {
            self.tasks[idx].steps.iter().map(|s| self.present(self.tasks[idx].list_id, next_day, &s.assignees())).collect()
        } else {
            Vec::new()
        };
        let next_people: Option<Vec<String>> = if turns {
            let current = self.tasks[idx].assignees();
            if current.is_empty() {
                // Anyone's: whoever's after you.
                next_in_turn(&people, (!me.is_empty()).then_some(me.as_str())).map(|p| vec![p])
            } else {
                next_people_for(&people, &current)
            }
        } else {
            None
        };
        let task = &mut self.tasks[idx];
        if task.done == done {
            return None;
        }
        task.done = done;
        task.completed_at = done.then_some(now);
        if chores {
            // The credit goes to whoever it's for (ticked off for Kim on your phone: Kim's).
            let credit = if done { credit_for(&task.assignees(), &me) } else { Vec::new() };
            set_names(&mut task.done_by, &mut task.done_also, &credit);
        }
        if !done || task.recurrence == Recurrence::Never {
            return None;
        }

        let planned = task.planned_date();
        let base = if task.repeat_from_done { now.date() } else { planned.unwrap_or(now.date()) };
        let next_date = task.next_repeat(base)?;
        let shift = next_date - base;

        let mut next = task.clone();
        // The completed instance stops repeating so re-checking it can't spawn duplicates.
        task.recurrence = Recurrence::Never;

        next.id = Uuid::new_v4();
        next.done = false;
        next.completed_at = None;
        next.created = now;
        next.my_day = None;
        next.reminder_fired = false;
        next.done_by = None;
        next.done_also.clear();
        if let Some(p) = next_people {
            next.set_assignees(&p);
        }
        if next.repeat_from_done {
            // Due again the chosen time after it was done (a reminder keeps its time of day).
            next.due = Some(next_date);
            next.reminder = next.reminder.map(|r| next_date.and_time(r.time()));
        } else {
            next.due = next.due.map(|_| next_date);
            next.reminder = next.reminder.map(|r| r + shift);
        }
        for (i, s) in next.steps.iter_mut().enumerate() {
            s.id = Uuid::new_v4();
            s.done = false;
            s.done_by = None;
            s.done_also.clear();
            s.done_at = None;
            // Taking turns: each subtask given to someone moves on to the next person too.
            if turns && !s.stays {
                if let Some(p) = next_people_for(&step_people[i], &s.assignees()) {
                    s.set_assignees(&p);
                }
            }
        }
        let passed_on = next.assignees() != task.assignees() || next.steps.iter().zip(&task.steps).any(|(n, t)| n.assignees() != t.assignees());
        next.given = (passed_on || !next.assignees().is_empty() || next.steps.iter().any(|s| s.assignee.is_some()))
            .then_some(Given { by: me, at: now, turn: passed_on, again: !passed_on });
        let next_id = next.id;
        self.tasks.insert(idx, next);
        Some(next_id)
    }

    /// Removes a task and returns it with its index so it can be restored (undo).
    pub fn remove_task(&mut self, id: Uuid) -> Option<(usize, Task)> {
        let idx = self.tasks.iter().position(|t| t.id == id)?;
        Some((idx, self.tasks.remove(idx)))
    }

    pub fn restore_task(&mut self, idx: usize, mut task: Task) {
        if !self.lists.iter().any(|l| l.id == task.list_id) {
            task.list_id = self.default_list;
        }
        let idx = idx.min(self.tasks.len());
        self.tasks.insert(idx, task);
    }

    /// Moves a task to another day, and its reminder as many days with it. Returns whether
    /// anything changed.
    pub fn move_to_day(&mut self, id: Uuid, day: NaiveDate, now: NaiveDateTime) -> bool {
        let Some(t) = self.task_mut(id) else { return false };
        let Some(from) = t.planned_date() else {
            t.due = Some(day);
            return true;
        };
        if from == day {
            return false;
        }
        t.due = t.due.map(|_| day);
        if let Some(r) = t.reminder {
            let r = r + (day - from);
            t.reminder = Some(r);
            t.reminder_fired &= r <= now;
        }
        true
    }

    /// Whether `task` belongs in `view` (ignoring completion, except for the Completed view).
    pub fn view_contains(&self, view: View, task: &Task, today: NaiveDate) -> bool {
        match view {
            View::MyDay => task.in_my_day(today),
            View::Important => task.important,
            View::Planned => task.planned_date().is_some(),
            View::Week => task.planned_date().is_some_and(|d| (d - today).num_days() < 7),
            View::All => true,
            View::Completed => task.done,
            View::List(id) => task.list_id == id,
        }
    }

    /// Left out of its chores list for now: see [`Task::is_upcoming`].
    pub fn is_upcoming(&self, view: View, task: &Task, today: NaiveDate) -> bool {
        matches!(view, View::List(list) if self.is_chores(list)) && task.is_upcoming(self.settings.chores_ahead, today)
    }

    /// Number of open tasks shown next to a view in the sidebar.
    pub fn open_count(&self, view: View, today: NaiveDate) -> usize {
        self.tasks
            .iter()
            .filter(|t| !t.done && self.view_contains(view, t, today) && !self.is_upcoming(view, t, today))
            .count()
    }

    /// Marks reminders that are due as fired and returns their task ids.
    pub fn fire_due_reminders(&mut self, now: NaiveDateTime) -> Vec<Uuid> {
        let mut fired = Vec::new();
        for t in &mut self.tasks {
            if !t.done && !t.reminder_fired && t.reminder.is_some_and(|r| r <= now) {
                t.reminder_fired = true;
                fired.push(t.id);
            }
        }
        fired
    }
}

pub fn sort_tasks(tasks: &mut [&Task], mode: SortMode) {
    match mode {
        SortMode::Created => tasks.sort_by_key(|t| Reverse(t.created)),
        SortMode::DueDate => tasks.sort_by_key(|t| (t.due.is_none(), t.due, Reverse(t.created))),
        SortMode::Alphabetical => tasks.sort_by_key(|t| t.title.to_lowercase()),
        SortMode::Importance => tasks.sort_by_key(|t| (!t.important, Reverse(t.created))),
        SortMode::Manual => tasks.sort_by_key(|t| (t.position, Reverse(t.created))),
    }
}

/// Human friendly date relative to today: "Today", "Tomorrow", "Friday", "Mon, Dec 1".
pub fn relative_date(date: NaiveDate, today: NaiveDate) -> String {
    let days = (date - today).num_days();
    match days {
        0 => tr("Today").into(),
        1 => tr("Tomorrow").into(),
        -1 => tr("Yesterday").into(),
        2..=6 => crate::i18n::weekday(date),
        _ => crate::i18n::date_short(date, date.year() != today.year()),
    }
}

/// How long ago a day was: "today", "yesterday", "4 days ago", "3 weeks ago", then the date.
pub fn ago(date: NaiveDate, today: NaiveDate) -> String {
    let days = (today - date).num_days();
    match days {
        ..=0 => tr("today").into(),
        1 => tr("yesterday").into(),
        2..=13 => trf("{n} days ago", &[("n", &days)]),
        14..=59 => trf("{n} weeks ago", &[("n", &(days / 7))]),
        _ => crate::i18n::date_short(date, date.year() != today.year()),
    }
}

/// A time of day as the user likes to read it: "9:30 PM" or "21:30".
pub fn format_time(t: impl Timelike, clock_24h: bool) -> String {
    if clock_24h {
        format!("{:02}:{:02}", t.hour(), t.minute())
    } else {
        let (h, pm) = to_12h(t.hour());
        format!("{h}:{:02} {}", t.minute(), if pm { "PM" } else { "AM" })
    }
}

/// 24-hour hour (0..=23) to a 12-hour clock: (1..=12, is PM).
pub fn to_12h(hour: u32) -> (u32, bool) {
    ((hour + 11) % 12 + 1, hour >= 12)
}

/// 12-hour clock (1..=12, is PM) back to a 24-hour hour (0..=23).
pub fn from_12h(hour: u32, pm: bool) -> u32 {
    hour % 12 + if pm { 12 } else { 0 }
}

#[cfg(test)]
pub fn tests_now() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 9, 7).unwrap().and_hms_opt(9, 0, 0).unwrap()
}

#[cfg(test)]
mod tests {

    #[test]
    fn lists_move() {
        let mut s = Store::new();
        let a = s.default_list;
        let b = s.add_list("B").unwrap();
        let c = s.add_list("C").unwrap();
        assert!(s.move_list(c, 0));
        assert_eq!(s.lists.iter().map(|l| l.id).collect::<Vec<_>>(), [c, a, b]);
        assert!(s.move_list(c, 9), "past the end: last");
        assert_eq!(s.lists.iter().map(|l| l.id).collect::<Vec<_>>(), [a, b, c]);
        assert!(!s.move_list(a, 0));
    }

    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn times_in_12_and_24_hour_clocks() {
        let at = |h, m| chrono::NaiveTime::from_hms_opt(h, m, 0).unwrap();
        assert_eq!(format_time(at(0, 5), false), "12:05 AM");
        assert_eq!(format_time(at(9, 30), false), "9:30 AM");
        assert_eq!(format_time(at(12, 0), false), "12:00 PM");
        assert_eq!(format_time(at(21, 30), false), "9:30 PM");
        assert_eq!(format_time(at(9, 30), true), "09:30");
        assert_eq!(format_time(at(21, 30), true), "21:30");
        for h in 0..24 {
            let (h12, pm) = to_12h(h);
            assert!((1..=12).contains(&h12));
            assert_eq!(from_12h(h12, pm), h, "round trip of {h}");
        }
    }

    #[test]
    fn clock_defaults_to_am_pm_for_old_settings_files() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.clock_24h);
        assert!(!Settings::default().clock_24h);
    }

    fn at(date: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
        date.and_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn recurrence_dates() {
        assert_eq!(Recurrence::Daily.next_after(d(2026, 11, 19)), Some(d(2026, 11, 20)));
        // Friday -> Monday
        assert_eq!(Recurrence::Weekdays.next_after(d(2026, 11, 20)), Some(d(2026, 11, 23)));
        assert_eq!(Recurrence::Weekly.next_after(d(2026, 11, 19)), Some(d(2026, 11, 26)));
        assert_eq!(Recurrence::Monthly.next_after(d(2026, 1, 31)), Some(d(2026, 2, 28)));
        assert_eq!(Recurrence::Yearly.next_after(d(2028, 2, 29)), Some(d(2029, 2, 28)));
        assert_eq!(Recurrence::Never.next_after(d(2026, 1, 1)), None);
        // Every N.
        assert_eq!(Recurrence::Weekly.next_after_every(d(2026, 11, 19), 2), Some(d(2026, 12, 3)));
        assert_eq!(Recurrence::Daily.next_after_every(d(2026, 11, 19), 14), Some(d(2026, 12, 3)));
        assert_eq!(Recurrence::Monthly.next_after_every(d(2026, 1, 31), 3), Some(d(2026, 4, 30)));
        assert_eq!(Recurrence::Yearly.next_after_every(d(2028, 2, 29), 2), Some(d(2030, 2, 28)));
        assert_eq!(Recurrence::Weekly.next_after_every(d(2026, 11, 19), 1), Recurrence::Weekly.next_after(d(2026, 11, 19)));
        assert_eq!(Recurrence::Weekdays.next_after_every(d(2026, 11, 20), 3), Some(d(2026, 11, 23)), "weekdays ignore the interval");
    }

    #[test]
    fn every_two_weeks_repeats_and_stays_readable_by_older_versions() {
        let now = NaiveDate::from_ymd_opt(2026, 11, 19).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let mut s = Store::new();
        let id = s.add_task("Bins", View::List(s.default_list), now).unwrap();
        {
            let t = s.task_mut(id).unwrap();
            t.recurrence = Recurrence::Weekly;
            t.repeat_every = 2;
            t.due = Some(now.date());
        }
        let next = s.set_done(id, true, now).unwrap();
        let n = s.task(next).unwrap();
        assert_eq!(n.due, NaiveDate::from_ymd_opt(2026, 12, 3));
        assert_eq!((n.recurrence, n.repeat_every), (Recurrence::Weekly, 2), "the next one repeats the same way");
        // Saved as a plain weekly task plus a number: an older version reads it as weekly.
        let json = serde_json::to_value(n).unwrap();
        assert_eq!(json["recurrence"], "Weekly");
        assert_eq!(json["repeat_every"], 2);
        // And tasks without the number (older versions, every one) read as every one.
        let mut old = json.clone();
        old.as_object_mut().unwrap().remove("repeat_every");
        let back: Task = serde_json::from_value(old).unwrap();
        assert_eq!(back.repeat_every, 1);
        assert!(serde_json::to_value(&back).unwrap().get("repeat_every").is_none(), "1 isn't written");
    }

    #[test]
    fn moving_a_task_to_another_list_puts_it_on_top() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let mut s = Store::new();
        let home = s.default_list;
        let work = s.add_list("Work").unwrap();
        let a = s.add_task("Call Sam", View::List(home), now).unwrap();
        let b = s.add_task("Report", View::List(work), now).unwrap();
        s.task_mut(b).unwrap().position = -50;
        assert_eq!(s.move_to_list(a, work), Some((home, 0)));
        let t = s.task(a).unwrap();
        assert_eq!(t.list_id, work);
        assert!(t.position < -50, "on top of the list's own order");
        assert_eq!(s.move_to_list(a, work), None, "already there");
        assert_eq!(s.move_to_list(a, Uuid::new_v4()), None, "no such list");
    }

    #[test]
    fn move_task_keeps_my_order() {
        let now = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let mut s = Store::new();
        let list = s.default_list;
        let ids: Vec<Uuid> = (0..4).map(|i| s.add_task(&format!("t{i}"), View::List(list), now + chrono::Duration::minutes(i)).unwrap()).collect();
        let shown = |s: &Store| {
            let mut v: Vec<&Task> = s.tasks.iter().collect();
            sort_tasks(&mut v, s.settings.sort);
            v.iter().map(|t| t.id).collect::<Vec<_>>()
        };
        // Newest first to start with: t3 t2 t1 t0. Move t0 to the top.
        let before = shown(&s);
        assert_eq!(before, [ids[3], ids[2], ids[1], ids[0]]);
        assert!(s.move_task(&before, ids[0], 0));
        assert_eq!(s.settings.sort, SortMode::Manual);
        assert_eq!(shown(&s), [ids[0], ids[3], ids[2], ids[1]]);
        // Then t1 between t0 and t3: only t1 changes.
        let before = shown(&s);
        let others: Vec<i64> = [ids[0], ids[3], ids[2]].iter().map(|id| s.task(*id).unwrap().position).collect();
        assert!(s.move_task(&before, ids[1], 1));
        assert_eq!(shown(&s), [ids[0], ids[1], ids[3], ids[2]]);
        let after: Vec<i64> = [ids[0], ids[3], ids[2]].iter().map(|id| s.task(*id).unwrap().position).collect();
        assert_eq!(others, after);
        // Down to the end, and a new task shows first.
        let before = shown(&s);
        assert!(s.move_task(&before, ids[0], 3));
        assert_eq!(shown(&s), [ids[1], ids[3], ids[2], ids[0]]);
        let new = s.add_task("new", View::List(list), now + chrono::Duration::hours(1)).unwrap();
        assert_eq!(shown(&s)[0], new);
        // Squeeze many moves into the same gap: still correct.
        for _ in 0..30 {
            let before = shown(&s);
            let last = *before.last().unwrap();
            assert!(s.move_task(&before, last, 1));
            assert_eq!(shown(&s)[1], last);
        }
    }

    #[test]
    fn add_task_respects_view_context() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        let a = s.add_task("A", View::MyDay, now).unwrap();
        let b = s.add_task("B", View::Important, now).unwrap();
        let c = s.add_task("C", View::Planned, now).unwrap();
        assert!(s.add_task("   ", View::All, now).is_none());
        assert!(s.task(a).unwrap().in_my_day(now.date()));
        assert!(s.task(b).unwrap().important);
        assert_eq!(s.task(c).unwrap().due, Some(now.date()));
        assert_eq!(s.tasks[0].id, c, "new tasks go on top");
    }

    #[test]
    fn my_day_resets_next_day() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        s.add_task("A", View::MyDay, now).unwrap();
        assert_eq!(s.open_count(View::MyDay, d(2026, 11, 19)), 1);
        assert_eq!(s.open_count(View::MyDay, d(2026, 11, 20)), 0);
    }

    #[test]
    fn completing_recurring_task_spawns_next() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        let id = s.add_task("Water plants", View::All, now).unwrap();
        {
            let t = s.task_mut(id).unwrap();
            t.recurrence = Recurrence::Weekly;
            t.due = Some(d(2026, 11, 19));
            t.reminder = Some(at(d(2026, 11, 19), 8, 0));
            t.reminder_fired = true;
            t.steps.push(Step { done: true, ..Step::new("Fern") });
        }
        let next = s.set_done(id, true, now).expect("next occurrence");
        let old = s.task(id).unwrap();
        assert!(old.done);
        assert_eq!(old.recurrence, Recurrence::Never);
        let n = s.task(next).unwrap();
        assert!(!n.done);
        assert_eq!(n.due, Some(d(2026, 11, 26)));
        assert_eq!(n.reminder, Some(at(d(2026, 11, 26), 8, 0)));
        assert!(!n.reminder_fired);
        assert!(!n.steps[0].done);
        assert_eq!(n.recurrence, Recurrence::Weekly);

        // Unchecking and re-checking the old one must not create another copy.
        s.set_done(id, false, now);
        assert!(s.set_done(id, true, now).is_none());
        assert_eq!(s.tasks.len(), 2);
    }

    #[test]
    fn reminders_fire_once() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        let id = s.add_task("Call", View::All, now).unwrap();
        s.task_mut(id).unwrap().reminder = Some(at(d(2026, 11, 19), 10, 0));
        assert!(s.fire_due_reminders(now).is_empty());
        assert_eq!(s.fire_due_reminders(at(d(2026, 11, 19), 10, 0)), vec![id]);
        assert!(s.fire_due_reminders(at(d(2026, 11, 19), 11, 0)).is_empty());
    }

    #[test]
    fn delete_list_removes_tasks_but_not_default() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        let groceries = s.add_list("Groceries").unwrap();
        s.add_task("Milk", View::List(groceries), now);
        s.add_task("Other", View::All, now);
        assert!(!s.delete_list(s.default_list));
        assert!(s.delete_list(groceries));
        assert_eq!(s.tasks.len(), 1);
        assert_eq!(s.lists.len(), 1);
    }

    #[test]
    fn remove_and_restore() {
        let mut s = Store::new();
        let now = at(d(2026, 11, 19), 9, 0);
        let a = s.add_task("A", View::All, now).unwrap();
        let (idx, t) = s.remove_task(a).unwrap();
        assert!(s.task(a).is_none());
        s.restore_task(idx, t);
        assert!(s.task(a).is_some());
    }

    #[test]
    fn json_with_missing_fields_loads() {
        let list = Uuid::new_v4();
        let json = format!(
            r#"{{"default_list":"{list}","lists":[{{"id":"{list}","name":"Tasks"}}],
               "tasks":[{{"id":"{}","list_id":"{}","title":"Old","created":"2026-01-01T00:00:00"}}]}}"#,
            Uuid::new_v4(),
            Uuid::new_v4()
        );
        let mut s: Store = serde_json::from_str(&json).unwrap();
        s.repair();
        assert_eq!(s.tasks[0].list_id, list, "orphaned task moved to default list");
        assert_eq!(s.tasks[0].recurrence, Recurrence::Never);
    }

    #[test]
    fn planned_buckets_and_labels() {
        let today = d(2026, 11, 19); // Thursday
        assert_eq!(PlannedBucket::of(d(2026, 11, 1), today), PlannedBucket::Overdue);
        assert_eq!(PlannedBucket::of(today, today), PlannedBucket::Today);
        assert_eq!(PlannedBucket::of(d(2026, 11, 26), today), PlannedBucket::NextSevenDays);
        assert_eq!(PlannedBucket::of(d(2026, 12, 25), today), PlannedBucket::Later);
        assert_eq!(relative_date(d(2026, 11, 21), today), "Saturday");
        assert_eq!(relative_date(d(2026, 12, 25), today), "Fri, Dec 25");
    }

    #[test]
    fn repeating_chores_show_up_when_theyre_close() {
        let today = d(2026, 11, 19);
        let (mut store, list, now) = chores_store();
        let id = store.add_task("Filter", View::List(list), now).unwrap();
        let before = store.open_count(View::List(list), today);
        {
            let t = store.task_mut(id).unwrap();
            t.due = Some(d(2026, 11, 26));
            t.recurrence = Recurrence::Monthly;
        }
        let up = |s: &Store, day: NaiveDate| s.is_upcoming(View::List(list), s.task(id).unwrap(), day);
        assert!(!up(&store, today), "off unless asked for");
        store.settings.chores_ahead = Some(3);
        assert!(up(&store, today) && up(&store, d(2026, 11, 22)));
        assert_eq!(store.open_count(View::List(list), today), before - 1);
        assert_eq!(store.open_count(View::All, today), store.tasks.iter().filter(|t| !t.done).count(), "only in the chores list");
        assert!(!up(&store, d(2026, 11, 23)) && !up(&store, d(2026, 11, 26)) && !up(&store, d(2026, 12, 1)), "close, due, overdue");
        // Its own choice goes first, either way.
        store.task_mut(id).unwrap().show_before = Some(7);
        assert!(!up(&store, today));
        store.task_mut(id).unwrap().show_before = Some(ALWAYS_SHOWN);
        assert!(!up(&store, d(2026, 1, 1)));
        store.settings.chores_ahead = None;
        store.task_mut(id).unwrap().show_before = Some(0);
        assert!(up(&store, d(2026, 11, 25)) && !up(&store, d(2026, 11, 26)));
        // In My Day, or with a reminder that's come: it shows.
        store.task_mut(id).unwrap().my_day = Some(today);
        assert!(!up(&store, today));
        store.task_mut(id).unwrap().my_day = None;
        store.task_mut(id).unwrap().reminder = today.and_hms_opt(9, 0, 0);
        assert!(!up(&store, today));
        store.task_mut(id).unwrap().reminder = None;
        // Ticked off: the next one keeps the choice, and waits.
        store.set_done(id, true, now);
        let next = store.tasks.iter().find(|t| t.title == "Filter" && !t.done).unwrap();
        assert_eq!((next.due, next.show_before), (Some(d(2026, 12, 26)), Some(0)));
        assert!(next.is_upcoming(None, today));
        // One-off chores always show.
        store.task_mut(id).unwrap().done = false;
        store.task_mut(id).unwrap().recurrence = Recurrence::Never;
        assert!(!up(&store, today));
    }

    #[test]
    fn chores_by_day() {
        let today = d(2026, 11, 19); // Thursday
        let (mut store, list, now) = chores_store();
        let mut task = |due: Option<NaiveDate>| {
            let id = store.add_task("Chore", View::List(list), now).unwrap();
            store.task_mut(id).unwrap().due = due;
            store.task(id).unwrap().clone()
        };
        let (late, now_due, next, sat, far, none) =
            (task(Some(d(2026, 11, 17))), task(Some(today)), task(Some(d(2026, 11, 20))), task(Some(d(2026, 11, 21))), task(Some(d(2026, 11, 26))), task(None));
        let all = [&late, &now_due, &next, &sat, &far, &none];
        let shown = |day: ChoreDay| all.map(|t| day.shows(t, today));
        assert_eq!(shown(ChoreDay::Any), [true; 6]);
        assert_eq!(shown(ChoreDay::Today), [true, true, false, false, false, false]);
        assert_eq!(shown(ChoreDay::Tomorrow), [false, false, true, false, false, false]);
        assert_eq!(shown(ChoreDay::Weekday(5)), [false, false, false, true, false, false]);
        // Picked earlier, and now it's that day: the same as Today.
        assert_eq!(shown(ChoreDay::Weekday(3)), shown(ChoreDay::Today));
        assert_eq!(shown(ChoreDay::Week), [true, true, true, true, false, false]);
        assert_eq!(shown(ChoreDay::NoDate), [false, false, false, false, false, true]);
        assert_eq!(ChoreDay::choices(today).len(), 10);
        // A chore added while looking at a day shows there.
        for day in ChoreDay::choices(today) {
            let t = Task { due: day.due_for_new(today), ..none.clone() };
            assert!(day.shows(&t, today), "{day:?}");
        }
    }

    /// A chores list with Alex (this device) and Sam.
    fn chores_store() -> (Store, Uuid, NaiveDateTime) {
        let mut store = Store::new();
        store.settings.my_name = "Alex".into();
        let list = store.add_list("Chores").unwrap();
        store.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        (store, list, at(d(2026, 12, 22), 9, 0))
    }

    #[test]
    fn shared_chores_have_several_people_and_take_turns_together() {
        let (mut store, list, now) = chores_store();
        let mut t = Task::new("Dishes", list, now);
        t.set_assignees(&["Alex", "sam", "Alex", " "]);
        assert_eq!(t.assignees(), vec!["Alex", "sam"], "each name once, blanks dropped");
        assert_eq!(t.assignee.as_deref(), Some("Alex"), "older versions still see the first person");
        assert!(t.is_for("SAM") && !t.is_for("Jo"));
        t.toggle_assignee("Jo");
        t.toggle_assignee("Alex");
        assert_eq!(t.assignees(), vec!["sam", "Jo"]);
        // Saved and read back.
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["assignee"], "sam");
        assert_eq!(json["also_assigned"], serde_json::json!(["Jo"]));
        let back: Task = serde_json::from_value(json).unwrap();
        assert_eq!(back.assignees(), vec!["sam", "Jo"]);
        t.set_assignees::<&str>(&[]);
        assert!(t.assignees().is_empty() && t.also.is_empty());

        // Taking turns among Alex, Jo and Sam: Alex & Jo, then Jo & Sam, then Sam & Alex.
        let id = store.add_task("Bins out", View::List(list), now).unwrap();
        let t = store.task_mut(id).unwrap();
        t.recurrence = Recurrence::Weekly;
        t.take_turns = true;
        t.set_assignees(&["Alex", "Jo"]);
        let other = store.add_task("Sweep", View::List(list), now).unwrap();
        store.task_mut(other).unwrap().assignee = Some("Sam".into());
        let next = store.set_done(id, true, now).unwrap();
        assert_eq!(store.task(next).unwrap().assignees(), vec!["Jo", "Sam"]);
        let next2 = store.set_done(next, true, now).unwrap();
        assert_eq!(store.task(next2).unwrap().assignees(), vec!["Sam", "Alex"]);
        // Everyone on it: still everyone.
        store.task_mut(next2).unwrap().set_assignees(&["Alex", "Jo", "Sam"]);
        let next3 = store.set_done(next2, true, now).unwrap();
        let mut all = store.task(next3).unwrap().assignees();
        all.sort();
        assert_eq!(all, vec!["Alex", "Jo", "Sam"]);
    }

    #[test]
    fn weekly_on_chosen_days() {
        // Mon & Thu: Mon → Thu → next Mon.
        let mon_thu = 0b000_1001;
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 21), 1, mon_thu), Some(d(2026, 12, 24)));
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 24), 1, mon_thu), Some(d(2026, 12, 28)));
        // Done on a Wednesday (counting from when it's done): the Thursday.
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 23), 1, mon_thu), Some(d(2026, 12, 24)));
        // Every 2 weeks on Mon & Thu: Thu → the Monday after next.
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 24), 2, mon_thu), Some(d(2027, 1, 4)));
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 21), 2, mon_thu), Some(d(2026, 12, 24)));
        // Sunday only (the last bit), and no days: plain weekly.
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 27), 1, 1 << 6), Some(d(2027, 1, 3)));
        assert_eq!(Recurrence::next_on_days(d(2026, 12, 23), 1, 0), Some(d(2026, 12, 30)));

        // Completing one makes the next on the next chosen day, and it's saved and read back.
        let mut s = Store::new();
        let list = s.default_list;
        let id = s.add_task("Laundry", View::List(list), at(d(2026, 12, 21), 9, 0)).unwrap();
        let t = s.task_mut(id).unwrap();
        t.recurrence = Recurrence::Weekly;
        t.repeat_days = mon_thu;
        t.due = Some(d(2026, 12, 21));
        assert_eq!(t.repeat_label(), "Weekly on Mon, Thu");
        let next = s.set_done(id, true, at(d(2026, 12, 21), 10, 0)).unwrap();
        let n = s.task(next).unwrap();
        assert_eq!((n.due, n.repeat_days), (Some(d(2026, 12, 24)), mon_thu));
        let json = serde_json::to_value(n).unwrap();
        assert_eq!(json["repeat_days"], 9);
        assert_eq!(serde_json::from_value::<Task>(json).unwrap().repeat_days, mon_thu);
        let mut plain = n.clone();
        plain.repeat_days = 0;
        assert!(serde_json::to_value(&plain).unwrap().get("repeat_days").is_none(), "not written when unused");
    }

    #[test]
    fn ticking_off_someone_elses_chore_gives_them_the_credit() {
        let (mut store, list, now) = chores_store(); // you're Alex
        let id = store.add_task("Dishes", View::List(list), now).unwrap();
        store.task_mut(id).unwrap().assignee = Some("Kim".into());
        store.set_done(id, true, now);
        assert_eq!(store.task(id).unwrap().done_by_all(), ["Kim"], "Kim's chore, ticked off on Alex's phone");
        assert_eq!(store.tally(list, now), [("Kim".to_string(), 1)]);
        // Shared: everyone on it. Anyone's: you.
        let both = store.add_task("Garage", View::List(list), now).unwrap();
        store.task_mut(both).unwrap().set_assignees(&["Kim", "Sam"]);
        store.set_done(both, true, now);
        let mine = store.add_task("Bins", View::List(list), now).unwrap();
        store.set_done(mine, true, now);
        assert_eq!(store.task(both).unwrap().done_by_all(), ["Kim", "Sam"]);
        assert_eq!(store.task(mine).unwrap().done_by_all(), ["Alex"]);
        assert_eq!(store.tally(list, now), [("Alex".to_string(), 1), ("Kim".to_string(), 2), ("Sam".to_string(), 1)]);
        // Undone: no credit.
        store.set_done(both, false, now);
        assert!(store.task(both).unwrap().done_by_all().is_empty());
        // Subtasks the same.
        let t = store.task_mut(id).unwrap();
        t.steps.push(Step { assignee: Some("Sam".into()), ..Step::new("Pots") });
        let pots = t.steps[0].id;
        store.set_step_done(id, pots, true, now);
        assert_eq!(store.task(id).unwrap().steps[0].done_by_all(), ["Sam"]);
    }

    #[test]
    fn chores_take_turns_and_say_who_did_them() {
        let (mut store, list, now) = chores_store();
        let id = store.add_task("Bins out", View::List(list), now).unwrap();
        let t = store.task_mut(id).unwrap();
        t.assignee = Some("Alex".into());
        t.take_turns = true;
        t.recurrence = Recurrence::Weekly;
        t.due = Some(d(2026, 12, 22));
        // Only one person known so far: no one to hand it to.
        assert_eq!(store.people(list), ["Alex"]);
        store.task_mut(id).unwrap().assignee = Some("sam".into());
        assert_eq!(store.people(list), ["Alex", "sam"]);

        let next = store.set_done(id, true, now).unwrap();
        assert_eq!(store.task(id).unwrap().done_by.as_deref(), Some("sam"), "sam's turn: the credit is sam's, wherever it was ticked off");
        let n = store.task(next).unwrap();
        assert_eq!(n.assignee.as_deref(), Some("Alex"), "after sam comes Alex");
        assert_eq!(n.done_by, None);
        assert_eq!(n.due, Some(d(2026, 12, 29)));
        assert!(n.take_turns);
        let next2 = store.set_done(next, true, now + Duration::days(7)).unwrap();
        assert_eq!(store.task(next2).unwrap().assignee.as_deref(), Some("sam"));

        // Last done, and this week's tally.
        let (when, who) = store.last_done(store.task(next2).unwrap()).unwrap();
        assert_eq!((when, who), (now + Duration::days(7), vec!["Alex"]));
        assert_eq!(store.tally(list, now), [("Alex".to_string(), 1), ("sam".to_string(), 1)]);
        assert!(store.tally(list, now + Duration::days(8)).is_empty());

        // Not a chores list: nobody is recorded and nothing rotates.
        store.lists.iter_mut().find(|l| l.id == list).unwrap().chores = false;
        let n3 = store.set_done(next2, true, now + Duration::days(14)).unwrap();
        assert_eq!(store.task(next2).unwrap().done_by, None);
        assert_eq!(store.task(n3).unwrap().assignee.as_deref(), Some("sam"));
    }

    #[test]
    fn chores_subtasks_have_people_too() {
        let (mut store, list, now) = chores_store();
        let id = store.add_task("Clean the house", View::List(list), now).unwrap();
        let t = store.task_mut(id).unwrap();
        t.recurrence = Recurrence::Weekly;
        t.take_turns = true;
        t.assignee = Some("Alex".into());
        t.steps = vec![
            Step { assignee: Some("Sam".into()), ..Step::new("Bathroom") },
            Step { assignee: Some("Alex".into()), ..Step::new("Kitchen") },
            Step::new("Hallway"),
        ];
        let kitchen = t.steps[1].id;
        assert_eq!(store.people(list), ["Alex", "Sam"]);
        assert!(store.set_step_done(id, kitchen, true, now));
        assert_eq!(store.task(id).unwrap().steps[1].done_by.as_deref(), Some("Alex"));
        assert!(!store.set_step_done(id, kitchen, true, now), "already done");
        assert_eq!(store.tally(list, now), [("Alex".to_string(), 1)], "subtasks count this week");
        let next = store.set_done(id, true, now).unwrap();
        let n = store.task(next).unwrap();
        let who: Vec<Option<&str>> = n.steps.iter().map(|s| s.assignee.as_deref()).collect();
        assert_eq!(who, [Some("Alex"), Some("Sam"), None], "each part changes hands");
        // Several people on one part: everyone on it moves on together.
        let mut st = Step::new("Windows");
        st.set_assignees(&["Alex", "SAM", "alex"]);
        assert_eq!(st.assignees(), ["Alex", "SAM"]);
        let json = serde_json::to_value(&st).unwrap();
        assert_eq!(json["also_assigned"], serde_json::json!(["SAM"]));
        st.toggle_assignee("sam");
        assert_eq!(st.assignees(), ["Alex"]);
        let people: Vec<String> = ["Alex", "Jo", "Sam"].map(String::from).to_vec();
        assert_eq!(next_people_for(&people, &["Alex", "Jo"]), Some(vec!["Jo".to_string(), "Sam".to_string()]));
        assert_eq!(next_people_for(&people[..2], &["Alex", "Jo"]), None, "everyone's on it: no turns");
        // A part that stays with its person doesn't move on.
        let bath = n.steps[0].id;
        store.task_mut(next).unwrap().steps[0].stays = true;
        let json = serde_json::to_value(&store.task(next).unwrap().steps[0]).unwrap();
        assert_eq!(json["keeps_person"], true);
        let after = store.set_done(next, true, now).unwrap();
        let a = store.task(after).unwrap();
        assert_eq!(a.steps[0].assignee.as_deref(), Some("Alex"), "stays with Alex");
        assert!(a.steps[0].stays && a.steps[0].id != bath);
        assert_eq!(a.steps[1].assignee.as_deref(), Some("Alex"), "Sam's turn moves on");
        let n = store.task(next).unwrap();
        assert!(n.steps.iter().all(|s| !s.done && s.done_by.is_none() && s.done_at.is_none()));
        assert_eq!(n.assignee.as_deref(), Some("Sam"));
        // An ordinary subtask writes nothing new.
        let plain = serde_json::to_value(Step::new("x")).unwrap();
        assert_eq!(plain.as_object().unwrap().len(), 3);
        let back: Step = serde_json::from_value(serde_json::json!({"id": Uuid::new_v4(), "title": "y", "points": 2})).unwrap();
        assert_eq!(back.extra.get("points"), Some(&serde_json::json!(2)));
    }

    #[test]
    fn chores_repeat_from_when_done() {
        let (mut store, list, now) = chores_store();
        let id = store.add_task("Vacuum", View::List(list), now).unwrap();
        let t = store.task_mut(id).unwrap();
        t.recurrence = Recurrence::Daily;
        t.repeat_every = 3;
        t.due = Some(d(2026, 12, 10)); // long overdue
        t.reminder = Some(at(d(2026, 12, 10), 18, 0));
        t.repeat_from_done = true;
        let next = store.set_done(id, true, now).unwrap();
        let n = store.task(next).unwrap();
        assert_eq!(n.due, Some(d(2026, 12, 25)), "3 days after it was done, not after the old due date");
        assert_eq!(n.reminder, Some(at(d(2026, 12, 25), 18, 0)));
        // Without it: from the due date, as before.
        let id = store.add_task("Dust", View::List(list), now).unwrap();
        let t = store.task_mut(id).unwrap();
        t.recurrence = Recurrence::Daily;
        t.repeat_every = 3;
        t.due = Some(d(2026, 12, 10));
        let next = store.set_done(id, true, now).unwrap();
        assert_eq!(store.task(next).unwrap().due, Some(d(2026, 12, 13)));
    }

    #[test]
    fn unknown_task_fields_are_kept() {
        let json = r#"{"id":"6f192228-6355-4f79-b324-757837e7b03d","list_id":"7aa470cf-f373-4b6f-a792-30bd049b6262","title":"Mop","created":"2026-12-06T18:47:49","points":5,"future":{"a":1}}"#;
        let t: Task = serde_json::from_str(json).unwrap();
        assert_eq!(t.extra.get("points"), Some(&serde_json::json!(5)));
        let back = serde_json::to_value(&t).unwrap();
        assert_eq!(back["future"], serde_json::json!({"a": 1}));
        // An ordinary task writes nothing new.
        let plain = serde_json::to_value(Task::new("x", Uuid::new_v4(), at(d(2026, 12, 1), 9, 0))).unwrap();
        for k in ["assignee", "done_by", "take_turns", "repeat_from_done", "extra"] {
            assert!(plain.get(k).is_none(), "{k}");
        }
        assert_eq!(next_in_turn(&["A".into(), "B".into(), "C".into()], Some("c")), Some("A".into()));
        assert_eq!(next_in_turn(&["A".into(), "B".into()], Some("Zed")), Some("A".into()));
    }

    #[test]
    fn subtasks_move() {
        let mut t = Task::new("Trip", Uuid::new_v4(), at(d(2026, 12, 12), 9, 0));
        t.steps = ["Tickets", "Hotel", "Pack"].map(Step::new).to_vec();
        let ids: Vec<Uuid> = t.steps.iter().map(|s| s.id).collect();
        let titles = |t: &Task| t.steps.iter().map(|s| s.title.as_str()).collect::<Vec<_>>().join(",");
        assert!(t.move_step(ids[2], 0));
        assert_eq!(titles(&t), "Pack,Tickets,Hotel");
        assert!(t.move_step(ids[2], 99));
        assert_eq!(titles(&t), "Tickets,Hotel,Pack");
        assert!(!t.move_step(ids[1], 1));
        assert!(!t.move_step(Uuid::new_v4(), 0));
    }
}
