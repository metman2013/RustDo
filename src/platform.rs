//! Small platform-specific hooks so the UI code stays the same everywhere.

/// True on Android and in the browser, where there's no file system to pick files from
/// in the usual way and windows can't be flashed.
pub const IS_MOBILE_OR_WEB: bool = cfg!(any(target_os = "android", target_arch = "wasm32"));

#[cfg(target_os = "android")]
mod android {
    use jni::objects::JObject;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use winit::platform::android::activity::AndroidApp;

    static APP: OnceLock<AndroidApp> = OnceLock::new();

    pub fn init(app: AndroidApp) {
        let _ = APP.set(app);
    }

    pub fn data_dir() -> Option<PathBuf> {
        APP.get().and_then(|a| a.internal_data_path())
    }

    /// Status bar, navigation bar, display cutout and on-screen keyboard sizes in physical
    /// pixels: (left, top, right, bottom). Uses the Java WindowInsets API through JNI.
    pub fn system_insets() -> Option<[i32; 4]> {
        use jni::objects::JValueOwned;

        // Any Java exception must be cleared before the next JNI call.
        fn call<'a>(env: &mut JNIEnv<'a>, obj: &JObject, name: &str, sig: &str) -> Option<JValueOwned<'a>> {
            match env.call_method(obj, name, sig, &[]) {
                Ok(v) => Some(v),
                Err(_) => {
                    let _ = env.exception_clear();
                    None
                }
            }
        }

        // Note: ndk_context's context is the *Application*, which has no window; the
        // Activity handle has to come from android-activity itself.
        let app = APP.get()?;
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        // A global reference owned by android-activity: wrap it, never delete it.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

        let window = call(&mut env, &activity, "getWindow", "()Landroid/view/Window;")?.l().ok()?;
        let decor = call(&mut env, &window, "getDecorView", "()Landroid/view/View;")?.l().ok()?;
        let insets = call(&mut env, &decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;")?.l().ok()?;
        if insets.is_null() {
            return None;
        }
        // getSystemWindowInset* covers the status and navigation bars, and on Android 11+
        // also the on-screen keyboard while it's open.
        let mut get = |name: &str| call(&mut env, &insets, name, "()I").and_then(|v| v.i().ok()).unwrap_or(0);
        let mut out = [
            get("getSystemWindowInsetLeft"),
            get("getSystemWindowInsetTop"),
            get("getSystemWindowInsetRight"),
            get("getSystemWindowInsetBottom"),
        ];
        // Notches and camera holes (Android 9+), in case they reach further than the status bar.
        if let Some(cutout) = call(&mut env, &insets, "getDisplayCutout", "()Landroid/view/DisplayCutout;")
            .and_then(|v| v.l().ok())
            .filter(|c| !c.is_null())
        {
            let mut safe = |name: &str| call(&mut env, &cutout, name, "()I").and_then(|v| v.i().ok()).unwrap_or(0);
            let cut = [
                safe("getSafeInsetLeft"),
                safe("getSafeInsetTop"),
                safe("getSafeInsetRight"),
                safe("getSafeInsetBottom"),
            ];
            for i in 0..4 {
                out[i] = out[i].max(cut[i]);
            }
        }
        Some(out)
    }

    /// Insets implied by the content rectangle Android reports for the window (no JNI).
    pub fn content_rect_insets() -> Option<[i32; 4]> {
        let app = APP.get()?;
        let window = app.native_window()?;
        let (w, h) = (window.width(), window.height());
        let r = app.content_rect();
        if r.right <= r.left || r.bottom <= r.top || w <= 0 || h <= 0 {
            return None;
        }
        Some([r.left, r.top, (w - r.right).max(0), (h - r.bottom).max(0)])
    }

    /// Back at the top level: send RustDo to the background, like other Android apps
    /// (Activity.moveTaskToBack), instead of closing it.
    pub fn move_to_background() {
        let Some(app) = APP.get() else { return };
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        if env.call_method(&activity, "moveTaskToBack", "(Z)Z", &[JValue::Bool(1)]).is_err() {
            let _ = env.exception_clear();
        }
    }

    // ---------------------------------------------------------------- the Java side
    //
    // RustDo's activity (android/app/src/main/java/.../MainActivity.java) is a
    // NativeActivity with a few extras: Android's photo picker, the home-screen widget and
    // reminders while RustDo is closed. Its methods are called on the activity object
    // (a native thread can't look up the app's own classes by name).

    use jni::objects::{JByteArray, JValue};
    use jni::JNIEnv;

    /// Runs `f` with a JNI environment and the activity; a Java exception gives None.
    fn with_env<T>(f: impl for<'a> FnOnce(&mut JNIEnv<'a>, &JObject<'a>) -> jni::errors::Result<T>) -> Option<T> {
        let app = APP.get()?;
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        // A global reference owned by android-activity: wrap it, never delete it.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        match f(&mut env, &activity) {
            Ok(v) => Some(v),
            Err(e) => {
                if env.exception_check().unwrap_or(false) {
                    let _ = env.exception_describe();
                    let _ = env.exception_clear();
                }
                log::warn!(target: "rustdo", "photos: {e}");
                None
            }
        }
    }

    /// Opens Android's photo picker. False if it couldn't be opened.
    pub fn pick_photo() -> bool {
        with_env(|env, activity| env.call_method(activity, "pickPhoto", "()Z", &[])?.z()).unwrap_or(false)
    }

    /// The photo picker's answer: 0 waiting, 1 a photo (in `takePickedPhoto`), 2 cancelled,
    /// 3 failed.
    pub fn picked_photo() -> super::Picked {
        let state = with_env(|env, activity| env.call_method(activity, "pickedPhotoState", "()I", &[])?.i()).unwrap_or(3);
        match state {
            0 => super::Picked::Waiting,
            1 => {
                let bytes = with_env(|env, activity| {
                    let arr = env.call_method(activity, "takePickedPhoto", "()[B", &[])?.l()?;
                    if arr.is_null() {
                        return Ok(None);
                    }
                    let arr = JByteArray::from(arr);
                    Ok(Some(env.convert_byte_array(&arr)?))
                })
                .flatten();
                bytes.map_or(super::Picked::Failed, super::Picked::Photo)
            }
            2 => super::Picked::Cancelled,
            _ => super::Picked::Failed,
        }
    }

    pub fn call_bool(name: &str) -> bool {
        with_env(|env, activity| env.call_method(activity, name, "()Z", &[])?.z()).unwrap_or(true)
    }

    pub fn call_void(name: &str) {
        with_env(|env, activity| env.call_method(activity, name, "()V", &[]).map(|_| ()));
    }

    pub fn ask_notifications(from_settings: bool) {
        with_env(|env, activity| {
            env.call_method(activity, "askNotifications", "(Z)V", &[JValue::Bool(from_settings as u8)]).map(|_| ())
        });
    }

    pub fn pick_file() -> bool {
        with_env(|env, activity| env.call_method(activity, "pickFile", "()Z", &[])?.z()).unwrap_or(false)
    }

    /// The file picker's answer; a picked file is handed over once.
    pub fn picked_file() -> super::PickedFile {
        let state = with_env(|env, activity| env.call_method(activity, "pickedFileState", "()I", &[])?.i()).unwrap_or(3);
        let string = |name: &str| {
            with_env(|env, activity| {
                let s = env.call_method(activity, name, "()Ljava/lang/String;", &[])?.l()?;
                Ok(env.get_string(&jni::objects::JString::from(s))?.into())
            })
            .unwrap_or_default()
        };
        match state {
            0 => super::PickedFile::Waiting,
            1 => {
                let path = PathBuf::from(string("pickedFilePath"));
                let name = string("pickedFileName");
                call_void("pickedFileTaken");
                super::PickedFile::File { path, name }
            }
            2 => super::PickedFile::Cancelled,
            _ => super::PickedFile::Failed,
        }
    }

    /// The tasks file changed: the widget redraws and reminders are scheduled again.
    pub fn data_changed() {
        with_env(|env, activity| env.call_method(activity, "dataChanged", "()V", &[]).map(|_| ()));
    }

    // ---------------------------------------------------------------- clipboard
    //
    // egui has no Android clipboard (only one inside the app), so copying and pasting
    // go through Android's ClipboardManager.

    fn clipboard_manager<'a>(env: &mut JNIEnv<'a>, activity: &JObject) -> jni::errors::Result<JObject<'a>> {
        let name = env.new_string("clipboard")?;
        env.call_method(activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])?.l()
    }

    pub fn set_clipboard(text: &str) -> bool {
        with_env(|env, activity| {
            let manager = clipboard_manager(env, activity)?;
            let label = env.new_string("RustDo")?;
            let text = env.new_string(text)?;
            let clip = env
                .call_static_method(
                    "android/content/ClipData",
                    "newPlainText",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                    &[JValue::Object(&label), JValue::Object(&text)],
                )?
                .l()?;
            env.call_method(&manager, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[JValue::Object(&clip)])?;
            Ok(())
        })
        .is_some()
    }

    // ---------------------------------------------------------------- updates (Updater.java)

    fn string_call(name: &str) -> String {
        with_env(|env, activity| {
            let s = env.call_method(activity, name, "()Ljava/lang/String;", &[])?.l()?;
            if s.is_null() {
                return Ok(String::new());
            }
            Ok(env.get_string(&jni::objects::JString::from(s))?.into())
        })
        .unwrap_or_default()
    }

    pub fn update_supported() -> bool {
        with_env(|env, activity| env.call_method(activity, "updateSupported", "()Z", &[])?.z()).unwrap_or(false)
    }

    pub fn update_allowed() -> bool {
        with_env(|env, activity| env.call_method(activity, "updateAllowed", "()Z", &[])?.z()).unwrap_or(false)
    }

    pub fn install_update(path: &std::path::Path, version: &str) -> bool {
        with_env(|env, activity| {
            let p = env.new_string(path.to_string_lossy())?;
            let v = env.new_string(version)?;
            env.call_method(activity, "installUpdate", "(Ljava/lang/String;Ljava/lang/String;)Z", &[JValue::Object(&p), JValue::Object(&v)])?.z()
        })
        .unwrap_or(false)
    }

    pub fn set_pending_update(path: &std::path::Path, version: &str) {
        with_env(|env, activity| {
            let p = env.new_string(path.to_string_lossy())?;
            let v = env.new_string(version)?;
            env.call_method(activity, "setPendingUpdate", "(Ljava/lang/String;Ljava/lang/String;)V", &[JValue::Object(&p), JValue::Object(&v)]).map(|_| ())
        });
    }

    pub fn take_update_error() -> String {
        string_call("takeUpdateError")
    }

    /// The link RustDo was opened with (App Links: rustdo.app/join and /sync), once.
    pub fn take_link() -> Option<String> {
        with_env(|env, activity| {
            let s = env.call_method(activity, "takeLink", "()Ljava/lang/String;", &[])?.l()?;
            if s.is_null() {
                return Ok(None);
            }
            let s: String = env.get_string(&jni::objects::JString::from(s))?.into();
            Ok((!s.is_empty()).then_some(s))
        })
        .flatten()
    }

    pub fn clipboard_text() -> Option<String> {
        with_env(|env, activity| {
            let manager = clipboard_manager(env, activity)?;
            let clip = env.call_method(&manager, "getPrimaryClip", "()Landroid/content/ClipData;", &[])?.l()?;
            if clip.is_null() || env.call_method(&clip, "getItemCount", "()I", &[])?.i()? < 1 {
                return Ok(None);
            }
            let item = env.call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(0)])?.l()?;
            let text = env
                .call_method(&item, "coerceToText", "(Landroid/content/Context;)Ljava/lang/CharSequence;", &[JValue::Object(activity)])?
                .l()?;
            if text.is_null() {
                return Ok(None);
            }
            let text = env.call_method(&text, "toString", "()Ljava/lang/String;", &[])?.l()?;
            let text: String = env.get_string(&jni::objects::JString::from(text))?.into();
            Ok(Some(text))
        })
        .flatten()
    }

    // ---------------------------------------------------------------- the keyboard (Ime.java)

    static IME_CTX: OnceLock<eframe::egui::Context> = OnceLock::new();
    static IME_REGISTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Called by Java (MainActivity.imeChanged) when the keyboard edited the text.
    extern "system" fn ime_changed(_env: JNIEnv, _class: jni::objects::JClass) {
        if let Some(ctx) = IME_CTX.get() {
            ctx.request_repaint();
        }
    }

    /// Lets Java wake RustDo up when the keyboard types (registered once).
    pub fn ime_init(ctx: &eframe::egui::Context) {
        let _ = IME_CTX.set(ctx.clone());
        if IME_REGISTERED.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let ok = with_env(|env, activity| {
            let class = env.get_object_class(activity)?;
            let method = jni::NativeMethod {
                name: "imeChanged".into(),
                sig: "()V".into(),
                fn_ptr: ime_changed as *mut std::ffi::c_void,
            };
            env.register_native_methods(&class, &[method])
        });
        if ok.is_none() {
            log::warn!("keyboard: couldn't register imeChanged");
        }
    }

    pub fn ime_start(text: &str, start: i32, end: i32, multiline: bool) {
        with_env(|env, activity| {
            let t = env.new_string(text)?;
            env.call_method(
                activity,
                "imeStart",
                "(Ljava/lang/String;IIZ)V",
                &[JValue::Object(&t), JValue::Int(start), JValue::Int(end), JValue::Bool(multiline as u8)],
            )
            .map(|_| ())
        });
    }

    pub fn ime_set(text: &str, start: i32, end: i32, seen: i32) {
        with_env(|env, activity| {
            let t = env.new_string(text)?;
            env.call_method(
                activity,
                "imeSet",
                "(Ljava/lang/String;III)V",
                &[JValue::Object(&t), JValue::Int(start), JValue::Int(end), JValue::Int(seen)],
            )
            .map(|_| ())
        });
    }

    /// The keyboard's text if it changed since `seen`: (version, start, end, text).
    pub fn ime_take(seen: i32) -> Option<(i32, i32, i32, String)> {
        let s = with_env(|env, activity| {
            let s = env.call_method(activity, "imeTake", "(I)Ljava/lang/String;", &[JValue::Int(seen)])?.l()?;
            if s.is_null() {
                return Ok(None);
            }
            Ok(Some(String::from(env.get_string(&jni::objects::JString::from(s))?)))
        })
        .flatten()?;
        let mut parts = s.splitn(4, '\n');
        let version = parts.next()?.parse().ok()?;
        let start = parts.next()?.parse().ok()?;
        let end = parts.next()?.parse().ok()?;
        Some((version, start, end, parts.next().unwrap_or("").to_string()))
    }

    pub fn show_keyboard(show: bool) {
        if let Some(app) = APP.get() {
            if show {
                app.show_soft_input(true);
            } else {
                app.hide_soft_input(true);
            }
        }
    }
}

#[cfg(target_os = "android")]
pub fn android_init(app: winit::platform::android::activity::AndroidApp) {
    android::init(app);
}

/// Android's photo picker: what came back so far.
#[cfg(target_os = "android")]
pub enum Picked {
    Waiting,
    Cancelled,
    Photo(Vec<u8>),
    Failed,
}

/// Android: opens the system photo picker.
#[cfg(target_os = "android")]
pub fn android_pick_photo() -> bool {
    android::pick_photo()
}

/// Android: the photo picker's answer (a photo is handed over once).
#[cfg(target_os = "android")]
pub fn android_picked_photo() -> Picked {
    android::picked_photo()
}

/// Android: whether reminder notifications can be shown (permission and system setting).
#[cfg(target_os = "android")]
pub fn android_notifications_allowed() -> bool {
    android::call_bool("notificationsAllowed")
}

/// Android: asks for permission to notify; from Settings, opens the system page if Android
/// no longer asks.
#[cfg(target_os = "android")]
pub fn android_ask_notifications(from_settings: bool) {
    android::ask_notifications(from_settings)
}

/// Android: whether reminders can go off on the minute ("Alarms & reminders").
#[cfg(target_os = "android")]
pub fn android_exact_alarms_allowed() -> bool {
    android::call_bool("exactAlarmsAllowed")
}

/// Android: opens the "Alarms & reminders" page for RustDo.
#[cfg(target_os = "android")]
pub fn android_open_exact_alarm_settings() {
    android::call_void("openExactAlarmSettings")
}

/// Android's file picker: what came back so far.
#[cfg(target_os = "android")]
pub enum PickedFile {
    Waiting,
    Cancelled,
    /// A copy of the picked file in RustDo's cache (delete it when done) and its name.
    File { path: std::path::PathBuf, name: String },
    Failed,
}

/// Android: opens the system file picker (imports and backups).
#[cfg(target_os = "android")]
pub fn android_pick_file() -> bool {
    android::pick_file()
}

/// Android: the file picker's answer.
#[cfg(target_os = "android")]
pub fn android_picked_file() -> PickedFile {
    android::picked_file()
}

/// Android: the tasks were saved; the widget and the scheduled reminders catch up.
#[cfg(target_os = "android")]
pub fn android_data_changed() {
    android::data_changed()
}

/// The device's own emoji picker can be opened from a button (Windows' emoji panel). On
/// Android the keyboard has its emoji key; elsewhere there's no picker to open.
pub const HAS_EMOJI_PICKER: bool = cfg!(windows);

/// Opens the device's emoji picker for the text box being typed in: on Windows the emoji
/// panel, as Win + . does (it types the emoji it's given into RustDo).
pub fn open_emoji_picker() {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_LWIN, VK_OEM_PERIOD,
        };
        let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, time: 0, dwExtraInfo: 0 },
            },
        };
        let keys = [key(VK_LWIN, false), key(VK_OEM_PERIOD, false), key(VK_OEM_PERIOD, true), key(VK_LWIN, true)];
        // SAFETY: plain key presses for this desktop; the sizes are the structs'.
        let sent = unsafe { SendInput(&keys, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != keys.len() {
            log::warn!(target: "rustdo", "emoji panel: only {sent} of {} key presses sent", keys.len());
        }
    }
}

/// Copies `text` so it can be pasted anywhere: egui's clipboard (desktop and web), and on
/// Android the phone's own clipboard, which egui can't reach.
pub fn copy_text(ctx: &eframe::egui::Context, text: String) {
    #[cfg(target_os = "android")]
    if !android::set_clipboard(&text) {
        log::warn!(target: "rustdo", "couldn't copy to the Android clipboard");
    }
    ctx.copy_text(text);
}

/// Whether Paste (button or right-click) can read the clipboard here: everywhere.
pub const CAN_PASTE: bool = true;

fn paste_id(target: &str) -> eframe::egui::Id {
    eframe::egui::Id::new(("rustdo_paste", target))
}

/// Reads the clipboard for the field `target`; [`take_paste`] hands the text over (right
/// away on Android, a moment later in the browser, which may first ask for permission).
pub fn request_paste(ctx: &eframe::egui::Context, target: &'static str) {
    request_paste_into(ctx, paste_id(target));
}

/// Reads the clipboard into the slot `key`: [`take_paste_from`] hands the text over.
pub fn request_paste_into(ctx: &eframe::egui::Context, key: eframe::egui::Id) {
    #[cfg(target_os = "android")]
    if let Some(text) = android::clipboard_text() {
        ctx.data_mut(|d| d.insert_temp(key, text));
        ctx.request_repaint();
    }
    #[cfg(target_arch = "wasm32")]
    {
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Some(promise) = web_sys::window().map(|w| w.navigator().clipboard().read_text()) else { return };
            match wasm_bindgen_futures::JsFuture::from(promise).await {
                Ok(v) => {
                    if let Some(text) = v.as_string() {
                        ctx.data_mut(|d| d.insert_temp(key, text));
                        ctx.request_repaint();
                    }
                }
                Err(e) => log::warn!(target: "rustdo", "couldn't read the clipboard: {e:?}"),
            }
        });
    }
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
        Ok(text) => {
            ctx.data_mut(|d| d.insert_temp(key, text));
            ctx.request_repaint();
        }
        Err(e) => log::warn!(target: "rustdo", "couldn't read the clipboard: {e}"),
    }
}

/// Text pasted into the field `target`, once.
pub fn take_paste(ctx: &eframe::egui::Context, target: &'static str) -> Option<String> {
    take_paste_from(ctx, paste_id(target))
}

/// Text read by [`request_paste_into`] for `key`, once.
pub fn take_paste_from(ctx: &eframe::egui::Context, key: eframe::egui::Id) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp::<String>(key))
}

/// Updating the Android app from GitHub (the APK only; Google Play updates its own build).
/// Elsewhere these say "not here".
pub mod self_update {
    use std::path::Path;

    /// Whether this build can install its own updates.
    pub fn supported() -> bool {
        #[cfg(target_os = "android")]
        {
            static SUPPORTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            *SUPPORTED.get_or_init(super::android::update_supported)
        }
        #[cfg(not(target_os = "android"))]
        false
    }

    /// The Google Play build (Android without the permission to install apps): Play
    /// updates it, so RustDo neither checks GitHub nor mentions new versions there.
    pub fn from_play() -> bool {
        cfg!(target_os = "android") && !supported()
    }

    /// Whether Android lets RustDo install apps ("Install unknown apps").
    pub fn allowed() -> bool {
        #[cfg(target_os = "android")]
        return super::android::update_allowed();
        #[cfg(not(target_os = "android"))]
        false
    }

    /// Opens Android's "Install unknown apps" page for RustDo.
    pub fn open_settings() {
        #[cfg(target_os = "android")]
        super::android::call_void("openUpdateSettings");
    }

    /// Installs the downloaded APK now (RustDo closes when Android puts it in).
    pub fn install(path: &Path, version: &str) -> bool {
        #[cfg(target_os = "android")]
        return super::android::install_update(path, version);
        #[cfg(not(target_os = "android"))]
        {
            let _ = (path, version);
            false
        }
    }

    /// Installs the downloaded APK when you leave RustDo.
    pub fn install_when_left(path: &Path, version: &str) {
        #[cfg(target_os = "android")]
        super::android::set_pending_update(path, version);
        #[cfg(not(target_os = "android"))]
        let _ = (path, version);
    }

    /// Why the last update didn't install, once.
    pub fn take_error() -> Option<String> {
        #[cfg(target_os = "android")]
        {
            let e = super::android::take_update_error();
            return (!e.is_empty()).then_some(e);
        }
        #[cfg(not(target_os = "android"))]
        None
    }
}

/// Folder for the app's data on Android (the app's private internal storage).
#[cfg(target_os = "android")]
pub fn android_data_dir() -> Option<std::path::PathBuf> {
    android::data_dir()
}

/// Web: hands `text` to the browser as a file download.
#[cfg(target_arch = "wasm32")]
pub fn download_text(file_name: &str, text: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast;
    let err = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).map_err(err)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(err)?;
    let document = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let link = document
        .create_element("a")
        .map_err(err)?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "couldn't create a download link".to_string())?;
    link.set_href(&url);
    link.set_download(file_name);
    link.click();
    Ok(())
}

/// Web: whether this page was loaded over https:// (then the browser blocks calls to
/// plain http:// addresses). Always false outside the browser.
pub fn page_is_https() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().protocol().ok()).is_some_and(|p| p == "https:")
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// Web: the browser's user agent, to put the app for this device first. Empty elsewhere.
pub fn user_agent() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.navigator().user_agent().ok()).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    String::new()
}

/// A RustDo link that opened the app: a shared list's code, or a sync key.
#[derive(Debug, Clone, PartialEq)]
pub enum Link {
    Join(String),
    Sync(String),
    /// Android's home-screen widget: open this view (`rustdo://open/myday`, `/important`,
    /// `/list/<id>`).
    Open(crate::model::View),
}

/// What's in a RustDo link (`https://rustdo.app/join#CODE`, `/sync#KEY`, or the web app's
/// own `#join=CODE` / `#sync=KEY`).
pub fn parse_link(url: &str) -> Option<Link> {
    if let Some(view) = url.strip_prefix("rustdo://open/") {
        use crate::model::View;
        let view = view.trim_end_matches('/');
        return match view.split_once('/') {
            _ if view == "myday" => Some(Link::Open(View::MyDay)),
            _ if view == "important" => Some(Link::Open(View::Important)),
            Some(("list", id)) => uuid::Uuid::parse_str(id).ok().map(|id| Link::Open(View::List(id))),
            _ => None,
        };
    }
    let (before, code) = url.split_once('#')?;
    let code = code.trim();
    if let Some(c) = code.strip_prefix("join=") {
        return Some(Link::Join(c.to_string()));
    }
    if let Some(c) = code.strip_prefix("sync=") {
        return Some(Link::Sync(c.to_string()));
    }
    let path = before.trim_end_matches('/');
    if path.ends_with("/join") {
        Some(Link::Join(code.to_string()))
    } else if path.ends_with("/sync") {
        Some(Link::Sync(code.to_string()))
    } else {
        None
    }
}

/// A link that opened RustDo, if any. Web: the page's address (it stays there until
/// [`clear_link`]: the page may reload once on a first visit, as the offline copy
/// installs). Android: a link the app was opened with (each one once).
pub fn take_link() -> Option<Link> {
    #[cfg(target_arch = "wasm32")]
    {
        let hash = web_sys::window()?.location().hash().ok()?;
        parse_link(&hash)
    }
    #[cfg(target_os = "android")]
    {
        android::take_link().and_then(|url| parse_link(&url))
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    None
}

/// Web: takes the link out of the address (joined, or the dialog closed), so a reload
/// doesn't ask again.
pub fn clear_link() {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        if window.location().hash().is_ok_and(|h| h.starts_with("#join=") || h.starts_with("#sync=")) {
            if let Ok(history) = window.history() {
                let path = window.location().pathname().unwrap_or_else(|_| "/".into());
                let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&path));
            }
        }
    }
}

/// Web: reloads the page. The browser re-checks the service worker on navigation, so a
/// newly published version is picked up too.
#[cfg(target_arch = "wasm32")]
pub fn reload_page() {
    if let Some(window) = web_sys::window() {
        let _ = window.location().reload();
    }
}

/// Opens a printable page in the browser (Show list › Print): a file on the desktop, a
/// new tab in the web app. The browser's print dialog can also save it as a PDF.
/// On the desktop the page is saved in `folder` (RustDo's own folder: the Store version's
/// temp folder is private to it, so a browser couldn't open a file there).
pub fn open_printable(folder: Option<std::path::PathBuf>, file_name: &str, html: &str) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (file_name, folder);
        let err = |e: wasm_bindgen::JsValue| format!("{e:?}");
        let parts = js_sys::Array::new();
        parts.push(&wasm_bindgen::JsValue::from_str(html));
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("text/html");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).map_err(err)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(err)?;
        let window = web_sys::window().ok_or("no window")?;
        match window.open_with_url_and_target(&url, "_blank").map_err(err)? {
            Some(_) => Ok(()),
            None => Err(crate::i18n::tr("The browser blocked the new tab. Allow pop-ups for rustdo.app and try again.").into()),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir = folder.map(|f| f.join("Print")).unwrap_or_else(std::env::temp_dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(file_name);
        std::fs::write(&path, html).map_err(|e| e.to_string())?;
        #[cfg(not(target_os = "android"))]
        open_folder(&path);
        Ok(())
    }
}

/// Desktop: opens a folder in the system file manager.
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub fn open_folder(path: &std::path::Path) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(path).spawn();
}

/// Space taken by the phone's own UI (status bar, navigation bar, notch, on-screen
/// keyboard), in egui points: (left, top, right, bottom). Zero except on Android.
#[allow(unused_variables)]
pub fn safe_insets(pixels_per_point: f32) -> [f32; 4] {
    #[cfg(target_os = "android")]
    {
        let (jni, content) = android_inset_sources();
        // WindowInsets measure exactly how far the system bars overlap *this window*, so
        // they're authoritative. The content rectangle can include offsets the window
        // already accounts for (v0.1.3 padded far too much by mixing the two), so it's
        // only a fallback for when the JNI reading has never worked. A reading that fails
        // now and then (e.g. while the keyboard animates) keeps the last good one, rather
        // than switching to the other source and back, which made the page jump.
        static LAST_JNI: std::sync::Mutex<Option<[i32; 4]>> = std::sync::Mutex::new(None);
        let mut last = LAST_JNI.lock().unwrap_or_else(|e| e.into_inner());
        if jni.is_some() {
            *last = jni;
        }
        let px = last.or(content).unwrap_or([0; 4]);
        let ppp = pixels_per_point.max(0.1);
        return px.map(|p| p.max(0) as f32 / ppp);
    }
    #[allow(unreachable_code)]
    [0.0; 4]
}

/// Android: the raw inset readings in pixels, (WindowInsets via JNI, content rectangle),
/// shown in the ⚙ menu to help diagnose layout problems on specific phones.
#[cfg(target_os = "android")]
pub fn android_inset_sources() -> (Option<[i32; 4]>, Option<[i32; 4]>) {
    // Never let a JNI surprise take the app down: a failed reading counts as none.
    let jni = std::panic::catch_unwind(android::system_insets).ok().flatten();
    let content = std::panic::catch_unwind(android::content_rect_insets).ok().flatten();
    (jni, content)
}

/// Whether to start in touch mode: always on Android; in the browser when the main
/// pointer is a finger (phones, tablets). Any touch later switches it on too.
pub fn prefers_touch() -> bool {
    #[cfg(target_os = "android")]
    {
        true
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
            .is_some_and(|m| m.matches())
    }
    // Desktop: off unless forced (RUSTDO_TOUCH=1, handy for testing); a touch screen
    // switches it on at the first touch anyway.
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    {
        std::env::var_os("RUSTDO_TOUCH").is_some_and(|v| v == "1")
    }
}

/// For testing on a computer: RUSTDO_KEYBOARD=320 acts as if an on-screen keyboard that
/// tall (in points) came up whenever a text field is selected.
pub fn pretend_keyboard() -> Option<f32> {
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    {
        static HEIGHT: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        *HEIGHT.get_or_init(|| std::env::var("RUSTDO_KEYBOARD").ok()?.parse().ok())
    }
    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
    {
        None
    }
}

/// The web app on a phone or tablet (a finger is the main pointer). Asked once.
pub fn web_touch_screen() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        thread_local! {
            static TOUCH: bool = prefers_touch();
        }
        TOUCH.with(|t| *t)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Android: back at RustDo's top level puts it in the background. Elsewhere: nothing.
pub fn leave_app() {
    #[cfg(target_os = "android")]
    let _ = std::panic::catch_unwind(android::move_to_background);
}

/// Android's on-screen keyboard as a real text field (suggestions, autocorrect, swipe
/// typing): see Ime.java. Positions are in UTF-16 units, as Android counts. Does nothing
/// elsewhere.
pub mod ime {
    pub fn init(ctx: &eframe::egui::Context) {
        #[cfg(target_os = "android")]
        super::android::ime_init(ctx);
        let _ = ctx;
    }

    /// A text box is selected: the keyboard edits a copy of `text`.
    pub fn start(text: &str, start: usize, end: usize, multiline: bool) {
        #[cfg(target_os = "android")]
        super::android::ime_start(text, start as i32, end as i32, multiline);
        let _ = (text, start, end, multiline);
    }

    /// RustDo changed the text or cursor itself (`seen`: the keyboard's last version taken).
    pub fn set(text: &str, start: usize, end: usize, seen: i32) {
        #[cfg(target_os = "android")]
        super::android::ime_set(text, start as i32, end as i32, seen);
        let _ = (text, start, end, seen);
    }

    pub fn stop() {
        #[cfg(target_os = "android")]
        super::android::call_void("imeStop");
    }

    /// Shows the keyboard again for the selected text box.
    pub fn show() {
        #[cfg(target_os = "android")]
        super::android::call_void("imeShow");
    }

    /// The keyboard's text if it changed since `seen`: (version, start, end, text).
    pub fn take(seen: i32) -> Option<(i32, usize, usize, String)> {
        #[cfg(target_os = "android")]
        return super::android::ime_take(seen).map(|(v, a, b, t)| (v, a.max(0) as usize, b.max(0) as usize, t));
        #[cfg(not(target_os = "android"))]
        {
            let _ = seen;
            None
        }
    }
}

/// Shows or hides the on-screen keyboard. Only needed on Android.
#[allow(unused_variables)]
pub fn show_keyboard(show: bool) {
    #[cfg(target_os = "android")]
    android::show_keyboard(show);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_read_in_every_form() {
        let j = |c: &str| Some(Link::Join(c.into()));
        assert_eq!(parse_link("https://rustdo.app/join#K7QM-2XPD"), j("K7QM-2XPD"));
        assert_eq!(parse_link("https://rustdo.app/join/#K7QM-2XPD"), j("K7QM-2XPD"));
        assert_eq!(parse_link("https://rustdo.app/#join=K7QM-2XPD"), j("K7QM-2XPD"));
        assert_eq!(parse_link("#join=K7QM-2XPD"), j("K7QM-2XPD"));
        assert_eq!(parse_link("https://rustdo.app/sync#ABCD"), Some(Link::Sync("ABCD".into())));
        assert_eq!(parse_link("#sync=ABCD"), Some(Link::Sync("ABCD".into())));
        assert_eq!(parse_link("https://rustdo.app/"), None);
        assert_eq!(parse_link("https://rustdo.app/privacy.html#top"), None);
    }

    #[test]
    fn widget_links_open_their_view() {
        use crate::model::View;
        let id = uuid::Uuid::new_v4();
        assert_eq!(parse_link("rustdo://open/myday"), Some(Link::Open(View::MyDay)));
        assert_eq!(parse_link("rustdo://open/important"), Some(Link::Open(View::Important)));
        assert_eq!(parse_link(&format!("rustdo://open/list/{id}")), Some(Link::Open(View::List(id))));
        assert_eq!(parse_link("rustdo://open/list/not-an-id"), None);
        assert_eq!(parse_link("rustdo://open/elsewhere"), None);
    }
}
