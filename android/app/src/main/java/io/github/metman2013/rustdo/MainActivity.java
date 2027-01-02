package io.github.metman2013.rustdo;

import android.Manifest;
import android.app.AlarmManager;
import android.app.NativeActivity;
import android.app.NotificationManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.media.ExifInterface;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.MediaStore;
import android.provider.Settings;
import android.util.Log;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;

/**
 * RustDo's activity: the Rust app (librustdo.so, through NativeActivity), plus the few
 * things a NativeActivity can't do alone. The Rust side calls the public methods here
 * through JNI (src/platform.rs).
 */
public class MainActivity extends NativeActivity {
    /** RustDo's own process has the app running: it owns tasks.json (see TaskStore). */
    static volatile boolean alive;
    /** RustDo is on screen: it shows reminders itself. */
    static volatile boolean resumed;

    static final String TAG = "RustDo";
    private static final int PICK_PHOTO = 4711;
    private static final int ASK_NOTIFICATIONS = 4712;
    private static final int PICK_FILE = 4713;
    /** Longest side of a picked photo, in pixels. */
    private static final int MAX_SIDE = 1920;

    // The file picker's answer (same codes); the file is copied to pickedFilePath().
    private volatile int fileState = 2;
    private volatile String fileName = "";

    // The photo picker's answer: 0 waiting, 1 a photo, 2 cancelled, 3 failed.
    private volatile int pickState = 2;
    private volatile byte[] picked;

    // A RustDo link the app was opened with (rustdo.app/join#… or /sync#…), until Rust takes it.
    private volatile String link;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        Log.i(TAG, "onCreate (restoring: " + (savedInstanceState != null) + ")");
        alive = true;
        // Not when Android brings RustDo back: the link was handled the first time.
        if (savedInstanceState == null) {
            keepLink(getIntent());
        }
        super.onCreate(savedInstanceState);
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        keepLink(intent);
    }

    private void keepLink(Intent intent) {
        if (intent != null && Intent.ACTION_VIEW.equals(intent.getAction()) && intent.getData() != null) {
            link = intent.getData().toString();
            Log.i(TAG, "opened from a RustDo link");
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        Log.i(TAG, "onResume");
        resumed = true;
    }

    @Override
    protected void onPause() {
        Log.i(TAG, "onPause");
        resumed = false;
        super.onPause();
        // Leaving RustDo: the widget and the scheduled reminders catch up with any changes.
        new Thread(this::refresh).start();
    }

    @Override
    protected void onStop() {
        super.onStop();
        // Left RustDo (not just for the photo or file picker): an automatic update that's
        // downloaded goes in now, since installing closes the app.
        if (pickState != 0 && fileState != 0 && !isChangingConfigurations()) {
            Updater.installPending(getApplicationContext());
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        Log.i(TAG, "window focus: " + hasFocus);
        super.onWindowFocusChanged(hasFocus);
    }

    @Override
    protected void onDestroy() {
        Log.i(TAG, "onDestroy");
        alive = false;
        super.onDestroy();
    }

    // ------------------------------------------------------------------ called from Rust

    /** The link RustDo was opened with, once (then null). */
    public String takeLink() {
        String l = link;
        link = null;
        return l;
    }

    // ------------------------------------------------------------------ keyboard (see Ime)

    /** Registered by Rust: the keyboard edited the text, draw a new frame. */
    static native void imeChanged();

    /** A text box was selected: the keyboard edits `text` (positions in UTF-16 units). */
    public void imeStart(String text, int start, int end, boolean multiline) {
        Ime.start(this, text, start, end, multiline);
    }

    /** RustDo changed the text or cursor itself (ignored if the keyboard edited since `seen`). */
    public void imeSet(String text, int start, int end, int seen) {
        Ime.set(this, text, start, end, seen);
    }

    /** No text box selected: hide the keyboard. */
    public void imeStop() {
        Ime.stop(this);
    }

    /** Show the keyboard again for the selected text box. */
    public void imeShow() {
        Ime.show(this);
    }

    /** The keyboard's latest "version\nstart\nend\ntext" if it changed since `seen`, else null. */
    public String imeTake(int seen) {
        return Ime.take(seen);
    }

    // ------------------------------------------------------------------ updates (see Updater)

    /** Whether this build can update itself (the APK from GitHub, not Google Play's). */
    public boolean updateSupported() {
        return Updater.supported(this);
    }

    /** Whether you've let RustDo install apps (Android's "Install unknown apps"). */
    public boolean updateAllowed() {
        return Updater.allowed(this);
    }

    /** Opens Android's "Install unknown apps" page for RustDo. */
    public void openUpdateSettings() {
        runOnUiThread(() -> Updater.openSettings(this));
    }

    /** Installs the downloaded update now ("Install update" was tapped). */
    public boolean installUpdate(String path, String version) {
        Updater.clearPending(this);
        return Updater.install(getApplicationContext(), path, version);
    }

    /** Automatic updates: install this one when you leave RustDo. */
    public void setPendingUpdate(String path, String version) {
        Updater.setPending(this, path, version);
    }

    /** Why the last update didn't go in, once ("" if it did, or there was none). */
    public String takeUpdateError() {
        return Updater.takeError(this);
    }

    /** The Rust app saved tasks.json. (Off the app's thread: it shouldn't wait for this.) */
    public void dataChanged() {
        new Thread(this::refresh).start();
    }

    private void refresh() {
        TaskStore.clearPending();
        TasksWidget.refreshAll(this);
        Reminders.reschedule(this);
        Nudges.schedule(this);
    }

    /** Whether Android lets RustDo show notifications (Android 13+ asks; anyone can turn them off). */
    public boolean notificationsAllowed() {
        if (Build.VERSION.SDK_INT >= 33
                && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            return false;
        }
        NotificationManager nm = getSystemService(NotificationManager.class);
        return nm == null || nm.areNotificationsEnabled();
    }

    /**
     * Asks for permission to notify (a reminder was just set, or the button in Settings).
     * Only while RustDo is on screen; once Android stops asking, opens RustDo's
     * notification settings instead (from Settings only).
     */
    public void askNotifications(boolean fromSettings) {
        runOnUiThread(() -> {
            if (!resumed || notificationsAllowed()) return;
            SharedPreferences prefs = getSharedPreferences("rustdo", MODE_PRIVATE);
            boolean asked = prefs.getBoolean("asked_notifications", false);
            boolean canAsk = Build.VERSION.SDK_INT >= 33
                    && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
                    && (!asked || shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS));
            if (canAsk) {
                prefs.edit().putBoolean("asked_notifications", true).apply();
                requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, ASK_NOTIFICATIONS);
            } else if (fromSettings && Build.VERSION.SDK_INT >= 26) {
                openSettings(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, getPackageName()));
            }
        });
    }

    /** Whether reminders can go off on the minute ("Alarms & reminders", Android 12+). */
    public boolean exactAlarmsAllowed() {
        if (Build.VERSION.SDK_INT < 31) return true;
        AlarmManager am = getSystemService(AlarmManager.class);
        return am == null || am.canScheduleExactAlarms();
    }

    /** Opens Android's "Alarms & reminders" page for RustDo. */
    public void openExactAlarmSettings() {
        if (Build.VERSION.SDK_INT < 31) return;
        runOnUiThread(() -> openSettings(new Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:" + getPackageName()))));
    }

    private void openSettings(Intent intent) {
        try {
            startActivity(intent);
        } catch (RuntimeException e) {
            startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + getPackageName())));
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == ASK_NOTIFICATIONS) new Thread(this::refresh).start();
    }

    /** Opens Android's photo picker (no permission needed). */
    public boolean pickPhoto() {
        pickState = 0;
        picked = null;
        runOnUiThread(() -> {
            Intent intent;
            if (Build.VERSION.SDK_INT >= 33) {
                intent = new Intent(MediaStore.ACTION_PICK_IMAGES);
            } else {
                intent = new Intent(Intent.ACTION_GET_CONTENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
            }
            intent.setType("image/*");
            try {
                startActivityForResult(intent, PICK_PHOTO);
            } catch (RuntimeException e) {
                pickState = 3;
            }
        });
        return true;
    }

    /** Opens Android's file picker (imports and backups). No permission needed. */
    public boolean pickFile() {
        fileState = 0;
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
            try {
                startActivityForResult(intent, PICK_FILE);
            } catch (RuntimeException e) {
                fileState = 3;
            }
        });
        return true;
    }

    public int pickedFileState() {
        return fileState;
    }

    /** Where the picked file was copied (RustDo's cache; RustDo deletes it when done). */
    public String pickedFilePath() {
        return new java.io.File(getCacheDir(), "picked-file").getPath();
    }

    public String pickedFileName() {
        return fileName;
    }

    /** RustDo has the file: back to "nothing picked". */
    public void pickedFileTaken() {
        fileState = 2;
    }

    private void copyPicked(Uri uri) {
        String name = "";
        try (android.database.Cursor c = getContentResolver().query(uri, new String[] {android.provider.OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) name = c.getString(0);
        } catch (RuntimeException ignored) {
            // No name: the import goes by the contents.
        }
        try (InputStream in = getContentResolver().openInputStream(uri);
                java.io.OutputStream out = new java.io.FileOutputStream(pickedFilePath())) {
            if (in == null) throw new IOException("no data");
            byte[] buf = new byte[64 * 1024];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            fileName = name == null ? "" : name;
            fileState = 1;
        } catch (IOException | RuntimeException e) {
            Log.w(TAG, "couldn't copy the picked file", e);
            fileState = 3;
        }
    }

    public int pickedPhotoState() {
        return pickState;
    }

    /** The picked photo as a JPEG, once. */
    public byte[] takePickedPhoto() {
        byte[] b = picked;
        picked = null;
        pickState = 2;
        return b;
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == PICK_FILE) {
            Uri file = data != null ? data.getData() : null;
            if (resultCode != RESULT_OK || file == null) {
                fileState = 2;
            } else {
                new Thread(() -> copyPicked(file)).start();
            }
            return;
        }
        if (requestCode != PICK_PHOTO) return;
        Uri uri = data != null ? data.getData() : null;
        if (resultCode != RESULT_OK || uri == null) {
            pickState = 2;
            return;
        }
        new Thread(() -> {
            try {
                picked = shrink(uri);
                pickState = picked != null ? 1 : 3;
            } catch (IOException | RuntimeException e) {
                pickState = 3;
            }
        }).start();
    }

    /** Reads the photo at most MAX_SIDE pixels long, the right way up, as a JPEG. */
    private byte[] shrink(Uri uri) throws IOException {
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        try (InputStream in = getContentResolver().openInputStream(uri)) {
            BitmapFactory.decodeStream(in, null, bounds);
        }
        int sample = 1;
        while (Math.max(bounds.outWidth, bounds.outHeight) / (sample * 2) >= MAX_SIDE) sample *= 2;
        BitmapFactory.Options opts = new BitmapFactory.Options();
        opts.inSampleSize = sample;
        Bitmap bmp;
        try (InputStream in = getContentResolver().openInputStream(uri)) {
            bmp = BitmapFactory.decodeStream(in, null, opts);
        }
        if (bmp == null) return null;
        int degrees = 0;
        try (InputStream in = getContentResolver().openInputStream(uri)) {
            int o = new ExifInterface(in).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL);
            degrees = o == ExifInterface.ORIENTATION_ROTATE_90 ? 90 : o == ExifInterface.ORIENTATION_ROTATE_180 ? 180 : o == ExifInterface.ORIENTATION_ROTATE_270 ? 270 : 0;
        } catch (IOException | RuntimeException ignored) {
            // No EXIF: leave it as it is.
        }
        float scale = Math.min(1f, (float) MAX_SIDE / Math.max(bmp.getWidth(), bmp.getHeight()));
        if (degrees != 0 || scale < 1f) {
            Matrix m = new Matrix();
            m.postScale(scale, scale);
            m.postRotate(degrees);
            bmp = Bitmap.createBitmap(bmp, 0, 0, bmp.getWidth(), bmp.getHeight(), m, true);
        }
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        bmp.compress(Bitmap.CompressFormat.JPEG, 88, out);
        return out.toByteArray();
    }
}
