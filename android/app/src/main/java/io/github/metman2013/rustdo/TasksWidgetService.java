package io.github.metman2013.rustdo;

import android.appwidget.AppWidgetManager;
import android.content.Context;
import android.content.Intent;
import android.widget.RemoteViews;
import android.widget.RemoteViewsService;

import org.json.JSONArray;
import org.json.JSONObject;

import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Date;
import java.util.List;
import java.util.Locale;

/** The widget's rows: the open tasks of its view, newest first. */
public class TasksWidgetService extends RemoteViewsService {
    @Override
    public RemoteViewsFactory onGetViewFactory(Intent intent) {
        return new Factory(getApplicationContext(), intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, 0));
    }

    static final class Row {
        final String id;
        final String title;
        final String due;
        final boolean overdue;

        Row(String id, String title, String due, boolean overdue) {
            this.id = id;
            this.title = title;
            this.due = due;
            this.overdue = overdue;
        }
    }

    private static final class Factory implements RemoteViewsFactory {
        private final Context c;
        private final int widgetId;
        private List<Row> rows = new ArrayList<>();

        Factory(Context c, int widgetId) {
            this.c = c;
            this.widgetId = widgetId;
        }

        @Override
        public void onCreate() {}

        @Override
        public void onDestroy() {}

        @Override
        public void onDataSetChanged() {
            JSONObject store = TaskStore.load(c);
            String view = TasksWidget.view(c, widgetId);
            rows = TasksWidgetService.rows(c, view, store);
            // The heading always matches the rows: some home screens keep a stale title from
            // when the widget was placed, before its list was chosen.
            TasksWidget.updateTitle(c, widgetId, view, store);
        }

        @Override
        public int getCount() {
            return rows.size();
        }

        @Override
        public RemoteViews getViewAt(int position) {
            if (position >= rows.size()) return new RemoteViews(c.getPackageName(), R.layout.widget_row);
            return rowView(c, rows.get(position));
        }

        @Override
        public RemoteViews getLoadingView() {
            return null;
        }

        @Override
        public int getViewTypeCount() {
            return 1;
        }

        @Override
        public long getItemId(int position) {
            return position < rows.size() ? rows.get(position).id.hashCode() : position;
        }

        @Override
        public boolean hasStableIds() {
            return true;
        }
    }

    /** The open tasks of a view, newest first. */
    static List<Row> rows(Context c, String view, JSONObject store) {
        List<Row> out = new ArrayList<>();
        List<JSONObject> tasks = new ArrayList<>();
        JSONArray all = store == null ? null : store.optJSONArray("tasks");
        String today = TaskStore.today();
        if (all != null) {
            for (int i = 0; i < all.length(); i++) {
                JSONObject t = all.optJSONObject(i);
                if (t == null) continue;
                Boolean pending = TaskStore.pendingDone(t.optString("id"));
                boolean done = pending != null ? pending : t.optBoolean("done");
                if (done) continue;
                boolean in;
                if (TasksWidget.MY_DAY.equals(view)) {
                    in = today.equals(t.optString("my_day"));
                } else if (TasksWidget.IMPORTANT.equals(view)) {
                    in = t.optBoolean("important");
                } else {
                    in = view.equals("list:" + t.optString("list_id")) && !TaskStore.isUpcoming(store, t, today);
                }
                if (in) tasks.add(t);
            }
        }
        tasks.sort((a, b) -> b.optString("created").compareTo(a.optString("created")));
        if (isShopping(store, view)) {
            shopping(c, view.substring("list:".length()), tasks, out);
            return out;
        }
        for (JSONObject t : tasks) {
            String due = t.isNull("due") ? null : t.optString("due", null);
            out.add(new Row(t.optString("id"), label(t), due == null ? null : dueText(c, due, today), due != null && due.compareTo(today) < 0));
        }
        return out;
    }

    /** Task::label: its title, with the quantity of something to buy. */
    private static String label(JSONObject t) {
        String quantity = t.isNull("quantity") ? "" : t.optString("quantity").trim();
        return quantity.isEmpty() ? t.optString("title") : t.optString("title") + " (" + quantity + ")";
    }

    private static boolean isShopping(JSONObject store, String view) {
        JSONArray lists = store == null ? null : store.optJSONArray("lists");
        for (int i = 0; lists != null && i < lists.length(); i++) {
            JSONObject l = lists.optJSONObject(i);
            if (l != null && view.equals("list:" + l.optString("id"))) return l.optBoolean("shopping");
        }
        return false;
    }

    /** src/shopping.rs: a list's open items by aisle, as JSON ([[id, aisle]]). */
    private static native String byAisle(String tasks, String list, String locale);

    /** A shopping list's rows: by aisle as in RustDo, each with its aisle's name. */
    private static void shopping(Context c, String list, List<JSONObject> tasks, List<Row> out) {
        List<JSONObject> left = new ArrayList<>(tasks);
        try {
            System.loadLibrary("rustdo");
            JSONArray order = new JSONArray(byAisle(TaskStore.file(c).getPath(), list, Locale.getDefault().toLanguageTag()));
            for (int i = 0; i < order.length(); i++) {
                JSONArray item = order.getJSONArray(i);
                for (JSONObject t : tasks) {
                    if (!t.optString("id").equals(item.getString(0))) continue;
                    out.add(new Row(t.optString("id"), label(t), item.getString(1), false));
                    left.remove(t);
                }
            }
        } catch (org.json.JSONException | UnsatisfiedLinkError e) {
            android.util.Log.w(MainActivity.TAG, "widget: no aisles", e);
        }
        for (JSONObject t : left) out.add(new Row(t.optString("id"), label(t), null, false));
    }

    /** "Today", "Tomorrow", or a short date. */
    private static String dueText(Context c, String due, String today) {
        if (due.equals(today)) return c.getString(R.string.today);
        Calendar t = Calendar.getInstance();
        t.add(Calendar.DAY_OF_MONTH, 1);
        if (due.equals(new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT).format(t.getTime()))) return c.getString(R.string.tomorrow);
        try {
            Date d = new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT).parse(due);
            return android.text.format.DateFormat.getMediumDateFormat(c).format(d);
        } catch (java.text.ParseException e) {
            return due;
        }
    }

    /** One task's row: its title, due date and tick. */
    static RemoteViews rowView(Context c, Row r) {
        RemoteViews rv = new RemoteViews(c.getPackageName(), R.layout.widget_row);
        rv.setTextViewText(R.id.row_title, r.title);
        if (r.due != null) {
            rv.setTextViewText(R.id.row_due, r.due);
            rv.setTextColor(R.id.row_due, r.overdue ? 0xFFDC2626 : c.getColor(R.color.widget_weak));
            rv.setViewVisibility(R.id.row_due, android.view.View.VISIBLE);
        } else {
            rv.setViewVisibility(R.id.row_due, android.view.View.GONE);
        }
        rv.setContentDescription(R.id.row_tick, c.getString(R.string.mark_done) + ": " + r.title);
        rv.setOnClickFillInIntent(R.id.row_tick, new Intent().putExtra("task", r.id));
        return rv;
    }
}
