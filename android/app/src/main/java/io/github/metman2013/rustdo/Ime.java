package io.github.metman2013.rustdo;

import android.app.Activity;
import android.content.Context;
import android.os.Build;
import android.text.InputType;
import android.text.Selection;
import android.text.SpannableStringBuilder;
import android.util.Log;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/**
 * The on-screen keyboard's text box. A NativeActivity on its own only gets key presses from
 * the keyboard, one letter at a time, so the keyboard can't see what you're typing: no
 * suggestions, no autocorrect, no swipe typing. This invisible view is a real text field
 * for the keyboard instead. It holds a copy of the text box selected in RustDo (the Rust
 * side keeps the two the same), the keyboard edits the copy, and Rust applies each edit
 * to its own text box.
 *
 * Positions here are in UTF-16 units, like all of Android's text; Rust converts.
 */
final class Ime {
    private static final String TAG = "RustDo";

    private Ime() {}

    /** The text box. Its fields are guarded by the view itself (UI thread vs. Rust's thread). */
    static final class Field extends View {
        final SpannableStringBuilder text = new SpannableStringBuilder();
        /** Counts the keyboard's edits, so Rust knows there's something new. */
        int version;
        boolean active;
        boolean multiline;

        Field(Context c) {
            super(c);
            setFocusable(true);
            setFocusableInTouchMode(true);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return active;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo out) {
            if (!active) return null;
            // "Short message": keyboards such as Gboard then show their emoji key
            // (instead of a comma) for tasks, lists and notes.
            out.inputType = InputType.TYPE_CLASS_TEXT
                    | InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE
                    | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
                    | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
                    | (multiline ? InputType.TYPE_TEXT_FLAG_MULTI_LINE : 0);
            out.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                    | (multiline ? EditorInfo.IME_FLAG_NO_ENTER_ACTION : EditorInfo.IME_ACTION_DONE);
            synchronized (this) {
                out.initialSelStart = Selection.getSelectionStart(text);
                out.initialSelEnd = Selection.getSelectionEnd(text);
                if (Build.VERSION.SDK_INT >= 30) out.setInitialSurroundingText(text);
            }
            return new Connection(this);
        }

        /** The keyboard changed the text or moved the cursor: tell it where things are, and Rust. */
        void edited() {
            int a, b, ca, cb;
            synchronized (this) {
                version++;
                a = Selection.getSelectionStart(text);
                b = Selection.getSelectionEnd(text);
                ca = BaseInputConnection.getComposingSpanStart(text);
                cb = BaseInputConnection.getComposingSpanEnd(text);
            }
            InputMethodManager imm = getContext().getSystemService(InputMethodManager.class);
            if (imm != null) imm.updateSelection(this, a, b, ca, cb);
            try {
                MainActivity.imeChanged();
            } catch (Throwable e) {
                // Not registered (Rust looks for changes while typing anyway).
            }
        }
    }

    /** What the keyboard calls. Every change to the text goes through here. */
    static final class Connection extends BaseInputConnection {
        private final Field field;
        private int batch;

        Connection(Field f) {
            super(f, true);
            field = f;
        }

        @Override
        public android.text.Editable getEditable() {
            return field.text;
        }

        private boolean done(boolean result) {
            if (batch == 0) field.edited();
            return result;
        }

        @Override
        public boolean beginBatchEdit() {
            batch++;
            return true;
        }

        @Override
        public boolean endBatchEdit() {
            if (batch > 0) batch--;
            if (batch == 0) field.edited();
            return batch > 0;
        }

        @Override
        public boolean commitText(CharSequence t, int pos) {
            synchronized (field) {
                return done(super.commitText(t, pos));
            }
        }

        @Override
        public boolean setComposingText(CharSequence t, int pos) {
            synchronized (field) {
                return done(super.setComposingText(t, pos));
            }
        }

        @Override
        public boolean setComposingRegion(int a, int b) {
            synchronized (field) {
                return done(super.setComposingRegion(a, b));
            }
        }

        @Override
        public boolean finishComposingText() {
            synchronized (field) {
                return done(super.finishComposingText());
            }
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            synchronized (field) {
                return done(super.deleteSurroundingText(before, after));
            }
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            synchronized (field) {
                return done(super.deleteSurroundingTextInCodePoints(before, after));
            }
        }

        @Override
        public boolean setSelection(int a, int b) {
            synchronized (field) {
                return done(super.setSelection(a, b));
            }
        }

        /**
         * Backspace as a key press. Keyboards such as Gboard send this while the key is held
         * down (one press per repeat). On its own it would go past this text box to RustDo,
         * which would then have to restart the keyboard to catch up, and that stops the
         * repeat after one letter. Deleting here instead keeps it going like any other edit.
         */
        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            int code = event.getKeyCode();
            if (code == KeyEvent.KEYCODE_DEL || code == KeyEvent.KEYCODE_FORWARD_DEL) {
                if (event.getAction() != KeyEvent.ACTION_DOWN) return true;
                synchronized (field) {
                    return done(deleteKey(field.text, code == KeyEvent.KEYCODE_FORWARD_DEL));
                }
            }
            return super.sendKeyEvent(event);
        }

        @Override
        public boolean performEditorAction(int action) {
            // Done / Go on a one-line field: Enter, which RustDo handles like the key.
            sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER));
            sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER));
            return true;
        }
    }

    /**
     * What Backspace (or Delete, `forward`) does to the text: removes the selection, or the
     * character before (after) the cursor, a whole emoji or accented letter at a time.
     */
    static boolean deleteKey(android.text.Editable text, boolean forward) {
        int a = Selection.getSelectionStart(text);
        int b = Selection.getSelectionEnd(text);
        int n = text.length();
        if (a < 0 || b < 0) return false;
        int lo = Math.max(0, Math.min(Math.min(a, b), n));
        int hi = Math.max(0, Math.min(Math.max(a, b), n));
        if (lo == hi) {
            java.text.BreakIterator chars = java.text.BreakIterator.getCharacterInstance();
            chars.setText(text.toString());
            if (forward) {
                if (hi >= n) return true;
                int next = chars.following(hi);
                hi = next == java.text.BreakIterator.DONE ? n : next;
            } else {
                if (lo <= 0) return true;
                int prev = chars.preceding(lo);
                lo = prev == java.text.BreakIterator.DONE ? 0 : prev;
            }
        }
        BaseInputConnection.removeComposingSpans(text);
        text.delete(lo, hi);
        Selection.setSelection(text, lo);
        return true;
    }

    private static Field field;

    private static Field field(Activity a) {
        if (field == null) {
            field = new Field(a);
            a.addContentView(field, new ViewGroup.LayoutParams(1, 1));
        }
        return field;
    }

    private static void put(Field f, String text, int a, int b) {
        synchronized (f) {
            f.text.replace(0, f.text.length(), text);
            BaseInputConnection.removeComposingSpans(f.text);
            int n = f.text.length();
            Selection.setSelection(f.text, Math.max(0, Math.min(a, n)), Math.max(0, Math.min(b, n)));
        }
    }

    /** A text box was selected in RustDo: the keyboard edits this text from now on. */
    static void start(Activity act, String text, int a, int b, boolean multiline) {
        act.runOnUiThread(() -> {
            try {
                Field f = field(act);
                put(f, text, a, b);
                f.active = true;
                f.multiline = multiline;
                f.requestFocus();
                InputMethodManager imm = act.getSystemService(InputMethodManager.class);
                if (imm != null) {
                    imm.restartInput(f);
                    imm.showSoftInput(f, 0);
                }
            } catch (RuntimeException e) {
                Log.w(TAG, "keyboard: " + e);
            }
        });
    }

    /** RustDo changed the text or the cursor itself: the keyboard follows. */
    static void set(Activity act, String text, int a, int b, int seen) {
        act.runOnUiThread(() -> {
            Field f = field;
            if (f == null || !f.active) return;
            boolean changed;
            synchronized (f) {
                // The keyboard has edited since: Rust takes that first, then compares again.
                if (f.version != seen) return;
                changed = !f.text.toString().equals(text);
            }
            put(f, text, a, b);
            InputMethodManager imm = act.getSystemService(InputMethodManager.class);
            if (imm == null) return;
            if (changed) {
                imm.restartInput(f);
            } else {
                imm.updateSelection(f, a, b, -1, -1);
            }
        });
    }

    /** No text box selected: the keyboard goes away. */
    static void stop(Activity act) {
        act.runOnUiThread(() -> {
            Field f = field;
            if (f == null || !f.active) return;
            f.active = false;
            InputMethodManager imm = act.getSystemService(InputMethodManager.class);
            if (imm != null) {
                imm.hideSoftInputFromWindow(f.getWindowToken(), 0);
                imm.restartInput(f);
            }
            f.clearFocus();
        });
    }

    /** Shows the keyboard again (Android hides it by itself, e.g. with the back gesture). */
    static void show(Activity act) {
        act.runOnUiThread(() -> {
            Field f = field;
            if (f == null || !f.active) return;
            f.requestFocus();
            InputMethodManager imm = act.getSystemService(InputMethodManager.class);
            if (imm != null) imm.showSoftInput(f, 0);
        });
    }

    /**
     * The keyboard's latest text, if it changed since `seen`: "version\nstart\nend\ntext",
     * else null.
     */
    static String take(int seen) {
        Field f = field;
        if (f == null) return null;
        synchronized (f) {
            if (f.version == seen) return null;
            return f.version + "\n" + Selection.getSelectionStart(f.text) + "\n" + Selection.getSelectionEnd(f.text) + "\n" + f.text;
        }
    }
}
