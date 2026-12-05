package io.github.metman2013.rustdo;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import android.util.Log;

import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * Updates RustDo from an APK it downloaded from its GitHub releases (the APK from
 * GitHub only: the Google Play build has no permission to install apps, and Play
 * updates it).
 *
 * Android installs it with PackageInstaller. Once RustDo has installed itself once
 * (Android 12 and later), later updates go in without a question; the first time, and on
 * older Android, Android asks "Do you want to update this app?". Android checks the APK
 * is signed with the same key as the installed app, or refuses it.
 *
 * An automatic update waits until you leave RustDo (installing closes it). If Android
 * still wants to ask, a notification does: "Tap to finish updating RustDo".
 */
public final class Updater {
    private static final String TAG = "RustDo";
    private static final String CHANNEL = "updates";
    private static final int NOTIFICATION = 0x5D0;
    private static final String PREFS = "rustdo_update";

    private Updater() {}

    /** Whether this build may install updates (the GitHub APK declares the permission). */
    static boolean supported(Context c) {
        try {
            PackageInfo info = c.getPackageManager().getPackageInfo(c.getPackageName(), PackageManager.GET_PERMISSIONS);
            if (info.requestedPermissions == null) return false;
            for (String p : info.requestedPermissions) {
                if ("android.permission.REQUEST_INSTALL_PACKAGES".equals(p)) return true;
            }
        } catch (PackageManager.NameNotFoundException e) {
            return false;
        }
        return false;
    }

    /** Whether you've allowed RustDo to install apps ("Install unknown apps"). */
    static boolean allowed(Context c) {
        if (!supported(c)) return false;
        if (Build.VERSION.SDK_INT < 26) return true;
        return c.getPackageManager().canRequestPackageInstalls();
    }

    /** Opens Android's "Install unknown apps" page for RustDo. */
    static void openSettings(Activity a) {
        if (Build.VERSION.SDK_INT < 26) return;
        try {
            Intent i = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + a.getPackageName()));
            a.startActivity(i);
        } catch (Exception e) {
            Log.w(TAG, "can't open the install settings: " + e);
        }
    }

    /** The downloaded update waiting to go in when you leave RustDo (automatic updates). */
    static void setPending(Context c, String path, String version) {
        prefs(c).edit().putString("pending", path).putString("version", version).apply();
    }

    static void clearPending(Context c) {
        prefs(c).edit().remove("pending").apply();
    }

    /** RustDo was left: put in a waiting automatic update, if there is one. */
    static void installPending(Context c) {
        SharedPreferences p = prefs(c);
        String path = p.getString("pending", null);
        if (path == null || !allowed(c)) return;
        p.edit().remove("pending").apply();
        install(c, path, p.getString("version", ""));
    }

    /**
     * Installs the APK at `path` (in RustDo's own files). True when Android took it; the
     * answer comes later (Android closes RustDo to update it).
     */
    static boolean install(Context c, String path, String version) {
        File apk = new File(path);
        if (!apk.isFile() || !allowed(c)) return false;
        PackageInstaller installer = c.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(c.getPackageName());
        params.setSize(apk.length());
        if (Build.VERSION.SDK_INT >= 31) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        }
        try {
            int id = installer.createSession(params);
            try (PackageInstaller.Session session = installer.openSession(id)) {
                try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("rustdo.apk", 0, apk.length())) {
                    byte[] buf = new byte[64 * 1024];
                    int n;
                    while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
                    session.fsync(out);
                }
                prefs(c).edit().putString("installing", version).apply();
                Intent done = new Intent(c, Result.class).setPackage(c.getPackageName());
                int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                PendingIntent pi = PendingIntent.getBroadcast(c, id, done, flags);
                session.commit(pi.getIntentSender());
            }
            Log.i(TAG, "update " + version + " handed to Android");
            return true;
        } catch (Exception e) {
            Log.w(TAG, "couldn't install the update: " + e);
            prefs(c).edit().putString("error", String.valueOf(e.getMessage())).apply();
            return false;
        }
    }

    /** What happened to the last install, once: "" (nothing to say) or Android's message. */
    static String takeError(Context c) {
        SharedPreferences p = prefs(c);
        String e = p.getString("error", "");
        if (!e.isEmpty()) p.edit().remove("error").apply();
        return e;
    }

    private static SharedPreferences prefs(Context c) {
        return c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    /** Android's answer to an install. */
    public static class Result extends BroadcastReceiver {
        @Override
        public void onReceive(Context c, Intent intent) {
            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                Intent confirm = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                if (confirm == null) return;
                confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                if (MainActivity.resumed) {
                    // On screen: Android's own "Update this app?" question, right away.
                    try {
                        c.startActivity(confirm);
                        return;
                    } catch (Exception e) {
                        Log.w(TAG, "can't show the install question: " + e);
                    }
                }
                showNotification(c, c.getString(R.string.update_tap_title), c.getString(R.string.update_tap_text),
                        PendingIntent.getActivity(c, 1, confirm, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE));
            } else if (status != PackageInstaller.STATUS_SUCCESS) {
                prefs(c).edit().remove("installing").apply();
                String msg = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE);
                Log.w(TAG, "update failed: " + status + " " + msg);
                // Cancelled by you: nothing to report.
                if (status != PackageInstaller.STATUS_FAILURE_ABORTED) {
                    prefs(c).edit().putString("error", msg == null ? ("status " + status) : msg).apply();
                }
            }
        }
    }

    /** RustDo was updated: say so, once (the update closed it). */
    public static class Replaced extends BroadcastReceiver {
        @Override
        public void onReceive(Context c, Intent intent) {
            if (!Intent.ACTION_MY_PACKAGE_REPLACED.equals(intent.getAction())) return;
            SharedPreferences p = prefs(c);
            String version = p.getString("installing", null);
            if (version == null) return;
            p.edit().remove("installing").apply();
            NotificationManager nm = c.getSystemService(NotificationManager.class);
            if (nm != null) nm.cancel(NOTIFICATION);
            Intent open = new Intent(c, MainActivity.class).setFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            showNotification(c, c.getString(R.string.update_done_title, version), c.getString(R.string.update_done_text),
                    PendingIntent.getActivity(c, 2, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE));
        }
    }

    private static void showNotification(Context c, String title, String text, PendingIntent tap) {
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        if (nm == null) return;
        if (Build.VERSION.SDK_INT >= 26 && nm.getNotificationChannel(CHANNEL) == null) {
            nm.createNotificationChannel(new NotificationChannel(CHANNEL, c.getString(R.string.updates), NotificationManager.IMPORTANCE_DEFAULT));
        }
        Notification.Builder b = Build.VERSION.SDK_INT >= 26 ? new Notification.Builder(c, CHANNEL) : new Notification.Builder(c);
        b.setSmallIcon(R.drawable.ic_notification)
                .setContentTitle(title)
                .setContentText(text)
                .setContentIntent(tap)
                .setAutoCancel(true);
        try {
            nm.notify(NOTIFICATION, b.build());
        } catch (SecurityException e) {
            // No permission to notify.
        }
    }
}
