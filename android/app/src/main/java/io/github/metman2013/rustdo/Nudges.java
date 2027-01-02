package io.github.metman2013.rustdo;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.os.Build;
import android.util.Log;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.Calendar;
import java.util.Locale;

/**
 * Nudges while RustDo is closed (see src/nudge.rs): about every 15 minutes Android runs this
 * job, which asks for the shared lists' changes and shows what someone gave you. An alarm
 * brings the morning summary. The asking and working out is RustDo's own code; nothing goes
 * through a push service.
 */
public class Nudges extends JobService {
    private static final int JOB = 1;
    private static final String CHANNEL = "nudges";
    private static final String MORNING = "io.github.metman2013.rustdo.MORNING";

    /** What to show, as JSON ([{key, title, body}]). */
    private static native String look(String tasks, String locale, boolean lists, boolean summary);

    /** Sets or clears the job and the alarm, to match RustDo's settings. */
    static synchronized void schedule(Context c) {
        try {
            set(c);
        } catch (RuntimeException e) {
            // Android said no: RustDo works without its background check.
            Log.w(MainActivity.TAG, "nudges: couldn't schedule", e);
        }
    }

    private static void set(Context c) {
        JSONObject store = TaskStore.load(c);
        JSONObject settings = store == null ? null : store.optJSONObject("settings");
        JobScheduler jobs = c.getSystemService(JobScheduler.class);
        if (jobs != null) {
            boolean shares = store != null && store.optJSONArray("shares") != null && store.optJSONArray("shares").length() > 0;
            boolean on = shares && settings != null && settings.optBoolean("nudges", true) && !settings.optString("my_name").trim().isEmpty();
            boolean set = false;
            for (JobInfo j : jobs.getAllPendingJobs()) set |= j.getId() == JOB;
            if (on && !set) {
                jobs.schedule(new JobInfo.Builder(JOB, new ComponentName(c, Nudges.class))
                        .setPeriodic(15 * 60_000L)
                        .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                        .setPersisted(true)
                        .build());
            } else if (!on && set) {
                jobs.cancel(JOB);
            }
        }
        AlarmManager am = c.getSystemService(AlarmManager.class);
        if (am == null) return;
        PendingIntent alarm = PendingIntent.getBroadcast(c, 0, new Intent(c, Morning.class).setAction(MORNING),
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        long at = settings == null || settings.isNull("morning") ? -1 : next(settings.optString("morning"), Calendar.getInstance());
        if (at < 0) {
            am.cancel(alarm);
        } else if (Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()) {
            am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarm);
        } else {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarm);
        }
    }

    /** The next time it's `time` ("07:30:00") after `now`, in ms; -1 if that's no time. */
    static long next(String time, Calendar now) {
        try {
            Calendar at = (Calendar) now.clone();
            at.set(Calendar.HOUR_OF_DAY, Integer.parseInt(time.substring(0, 2)));
            at.set(Calendar.MINUTE, Integer.parseInt(time.substring(3, 5)));
            at.set(Calendar.SECOND, 0);
            at.set(Calendar.MILLISECOND, 0);
            if (!at.after(now)) at.add(Calendar.DAY_OF_MONTH, 1);
            return at.getTimeInMillis();
        } catch (NumberFormatException | StringIndexOutOfBoundsException e) {
            return -1;
        }
    }

    @Override
    public boolean onStartJob(JobParameters params) {
        // On screen, RustDo sees the changes itself.
        if (MainActivity.resumed) return false;
        new Thread(() -> {
            try {
                show(this, true, false);
            } finally {
                jobFinished(params, false);
            }
        }).start();
        return true;
    }

    @Override
    public boolean onStopJob(JobParameters params) {
        return false; // the next one comes anyway
    }

    /** It's time for the morning summary. */
    public static class Morning extends BroadcastReceiver {
        @Override
        public void onReceive(Context c, Intent intent) {
            PendingResult result = goAsync();
            new Thread(() -> {
                try {
                    show(c, !MainActivity.resumed, true);
                    schedule(c);
                } finally {
                    result.finish();
                }
            }).start();
        }
    }

    private static synchronized void show(Context c, boolean lists, boolean summary) {
        JSONArray found;
        try {
            System.loadLibrary("rustdo");
            found = new JSONArray(look(TaskStore.file(c).getPath(), Locale.getDefault().toLanguageTag(), lists, summary));
        } catch (JSONException | UnsatisfiedLinkError e) {
            Log.w(MainActivity.TAG, "nudges: couldn't look", e);
            return;
        }
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        if (nm == null || found.length() == 0) return;
        if (Build.VERSION.SDK_INT >= 26 && nm.getNotificationChannel(CHANNEL) == null) {
            nm.createNotificationChannel(new NotificationChannel(CHANNEL, c.getString(R.string.nudges), NotificationManager.IMPORTANCE_DEFAULT));
        }
        for (int i = 0; i < found.length(); i++) {
            JSONObject n = found.optJSONObject(i);
            if (n == null) continue;
            int id = n.optString("key").hashCode();
            Intent open = new Intent(c, MainActivity.class).setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
            PendingIntent tap = PendingIntent.getActivity(c, id, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
            Notification.Builder b = Build.VERSION.SDK_INT >= 26 ? new Notification.Builder(c, CHANNEL) : new Notification.Builder(c);
            b.setSmallIcon(R.drawable.ic_notification)
                    .setContentTitle(n.optString("title"))
                    .setContentText(n.optString("body"))
                    .setStyle(new Notification.BigTextStyle().bigText(n.optString("body")))
                    .setContentIntent(tap)
                    .setAutoCancel(true);
            try {
                nm.notify(id, b.build());
            } catch (SecurityException e) {
                return; // no permission to notify
            }
        }
    }
}
