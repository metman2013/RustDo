package io.github.metman2013.rustdo;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.widget.RemoteViews;

import org.json.JSONArray;
import org.json.JSONObject;

/**
 * The home-screen (and, where Android allows it, lock-screen) widget: My Day, Important or
 * one list, with a tick for each task. ‹ and › flip through them; tapping the title opens
 * RustDo there; "+" opens it to add.
 */
public class TasksWidget extends AppWidgetProvider {
    static final String ACTION_TICK = "io.github.metman2013.rustdo.TICK";
    /** ‹ or ›: show the previous (-1) or next (+1) of My Day, Important and the lists. */
    static final String ACTION_SWITCH = "io.github.metman2013.rustdo.SWITCH";
    static final String MY_DAY = "myday";
    static final String IMPORTANT = "important";

    static String view(Context c, int widgetId) {
        return prefs(c).getString("widget_" + widgetId, MY_DAY);
    }

    static void setView(Context c, int widgetId, String view) {
        // commit, not apply: the widget is redrawn right after, possibly by another thread.
        prefs(c).edit().putString("widget_" + widgetId, view).commit();
    }

    private static SharedPreferences prefs(Context c) {
        return c.getSharedPreferences("rustdo", Context.MODE_PRIVATE);
    }

    /** The widget's heading: "My Day", "Important", or the list's name. */
    static String title(Context c, String view, JSONObject store) {
        if (MY_DAY.equals(view)) return c.getString(R.string.my_day);
        if (IMPORTANT.equals(view)) return c.getString(R.string.important);
        JSONArray lists = store == null ? null : store.optJSONArray("lists");
        if (lists != null) {
            for (int i = 0; i < lists.length(); i++) {
                JSONObject l = lists.optJSONObject(i);
                if (l != null && view.equals("list:" + l.optString("id"))) return l.optString("name");
            }
        }
        return c.getString(R.string.app_name);
    }

    /** What the arrows go through: My Day, Important, then each list in RustDo's order. */
    static java.util.List<String> views(JSONObject store) {
        java.util.List<String> out = new java.util.ArrayList<>();
        out.add(MY_DAY);
        out.add(IMPORTANT);
        JSONArray lists = store == null ? null : store.optJSONArray("lists");
        if (lists != null) {
            for (int i = 0; i < lists.length(); i++) {
                JSONObject l = lists.optJSONObject(i);
                if (l != null && !l.optString("id").isEmpty()) out.add("list:" + l.optString("id"));
            }
        }
        return out;
    }

    /** Moves a widget `step` places along (wrapping round) and redraws it. */
    static void step(Context c, int widgetId, int step) {
        JSONObject store = TaskStore.load(c);
        java.util.List<String> all = views(store);
        int at = Math.max(0, all.indexOf(view(c, widgetId)));
        int n = all.size();
        String next = all.get(((at + step) % n + n) % n);
        setView(c, widgetId, next);
        AppWidgetManager m = AppWidgetManager.getInstance(c);
        update(c, m, widgetId);
        if (!builtRows()) {
            m.notifyAppWidgetViewDataChanged(new int[] {widgetId}, R.id.widget_list);
            // The heading on its own as well, last: some home screens keep the old one from
            // the full redraw above (as they did when a widget was first placed).
            updateTitle(c, widgetId, next, store);
        }
    }

    /**
     * Whether the rows go with the widget itself (Android 12's RemoteCollectionItems), in one
     * update with the title, instead of from TasksWidgetService. Google's Android 16 doesn't
     * redraw a widget properly when it's updated and then told its rows changed (the title
     * stayed put on a Pixel); built rows avoid that. Samsung's home screen keeps the service,
     * which works there.
     */
    static boolean builtRows() {
        return android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.S
                && !"samsung".equalsIgnoreCase(android.os.Build.MANUFACTURER);
    }

    /** At most this many rows when they're built with the widget (one update carries them all). */
    private static final int MAX_ROWS = 100;

    private static PendingIntent switchIntent(Context c, int widgetId, int step) {
        Intent i = new Intent(c, TasksWidget.class).setAction(ACTION_SWITCH)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
                .putExtra("step", step);
        // Its own request code per widget and arrow, so each keeps its own extras.
        return PendingIntent.getBroadcast(c, widgetId * 4 + (step < 0 ? 1 : 2), i, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }

    /** Sets just the heading, from the same moment the rows were read (see the factory). */
    static void updateTitle(Context c, int widgetId, String view, JSONObject store) {
        // Only if it's still what the widget shows (a redraw for an earlier view can finish
        // after the arrows moved on).
        if (!view.equals(view(c, widgetId))) return;
        RemoteViews rv = new RemoteViews(c.getPackageName(), R.layout.widget);
        String title = title(c, view, store);
        rv.setTextViewText(R.id.widget_title, title);
        rv.setContentDescription(R.id.widget_title, title);
        AppWidgetManager.getInstance(c).partiallyUpdateAppWidget(widgetId, rv);
    }

    static void refreshAll(Context c) {
        AppWidgetManager m = AppWidgetManager.getInstance(c);
        int[] ids = m.getAppWidgetIds(new ComponentName(c, TasksWidget.class));
        if (ids.length == 0) return;
        for (int id : ids) update(c, m, id);
        if (!builtRows()) m.notifyAppWidgetViewDataChanged(ids, R.id.widget_list);
    }

    static void update(Context c, AppWidgetManager m, int widgetId) {
        String view = view(c, widgetId);
        RemoteViews rv = new RemoteViews(c.getPackageName(), R.layout.widget);
        JSONObject store = TaskStore.load(c);
        String title = title(c, view, store);
        rv.setTextViewText(R.id.widget_title, title);
        rv.setContentDescription(R.id.widget_title, title);

        // Opens RustDo on what this widget shows (rustdo://open/myday, /important or
        // /list/<id>, read by the Rust app
        // like a shared-list link). One PendingIntent per widget: each opens its own view.
        Intent open = new Intent(Intent.ACTION_VIEW, Uri.parse("rustdo://open/" + view.replace(':', '/')), c, MainActivity.class)
                .setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        PendingIntent openPi = PendingIntent.getActivity(c, widgetId, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        rv.setOnClickPendingIntent(R.id.widget_title, openPi);
        rv.setOnClickPendingIntent(R.id.widget_add, openPi);
        rv.setOnClickPendingIntent(R.id.widget_prev, switchIntent(c, widgetId, -1));
        rv.setOnClickPendingIntent(R.id.widget_next, switchIntent(c, widgetId, 1));

        if (builtRows()) {
            RemoteViews.RemoteCollectionItems.Builder items = new RemoteViews.RemoteCollectionItems.Builder()
                    .setHasStableIds(true)
                    .setViewTypeCount(1);
            int n = 0;
            for (TasksWidgetService.Row r : TasksWidgetService.rows(c, view, store)) {
                if (n++ >= MAX_ROWS) break;
                items.addItem(r.id.hashCode(), TasksWidgetService.rowView(c, r));
            }
            rv.setRemoteAdapter(R.id.widget_list, items.build());
        } else {
            Intent svc = new Intent(c, TasksWidgetService.class).putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId);
            svc.setData(Uri.parse(svc.toUri(Intent.URI_INTENT_SCHEME)));
            rv.setRemoteAdapter(R.id.widget_list, svc);
        }
        rv.setEmptyView(R.id.widget_list, R.id.widget_empty);

        // Rows fill in the task id; the template says what to do with it.
        Intent tick = new Intent(c, TasksWidget.class).setAction(ACTION_TICK);
        PendingIntent tickPi = PendingIntent.getBroadcast(c, widgetId, tick, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE);
        rv.setPendingIntentTemplate(R.id.widget_list, tickPi);
        m.updateAppWidget(widgetId, rv);
    }

    @Override
    public void onUpdate(Context c, AppWidgetManager m, int[] ids) {
        for (int id : ids) update(c, m, id);
        if (!builtRows()) m.notifyAppWidgetViewDataChanged(ids, R.id.widget_list);
    }

    @Override
    public void onDeleted(Context c, int[] ids) {
        SharedPreferences.Editor e = prefs(c).edit();
        for (int id : ids) e.remove("widget_" + id);
        e.apply();
    }

    @Override
    public void onReceive(Context c, Intent intent) {
        if (ACTION_SWITCH.equals(intent.getAction())) {
            int widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID);
            int by = intent.getIntExtra("step", 1);
            if (widgetId == AppWidgetManager.INVALID_APPWIDGET_ID) return;
            PendingResult result = goAsync();
            new Thread(() -> {
                try {
                    step(c, widgetId, by);
                } finally {
                    result.finish();
                }
            }).start();
            return;
        }
        if (ACTION_TICK.equals(intent.getAction())) {
            String id = intent.getStringExtra("task");
            if (id == null) return;
            PendingResult result = goAsync();
            new Thread(() -> {
                try {
                    TaskStore.setDone(c, id, true);
                    refreshAll(c);
                    Reminders.reschedule(c);
                } finally {
                    result.finish();
                }
            }).start();
            return;
        }
        super.onReceive(c, intent);
    }
}
