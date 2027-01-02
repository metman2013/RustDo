package io.github.metman2013.rustdo;

import android.content.Context;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Collections;
import java.util.Date;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.UUID;

/**
 * RustDo's task file (tasks.json in the app's files folder, written by the Rust app), for
 * the widget and reminders.
 *
 * While RustDo's own process is running (MainActivity alive) the Rust app owns the file:
 * changes are handed to it through card-actions.jsonl (see src/pinned.rs), never written
 * here. Otherwise this edits the file directly, the way the Rust app would; every field it
 * doesn't know is kept as it is.
 */
final class TaskStore {
    private TaskStore() {}

    /** Ticks done here that the running app hasn't saved yet: task id -> done. */
    private static final Map<String, Boolean> pending = new HashMap<>();

    static File file(Context c) {
        return new File(c.getFilesDir(), "tasks.json");
    }

    static JSONObject load(Context c) {
        try {
            byte[] bytes = Files.readAllBytes(file(c).toPath());
            return new JSONObject(new String(bytes, StandardCharsets.UTF_8));
        } catch (IOException | JSONException e) {
            return null;
        }
    }

    private static void save(Context c, JSONObject store) throws IOException, JSONException {
        File f = file(c);
        File tmp = new File(f.getPath() + ".tmp");
        try (FileOutputStream out = new FileOutputStream(tmp)) {
            out.write(store.toString(2).getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        }
        if (!tmp.renameTo(f)) throw new IOException("couldn't replace " + f);
    }

    /** Local time as RustDo writes it: 2026-11-28T17:03:06.723 */
    static String now() {
        return new SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSS", Locale.ROOT).format(new Date());
    }

    static String today() {
        return new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT).format(new Date());
    }

    static synchronized Boolean pendingDone(String taskId) {
        return pending.get(taskId);
    }

    /** The app saved: what it was handed is in the file now. */
    static synchronized void clearPending() {
        pending.clear();
    }

    /** Appends one action for the running app (a line of src/pinned.rs's CardAction). */
    private static void handoff(Context c, JSONObject action) throws IOException {
        try (FileOutputStream out = new FileOutputStream(new File(c.getFilesDir(), "card-actions.jsonl"), true)) {
            out.write((action.toString() + "\n").getBytes(StandardCharsets.UTF_8));
        }
    }

    static JSONObject findTask(JSONObject store, String id) {
        JSONArray tasks = store.optJSONArray("tasks");
        if (tasks == null) return null;
        for (int i = 0; i < tasks.length(); i++) {
            JSONObject t = tasks.optJSONObject(i);
            if (t != null && id.equals(t.optString("id"))) return t;
        }
        return null;
    }

    /** Ticks a task off (or back on), from the widget. */
    static synchronized void setDone(Context c, String taskId, boolean done) {
        try {
            if (MainActivity.alive) {
                JSONObject a = new JSONObject();
                a.put("SetDone", new JSONArray().put(taskId).put(done));
                handoff(c, a);
                pending.put(taskId, done);
                return;
            }
            JSONObject store = load(c);
            if (store == null) return;
            if (tick(store, taskId, done)) save(c, store);
        } catch (IOException | JSONException e) {
            android.util.Log.w("RustDo", "widget: couldn't tick off a task", e);
        }
    }

    /**
     * Store::set_done: ticks a task off or back on in `store`; a repeating one gets its next
     * one, and a chore its credit. Whether anything changed.
     */
    static boolean tick(JSONObject store, String taskId, boolean done) throws JSONException {
        JSONArray tasks = store.getJSONArray("tasks");
        for (int i = 0; i < tasks.length(); i++) {
            JSONObject t = tasks.getJSONObject(i);
            if (!taskId.equals(t.optString("id"))) continue;
            if (t.optBoolean("done") == done) return false;
            boolean chores = isChores(store, t.optString("list_id"));
            String me = myName(store);
            // Who's in the list, before this one's credit is noted.
            List<String> people = done && chores && t.optBoolean("take_turns") ? people(store, t.optString("list_id")) : null;
            t.put("done", done);
            t.put("completed_at", done ? now() : JSONObject.NULL);
            List<String> who = names(t, "assignee", "also_assigned");
            if (chores) {
                // The credit goes to whoever it's for, else to you.
                List<String> credit = new ArrayList<>();
                if (done && !who.isEmpty()) credit = who;
                else if (done && !me.isEmpty()) credit.add(me);
                setNames(t, "done_by", "done_by_also", credit);
            }
            if (!done) return true;
            JSONObject next = nextOccurrence(t);
            if (next == null) return true;
            if (people != null) {
                // Whoever is away when it's due next is passed over.
                String day = !next.isNull("due") ? next.optString("due") : !next.isNull("reminder") ? next.optString("reminder") 
                        : formatDate(nextDate(t.optString("recurrence"), parseDate(today()), t.optInt("repeat_every", 1), t.optInt("repeat_days", 0)));
                // Anyone's: whoever's after you.
                List<String> there = present(store, t.optString("list_id"), people, day, who);
                String after = who.isEmpty() ? nextInTurn(there, me) : null;
                List<String> turn = after != null ? Collections.singletonList(after) : nextPeople(there, who);
                if (turn != null) setNames(next, "assignee", "also_assigned", turn);
                JSONArray steps = next.optJSONArray("steps");
                for (int k = 0; steps != null && k < steps.length(); k++) {
                    JSONObject s = steps.optJSONObject(k);
                    if (s == null || s.optBoolean("keeps_person")) continue;
                    List<String> now = names(s, "assignee", "also_assigned");
                    List<String> moved = nextPeople(present(store, t.optString("list_id"), people, day, now), now);
                    if (moved != null) setNames(s, "assignee", "also_assigned", moved);
                }
            }
            noteGiven(t, next, me);
            // The completed one stops repeating.
            t.put("recurrence", "Never");
            insert(tasks, i, next);
            return true;
        }
        return false;
    }

    // ------------------------------------------------------------------ chores

    private static boolean isChores(JSONObject store, String list) {
        JSONArray lists = store.optJSONArray("lists");
        for (int i = 0; lists != null && i < lists.length(); i++) {
            JSONObject l = lists.optJSONObject(i);
            if (l != null && l.optBoolean("chores") && l.optString("id").equals(list)) return true;
        }
        return false;
    }

    private static String myName(JSONObject store) {
        JSONObject settings = store.optJSONObject("settings");
        return settings == null || settings.isNull("my_name") ? "" : settings.optString("my_name").trim();
    }

    private static int indexOf(List<String> names, String name) {
        for (int i = 0; i < names.size(); i++) if (names.get(i).equalsIgnoreCase(name.trim())) return i;
        return -1;
    }

    private static void addName(List<String> names, String name) {
        name = name.trim();
        if (!name.isEmpty() && indexOf(names, name) < 0) names.add(name);
    }

    /** The people in `first` and then `also`, each once (names_of). */
    private static List<String> names(JSONObject o, String first, String also) {
        List<String> out = new ArrayList<>();
        if (!o.isNull(first)) addName(out, o.optString(first));
        JSONArray more = o.optJSONArray(also);
        for (int i = 0; more != null && i < more.length(); i++) addName(out, more.optString(i));
        return out;
    }

    private static void setNames(JSONObject o, String first, String also, List<String> names) throws JSONException {
        o.remove(first);
        o.remove(also);
        if (!names.isEmpty()) o.put(first, names.get(0));
        if (names.size() > 1) o.put(also, new JSONArray(names.subList(1, names.size())));
    }

    /** Store::people: everyone in a chores list, and you, in alphabetical order. */
    private static List<String> people(JSONObject store, String list) {
        List<String> out = new ArrayList<>();
        JSONArray tasks = store.optJSONArray("tasks");
        for (int i = 0; tasks != null && i < tasks.length(); i++) {
            JSONObject t = tasks.optJSONObject(i);
            if (t == null || !list.equals(t.optString("list_id"))) continue;
            if (!t.isNull("assignee")) addName(out, t.optString("assignee"));
            if (!t.isNull("done_by")) addName(out, t.optString("done_by"));
            for (String n : names(t, "", "also_assigned")) addName(out, n);
            for (String n : names(t, "", "done_by_also")) addName(out, n);
            JSONArray steps = t.optJSONArray("steps");
            for (int k = 0; steps != null && k < steps.length(); k++) {
                JSONObject s = steps.optJSONObject(k);
                if (s == null) continue;
                if (!s.isNull("assignee")) addName(out, s.optString("assignee"));
                if (!s.isNull("done_by")) addName(out, s.optString("done_by"));
                for (String n : names(s, "", "also_assigned")) addName(out, n);
                for (String n : names(s, "", "done_by_also")) addName(out, n);
            }
        }
        addName(out, myName(store));
        out.sort((a, b) -> a.toLowerCase(Locale.ROOT).compareTo(b.toLowerCase(Locale.ROOT)));
        return out;
    }

    /** Store::present: `people` without those away on `day`, except who has it now. */
    private static List<String> present(JSONObject store, String list, List<String> people, String day, List<String> now) {
        JSONObject away = null;
        JSONArray lists = store.optJSONArray("lists");
        for (int i = 0; lists != null && i < lists.length(); i++) {
            JSONObject l = lists.optJSONObject(i);
            if (l != null && l.optString("id").equals(list)) away = l.optJSONObject("away");
        }
        if (away == null || day.length() < 10) return people;
        day = day.substring(0, 10);
        List<String> out = new ArrayList<>();
        for (String p : people) {
            boolean gone = false;
            for (java.util.Iterator<String> k = away.keys(); k.hasNext(); ) {
                String name = k.next();
                gone |= name.equalsIgnoreCase(p) && day.compareTo(away.optString(name)) < 0;
            }
            if (!gone || indexOf(now, p) >= 0) out.add(p);
        }
        return out;
    }

    /** Store::set_done: who passed the next one on (see src/nudge.rs). */
    private static void noteGiven(JSONObject t, JSONObject next, String me) throws JSONException {
        List<String> had = names(t, "assignee", "also_assigned");
        List<String> has = names(next, "assignee", "also_assigned");
        boolean moved = !had.equals(has), anyone = has.isEmpty();
        JSONArray a = t.optJSONArray("steps"), b = next.optJSONArray("steps");
        for (int k = 0; a != null && b != null && k < b.length(); k++) {
            List<String> n = names(b.getJSONObject(k), "assignee", "also_assigned");
            moved |= !names(a.getJSONObject(k), "assignee", "also_assigned").equals(n);
            anyone &= n.isEmpty();
        }
        next.remove("given");
        if (moved || !anyone) next.put("given", new JSONObject().put("by", me).put("at", now()).put(moved ? "turn" : "again", true));
    }

    /** next_in_turn: the person after `current` (nobody: the first); null with fewer than two. */
    private static String nextInTurn(List<String> people, String current) {
        if (people.size() < 2) return null;
        return people.get((indexOf(people, current) + 1) % people.size());
    }

    /** next_people_for: who's on it next time; null when it stays as it is. */
    private static List<String> nextPeople(List<String> people, List<String> current) {
        List<String> out = new ArrayList<>();
        boolean same = true;
        for (String c : current) {
            String n = nextInTurn(people, c);
            if (n == null || indexOf(out, n) >= 0) return null;
            out.add(n);
            same &= indexOf(current, n) >= 0;
        }
        // The same people (only the order changed): nothing moves on.
        return out.isEmpty() || (same && current.size() > 1) ? null : out;
    }

    /** A reminder was shown as a notification: don't show it again. */
    static synchronized void reminderFired(Context c, String taskId) {
        try {
            if (MainActivity.alive) {
                JSONObject a = new JSONObject();
                a.put("ReminderFired", taskId);
                handoff(c, a);
                return;
            }
            JSONObject store = load(c);
            if (store == null) return;
            JSONObject t = findTask(store, taskId);
            if (t == null || t.optBoolean("reminder_fired")) return;
            t.put("reminder_fired", true);
            save(c, store);
        } catch (IOException | JSONException e) {
            android.util.Log.w("RustDo", "reminders: couldn't mark a reminder as shown", e);
        }
    }

    private static void insert(JSONArray arr, int index, JSONObject item) throws JSONException {
        for (int j = arr.length(); j > index; j--) arr.put(j, arr.get(j - 1));
        arr.put(index, item);
    }

    // ------------------------------------------------------------------ repeats

    /** RustDo's Recurrence::next_after_every; null when it doesn't repeat. */
    static Calendar nextDate(String recurrence, Calendar from, int every) {
        return nextDate(recurrence, from, every, 0);
    }

    /** As Task::next_repeat: `days` = weekly on these days (bit 0 = Monday … bit 6 = Sunday). */
    static Calendar nextDate(String recurrence, Calendar from, int every, int days) {
        int n = Math.max(every, 1);
        Calendar d = (Calendar) from.clone();
        days &= 0x7f;
        if (recurrence.equals("Weekly") && days != 0) {
            Calendar week0 = monday(from);
            for (int i = 1; i <= 7 * n + 7; i++) {
                d.add(Calendar.DAY_OF_MONTH, 1);
                int wd = (d.get(Calendar.DAY_OF_WEEK) + 5) % 7; // Monday = 0
                long weeks = Math.round((monday(d).getTimeInMillis() - week0.getTimeInMillis()) / (7 * 86400000.0));
                if ((days & (1 << wd)) != 0 && weeks % n == 0) return d;
            }
            return null;
        }
        switch (recurrence) {
            case "Daily": d.add(Calendar.DAY_OF_MONTH, n); return d;
            case "Weekly": d.add(Calendar.DAY_OF_MONTH, 7 * n); return d;
            case "Monthly": d.add(Calendar.MONTH, n); return d;
            case "Yearly": d.add(Calendar.YEAR, n); return d;
            case "Weekdays":
                do { d.add(Calendar.DAY_OF_MONTH, 1); }
                while (d.get(Calendar.DAY_OF_WEEK) == Calendar.SATURDAY || d.get(Calendar.DAY_OF_WEEK) == Calendar.SUNDAY);
                return d;
            default: return null;
        }
    }

    /** The Monday of `c`'s week, at midnight. */
    private static Calendar monday(Calendar c) {
        Calendar m = (Calendar) c.clone();
        m.set(Calendar.HOUR_OF_DAY, 0);
        m.set(Calendar.MINUTE, 0);
        m.set(Calendar.SECOND, 0);
        m.set(Calendar.MILLISECOND, 0);
        m.add(Calendar.DAY_OF_MONTH, -((m.get(Calendar.DAY_OF_WEEK) + 5) % 7));
        return m;
    }

    private static Calendar parseDate(String s) {
        if (s == null || s.length() < 10) return null;
        try {
            Calendar c = Calendar.getInstance();
            c.clear();
            c.set(Integer.parseInt(s.substring(0, 4)), Integer.parseInt(s.substring(5, 7)) - 1, Integer.parseInt(s.substring(8, 10)));
            return c;
        } catch (NumberFormatException e) {
            return null;
        }
    }

    private static String formatDate(Calendar c) {
        return String.format(Locale.ROOT, "%04d-%02d-%02d", c.get(Calendar.YEAR), c.get(Calendar.MONTH) + 1, c.get(Calendar.DAY_OF_MONTH));
    }

    /** Task::is_upcoming: a repeating chore its chores list leaves out until it's close to due. */
    static boolean isUpcoming(JSONObject store, JSONObject t, String today) {
        if (t.optString("recurrence", "Never").equals("Never") || today.equals(t.optString("my_day"))) return false;
        JSONObject settings = store.optJSONObject("settings");
        int days = t.has("show_before") ? t.optInt("show_before", -1) : settings == null ? -1 : settings.optInt("chores_ahead", -1);
        if (days < 0) return false;
        if (!isChores(store, t.optString("list_id"))) return false;
        Calendar reminder = t.isNull("reminder") ? null : parseDate(t.optString("reminder"));
        Calendar due = t.isNull("due") ? reminder : parseDate(t.optString("due"));
        Calendar now = parseDate(today);
        if (due == null || now == null) return false;
        if (reminder != null && !reminder.after(now)) return false;
        return due.after(now) && Math.round((due.getTimeInMillis() - now.getTimeInMillis()) / 86_400_000.0) > days;
    }

    /** The next one of a repeating task that was just completed (Store::set_done). */
    static JSONObject nextOccurrence(JSONObject t) throws JSONException {
        String recurrence = t.optString("recurrence", "Never");
        if (recurrence.equals("Never")) return null;
        String due = t.isNull("due") ? null : t.optString("due", null);
        String reminder = t.isNull("reminder") ? null : t.optString("reminder", null);
        Calendar base = parseDate(due != null ? due : reminder);
        // "Count from when it's done": from today, not from its due date.
        boolean fromDone = t.optBoolean("repeat_from_done");
        if (base == null || fromDone) base = parseDate(today());
        Calendar next = nextDate(recurrence, base, t.optInt("repeat_every", 1), t.optInt("repeat_days", 0));
        if (next == null) return null;
        long shiftDays = Math.round((next.getTimeInMillis() - base.getTimeInMillis()) / 86_400_000.0);

        JSONObject n = new JSONObject(t.toString());
        n.put("id", UUID.randomUUID().toString());
        n.put("done", false);
        n.put("completed_at", JSONObject.NULL);
        n.put("created", now());
        n.put("my_day", JSONObject.NULL);
        n.put("reminder_fired", false);
        n.remove("done_by");
        n.remove("done_by_also");
        if (due != null || fromDone) n.put("due", formatDate(next));
        if (reminder != null && reminder.length() >= 10) {
            Calendar r = parseDate(reminder);
            if (r != null) {
                if (fromDone) r = next;
                else r.add(Calendar.DAY_OF_MONTH, (int) shiftDays);
                n.put("reminder", formatDate(r) + reminder.substring(10));
            }
        }
        JSONArray steps = n.optJSONArray("steps");
        if (steps != null) {
            for (int i = 0; i < steps.length(); i++) {
                JSONObject s = steps.optJSONObject(i);
                if (s != null) {
                    s.put("id", UUID.randomUUID().toString());
                    s.put("done", false);
                    s.remove("done_by");
                    s.remove("done_by_also");
                    s.remove("done_at");
                }
            }
        }
        return n;
    }
}
