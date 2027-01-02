//! List templates: a list saved to start fresh copies from (Packing, Guests coming).
//!
//! They live in the settings, so "Sync my devices" brings them along. A template keeps what
//! a list is and its tasks with their subtasks, notes, people and repeats; not dates,
//! reminders or what was done.

use crate::i18n::tr;
use crate::model::{Store, Task, TaskList};
use chrono::{Duration, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

/// Everything in all templates together, as JSON. They travel with the synced settings in one
/// item, which RustDo sharing takes up to 128 KB of, encrypted.
const MAX_BYTES: usize = 48 * 1024;

/// What belongs to one task and not to a copy of it. Anything else is kept, also fields from
/// a newer RustDo.
const NOT_KEPT: [&str; 14] = [
    "id", "list_id", "done", "completed_at", "created", "my_day", "due", "reminder", "reminder_fired", "source_id", "position", "done_by",
    "done_by_also", "done_at",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub id: Uuid,
    pub name: String,
    /// The list's own fields besides its name (a chores list, …).
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub list: Map<String, Value>,
    /// Its tasks in order, without the fields in `NOT_KEPT`.
    #[serde(default)]
    pub tasks: Vec<Value>,
}

/// The ones that come with RustDo.
pub fn ready_made() -> Vec<Template> {
    let make = |n: u128, name: &str, tasks: &[&str]| Template {
        id: Uuid::from_u128(n),
        name: name.into(),
        list: Map::new(),
        tasks: tasks.iter().map(|t| serde_json::json!({ "title": t })).collect(),
    };
    // Empty: what matters is that it's a shopping list.
    let mut shopping = make(3, tr("Shopping"), &[]);
    shopping.list.insert("shopping".into(), true.into());
    vec![
        shopping,
        make(
            1,
            tr("Packing"),
            &[
                tr("Clothes"),
                tr("Underwear and socks"),
                tr("Shoes"),
                tr("Toothbrush and toiletries"),
                tr("Medicine"),
                tr("Phone charger"),
                tr("Passport or ID"),
                tr("Tickets and bookings"),
                tr("Keys and wallet"),
            ],
        ),
        make(
            2,
            tr("Guests coming"),
            &[
                tr("Buy food and drinks"),
                tr("Tidy up"),
                tr("Vacuum"),
                tr("Clean the bathroom"),
                tr("Put out clean towels"),
                tr("Make up the guest bed"),
                tr("Take out the trash"),
            ],
        ),
    ]
}

fn kept(value: Value) -> Value {
    let Value::Object(mut obj) = value else { return value };
    for f in NOT_KEPT {
        obj.remove(f);
    }
    if let Some(Value::Array(steps)) = obj.get_mut("steps") {
        for s in steps {
            *s = kept(std::mem::take(s));
        }
    }
    Value::Object(obj)
}

impl Store {
    /// Saves a list as a template, in place of one with the same name. Returns whether there
    /// was one, or an error when it's too big.
    pub fn save_template(&mut self, list: Uuid) -> Result<bool, &'static str> {
        let Some(l) = self.lists.iter().find(|l| l.id == list) else { return Ok(false) };
        let mut fields = match serde_json::to_value(l) {
            Ok(Value::Object(o)) => o,
            _ => Map::new(),
        };
        fields.remove("id");
        fields.remove("name");
        // A shopping list's memory of what was bought stays with that list.
        fields.remove("bought");
        // So does who was away when.
        fields.remove("away");
        fields.remove("kept");
        let name = l.name.clone();
        let mut tasks: Vec<&Task> = self.tasks.iter().filter(|t| t.list_id == list).collect();
        self.sort_for(crate::model::View::List(list), &mut tasks);
        // Ticked-off tasks too (a packing list is saved after the trip), but each once: a
        // repeating one leaves a ticked-off copy every time. Not in a chores list, where
        // they're the history.
        let chores = l.chores;
        let mut seen: Vec<String> = tasks.iter().filter(|t| !t.done).map(|t| t.title.to_lowercase()).collect();
        tasks.retain(|t| {
            let title = t.title.to_lowercase();
            !t.done || (!chores && !seen.contains(&title) && { seen.push(title); true })
        });
        let tasks = tasks.into_iter().filter_map(|t| serde_json::to_value(t).ok()).map(kept).collect();
        let mut all = self.settings.templates.clone().unwrap_or_default();
        let same = all.iter_mut().find(|t| t.name.to_lowercase() == name.to_lowercase());
        let replaced = same.is_some();
        match same {
            Some(t) => *t = Template { id: t.id, name, list: fields, tasks },
            None => all.push(Template { id: Uuid::new_v4(), name, list: fields, tasks }),
        }
        if serde_json::to_string(&all).map_or(0, |s| s.len()) > MAX_BYTES {
            return Err(tr("There's no room for this template: the list is too long, or you have many. Delete one first."));
        }
        self.settings.templates = Some(all);
        Ok(replaced)
    }

    pub fn delete_template(&mut self, id: Uuid) {
        if let Some(all) = &mut self.settings.templates {
            all.retain(|t| t.id != id);
        }
    }

    /// A new list from a template.
    pub fn list_from_template(&mut self, template: &Template, now: NaiveDateTime) -> Uuid {
        let taken = |name: &str| self.lists.iter().any(|l| l.name.to_lowercase() == name.to_lowercase());
        let mut name = template.name.clone();
        let mut n = 2;
        while taken(&name) {
            name = format!("{} ({n})", template.name);
            n += 1;
        }
        let id = Uuid::new_v4();
        let mut fields = template.list.clone();
        fields.insert("id".into(), Value::String(id.to_string()));
        fields.insert("name".into(), Value::String(name.clone()));
        self.lists.push(serde_json::from_value(Value::Object(fields)).unwrap_or_else(|_| TaskList::new(id, name)));
        for (i, saved) in template.tasks.iter().enumerate() {
            let Value::Object(mut t) = saved.clone() else { continue };
            // The first is the newest, so they're in the same order sorted either way.
            let created = now - Duration::milliseconds(i as i64);
            for (k, v) in [
                ("id", Value::String(Uuid::new_v4().to_string())),
                ("list_id", Value::String(id.to_string())),
                ("created", serde_json::to_value(created).unwrap_or(Value::Null)),
                ("position", Value::from((i as i64 + 1) * 1024)),
            ] {
                t.insert(k.into(), v);
            }
            if let Some(Value::Array(steps)) = t.get_mut("steps") {
                for s in steps.iter_mut().filter_map(Value::as_object_mut) {
                    s.insert("id".into(), Value::String(Uuid::new_v4().to_string()));
                }
            }
            match serde_json::from_value::<Task>(Value::Object(t)) {
                Ok(task) => self.tasks.push(task),
                Err(e) => log::warn!(target: "rustdo", "template: a task couldn't be made: {e}"),
            }
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sort_tasks;
    use crate::model::{Recurrence, SortMode, Step};

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 31).unwrap().and_hms_opt(9, 0, 0).unwrap()
    }

    #[test]
    fn a_saved_list_starts_fresh_copies() {
        let mut store = Store::new();
        let list = store.add_list("Cleaning").unwrap();
        store.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        store.settings.sort = SortMode::Manual;
        for (i, title) in ["Vacuum", "Dust", "Mop"].iter().enumerate() {
            let mut t = Task::new(*title, list, now());
            t.position = 3000 - i as i64 * 1000;
            store.tasks.push(t);
        }
        let t = &mut store.tasks[0];
        t.notes = "Under the sofa too".into();
        t.assignee = Some("Kim".into());
        t.due = Some(now().date());
        t.reminder = Some(now());
        t.recurrence = Recurrence::Weekly;
        t.extra.insert("points".into(), 2.into());
        let mut step = Step::new("Stairs");
        step.set_done(true, Some("Kim"), now());
        t.steps.push(step);
        // Done: a copy stays from last time, and the next one is there.
        store.set_done(store.tasks[0].id, true, now());

        assert_eq!(store.save_template(list), Ok(false));
        assert_eq!(store.save_template(list), Ok(true), "saved again: replaced");
        let saved = store.settings.templates.clone().unwrap();
        assert_eq!(saved.len(), 1);
        let new = store.list_from_template(&saved[0], now());
        assert_eq!(store.list_name(new), "Cleaning (2)");
        assert!(store.is_chores(new));
        let mut tasks: Vec<&Task> = store.tasks.iter().filter(|t| t.list_id == new).collect();
        for sort in [SortMode::Manual, SortMode::Created] {
            sort_tasks(&mut tasks, sort);
            assert_eq!(tasks.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Mop", "Dust", "Vacuum"]);
        }
        let t = tasks[2];
        assert_eq!((t.notes.as_str(), t.assignee.as_deref(), t.recurrence), ("Under the sofa too", Some("Kim"), Recurrence::Weekly));
        assert_eq!(t.extra.get("points"), Some(&2.into()));
        assert!(!t.done && t.due.is_none() && t.reminder.is_none() && t.done_by.is_none());
        assert_eq!(t.steps[0].title, "Stairs");
        assert!(!t.steps[0].done && t.steps[0].done_by.is_none() && t.steps[0].done_at.is_none());
        let mut ids: Vec<Uuid> = store.tasks.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), store.tasks.len());
    }

    #[test]
    fn ticked_off_tasks_are_kept_once_but_not_in_a_chores_list() {
        let mut store = Store::new();
        let list = store.add_list("Trip").unwrap();
        for (title, done) in [("Socks", true), ("Tent", false), ("tent", true), ("Socks", true)] {
            let mut t = Task::new(title, list, now());
            t.done = done;
            store.tasks.push(t);
        }
        let titles = |s: &Store| {
            let mut v: Vec<String> = s.settings.templates.as_ref().unwrap()[0].tasks.iter().map(|t| t["title"].as_str().unwrap().into()).collect();
            v.sort();
            v
        };
        store.save_template(list).unwrap();
        assert_eq!(titles(&store), ["Socks", "Tent"]);
        store.lists.iter_mut().find(|l| l.id == list).unwrap().chores = true;
        store.save_template(list).unwrap();
        assert_eq!(titles(&store), ["Tent"]);
    }

    #[test]
    fn ready_made_ones_work_and_too_big_ones_are_refused() {
        let mut store = Store::new();
        for t in ready_made() {
            let list = store.list_from_template(&t, now());
            assert_eq!(store.tasks.iter().filter(|x| x.list_id == list).count(), t.tasks.len());
        }
        let list = store.add_list("Huge").unwrap();
        let mut t = Task::new("x", list, now());
        t.notes = "x".repeat(MAX_BYTES);
        store.tasks.push(t);
        assert!(store.save_template(list).is_err());
        assert!(store.settings.templates.is_none(), "nothing changed");
    }
}
