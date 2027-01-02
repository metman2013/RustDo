//! The egui user interface.

use crate::account;
use crate::backgrounds::{self, Background};
use crate::mstodo;
use crate::nudge;
use crate::shopping::Aisle;
use crate::week;
use crate::fair;
use crate::shopping_ui;
use crate::showlist;
use crate::i18n::{self, plural, tr, trf};
use crate::model::{
    show_before_label, ChoreDay, ALWAYS_SHOWN, SHOW_BEFORE,
    ago, format_time, from_12h, relative_date, sort_tasks, to_12h, PlannedBucket, Recurrence, SortMode, Step, Store, Task,
    ThemeChoice, View,
};
use crate::import::{self, Import};
use crate::keep;
use crate::changelog;
use crate::help;
use crate::companion;
use crate::store_package;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
use crate::diagnostics;
use crate::notes;
use crate::notes_ui;
use crate::notify;
use crate::platform;
use crate::storage::{self, Storage};
use crate::templates::Template;
use crate::sync::{self, Done, Job};
use crate::update::{self, CheckResult, Release};
use std::sync::mpsc::Receiver;
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, Timelike};
use eframe::egui::{
    self, text::LayoutJob, text::TextWrapping, Align, Align2, Color32, CursorIcon, FontId, Id,
    Key, Layout, Modifiers, Pos2, Rect, RichText, Sense, Stroke, TextFormat, TextStyle, Vec2,
};
use std::time::Duration as StdDuration;
use uuid::Uuid;
// std::time::Instant panics in the browser; web-time works everywhere.
use web_time::Instant;

/// An update found at launch is installed automatically only within this time, so a slow
/// download never restarts the app in the middle of someone's work.
const AUTO_UPDATE_WINDOW: StdDuration = StdDuration::from_secs(120);

/// Below this width (in points) the app switches to the one-panel phone layout.
const NARROW_WIDTH: f32 = 700.0;
/// Sidebar room for the "Desktop notes" section below the lists.
const NOTES_SECTION_H: f32 = 62.0;
/// Sidebar room for the footer: version, What's new, Discord.
const SIDEBAR_FOOTER_H: f32 = 74.0;
/// Icons for a user's list and for "All" (☰ is the menu button).
const LIST_ICON: &str = "📋";
/// With instant sync, a full round is only a safety net.
const LIVE_CHECK: StdDuration = StdDuration::from_secs(300);
const ALL_ICON: &str = "📚";
/// Discord's own colour, for the "Join the Discord" button.
const DISCORD_BLUE: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);

/// Import is offered where we can pick a file: desktop and web, not the Android build.
/// The sidebar's "Import from Microsoft To Do" (signing in works everywhere).
const CAN_IMPORT: bool = true;
/// Importing an export file (every platform: Android uses its system file picker).
const CAN_IMPORT_FILE: bool = true;

/// Built at runtime from `update::REPO` (like the other GitHub links) so the binary never
/// contains "/RustDo/", which tools/build-release.ps1 treats as a leaked local path.
fn hub_docs() -> String {
    format!("https://github.com/{}/blob/main/docs/hub.md", update::REPO)
}

// Colours that meet WCAG AA contrast (4.5:1 for text, 3:1 for icons and controls) in the
// theme in use: lighter on the dark theme, deeper on the light one (a test checks them).
static DARK_THEME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn dark_theme() -> bool {
    DARK_THEME.load(std::sync::atomic::Ordering::Relaxed)
}

/// Blue for text, icons and highlights.
pub(crate) fn accent() -> Color32 {
    if dark_theme() { Color32::from_rgb(0x7A, 0xA7, 0xF7) } else { Color32::from_rgb(0x2A, 0x5F, 0xC9) }
}

/// Red for warnings and overdue dates.
pub(crate) fn danger() -> Color32 {
    if dark_theme() { Color32::from_rgb(0xF0, 0x7A, 0x7A) } else { Color32::from_rgb(0xC2, 0x2F, 0x2F) }
}

/// Green for good news ("encrypted", "found").
fn success() -> Color32 {
    if dark_theme() { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { Color32::from_rgb(0x15, 0x80, 0x3D) }
}

/// An important task's star.
fn star() -> Color32 {
    if dark_theme() { Color32::from_rgb(240, 170, 30) } else { Color32::from_rgb(0xA8, 0x6F, 0x00) }
}

/// How to join the Google Play test (early access): rustdo.app's page with the two steps.
const PLAY_TESTING: &str = "https://rustdo.app/play.html";

/// Filled buttons (and ticked circles) with white text on them, in either theme.
pub(crate) const ACCENT_FILL: Color32 = Color32::from_rgb(0x34, 0x68, 0xD6);
pub(crate) const DANGER_FILL: Color32 = Color32::from_rgb(0xD0, 0x3A, 0x3A);

pub(crate) enum Action {
    /// Show or hide a task's subtasks in the list.
    ToggleExpand(Uuid),
    /// Tick or untick a subtask (task, subtask).
    ToggleStep(Uuid, Uuid),
    /// Chores: give a subtask to someone, or to anyone (task, subtask, who).
    StepWho(Uuid, Uuid, Option<String>),
    /// Chores: add or take off one person on a subtask.
    StepWhoToggle(Uuid, Uuid, String),
    /// Chores: add or take off one person (from the task's menu).
    WhoToggle(Uuid, String),
    /// Chores: a subtask moves on with the chore's turns (true) or stays with its person.
    StepTurns(Uuid, Uuid, bool),
    /// Chores: for anyone.
    WhoAnyone(Uuid),
    /// Add a subtask from the list (task, title).
    AddStep(Uuid, String),
    /// Rename a subtask from the list (task, subtask, new title).
    RenameStep(Uuid, Uuid, String),
    /// Move a subtask to a new place among its task's subtasks (task, subtask, index).
    MoveStep(Uuid, Uuid, usize),
    /// Delete a subtask from the list (task, subtask).
    DeleteStep(Uuid, Uuid),
    ToggleDone(Uuid),
    ToggleImportant(Uuid),
    ToggleMyDay(Uuid),
    Select(Uuid),
    Delete(Uuid),
    /// Move a task in "My order": (the open tasks as shown, the task, its new place).
    MoveTask(Vec<Uuid>, Uuid, usize),
    /// Make a sticky note from a task (and remove the task).
    ToNote(Uuid),
    /// Move a task to another list (task, list).
    MoveToList(Uuid, Uuid),
    /// Swiped right: tick it off (with Undo).
    SwipeDone(Uuid),
    /// Due on another day.
    MoveToDay(Uuid, NaiveDate),
    /// Shopping: empty a list's basket.
    ClearBasket(Uuid),
    /// Shopping: put something bought before on the list (list, name, how much).
    BuyAgain(Uuid, String, Option<String>),
    /// Shopping: don't suggest something any more (list, name).
    ForgetBought(Uuid, String),
    /// Shopping: an item is in another aisle.
    MoveAisle(Uuid, Aisle),
}

enum AlertAction {
    Open,
    Complete,
    Snooze(i64),
    Dismiss,
}

struct PendingImport {
    file_name: String,
    import: Import,
    include_completed: bool,
}

/// "Import from Microsoft To Do": sign in with Microsoft, or pick an export file.
#[derive(Default)]
struct MsImportDialog {
    session: Option<mstodo::Session>,
    /// Desktop and Android: the code to enter, and where.
    code: Option<(String, String)>,
    status: Option<String>,
    error: Option<String>,
}

#[cfg(target_arch = "wasm32")]
fn resume_ms_import(ctx: &egui::Context) -> Option<MsImportDialog> {
    mstodo::resume_web(ctx).map(|session| MsImportDialog { session: Some(session), ..Default::default() })
}

#[cfg(not(target_arch = "wasm32"))]
fn resume_ms_import(_ctx: &egui::Context) -> Option<MsImportDialog> {
    None
}

/// "Sync my devices": turning sync on, or showing the sync key.
struct AccountDialog {
    /// "My own RustDo Hub" (with `hub`) instead of RustDo sharing.
    own_hub: bool,
    /// Moving this device's sync to RustDo sharing (a new, encrypted account).
    moving: bool,
    /// "New sync key": the old (hub, key), closed once the new account is made.
    renew: Option<(String, String)>,
    hub: String,
    /// Joining an account another device started (else: start a new one).
    join: bool,
    key: String,
    busy: bool,
    error: Option<String>,
    /// The key to show (just created, or "Sync key…" in Settings).
    show_key: Option<String>,
}

/// The "Share list" / "Join a shared list" dialog.
struct ShareDialog {
    /// The list being shared; `None` when joining someone else's list.
    list: Option<Uuid>,
    /// "My own RustDo Hub" (with `hub`) instead of RustDo sharing.
    own_hub: bool,
    hub: String,
    code: String,
    busy: bool,
    error: Option<String>,
    /// Moving an already shared list over to RustDo sharing, or to a new code.
    moving: bool,
    /// "New code": asking to confirm.
    confirm_new_code: bool,
    /// The old code (hub, code) to close once the new one is made.
    renew: Option<(String, String)>,
    /// "Stop syncing on this device", asking to confirm: whether to also delete the list
    /// from RustDo sharing (or the hub), for everyone.
    confirm_stop: Option<bool>,
    /// Opened with "Join a household…" (a household's code works either way).
    household: bool,
}

/// "Share note": sharing one sticky note through RustDo sharing.
struct NoteShareDialog {
    note: Uuid,
    /// The share being made (its id on the hub), while waiting for the answer.
    making: Option<Uuid>,
    error: Option<String>,
}

struct Toast {
    text: String,
    undo: Option<UndoOp>,
    at: Instant,
}

/// What a toast's Undo puts back.
enum UndoOp {
    /// A deleted task, at its old place.
    Deleted(usize, Box<Task>),
    /// A task ticked off (by a swipe), and the next repeat that made, if any.
    Completed { id: Uuid, next: Option<Uuid> },
    /// A sticky note put in the Archive.
    Archived(Uuid),
    /// A shopping list's basket emptied.
    Cleared(crate::shopping::Cleared),
    /// A task moved to another list: (task, its old list, its old place).
    MovedList(Uuid, Uuid, i64),
}

pub struct TodoApp {
    /// Bigger, finger-friendly layout (phones, tablets, touch screens).
    touch_mode: bool,
    store: Store,
    storage: Storage,
    can_save: bool,
    /// Phone layout: showing the list picker instead of the task list.
    show_nav: bool,
    /// Phones: settings fill the screen as their own page instead of a pop-up menu.
    show_settings: bool,
    /// Showing the Sticky notes page instead of a task list (desktop).
    notes_page: bool,
    /// Sticky notes (desktop): shared with the note windows, which draw themselves.
    notes: notes_ui::SharedNotes,
    /// The background companion is running (it then owns the note windows).
    companion_running: bool,
    companion_checked: Option<Instant>,
    /// Settings › Sync my devices › Turn off, asking to confirm: whether to also delete the
    /// account from RustDo sharing (or the hub).
    confirm_turn_off: Option<bool>,
    /// Android: when we last asked whether a link opened the app.
    link_checked: Option<Instant>,
    /// Held while this window is open, so the tray's "Open RustDo" brings it to the front.
    _app_lock: Option<std::fs::File>,
    keyboard_shown: bool,
    /// Android: the keyboard's text field, kept in step with the selected text box.
    ime: crate::keyboard::ImeSync,
    /// Whether the window had the focus last frame (to bring the keyboard back on return).
    window_focused: Option<bool>,
    update_rx: Option<Receiver<CheckResult>>,
    /// True when the user pressed "Check now" (so "up to date" and errors are reported).
    update_manual: bool,
    update_available: Option<Release>,
    update_dismissed: bool,
    install_rx: Option<Receiver<Result<std::path::PathBuf, String>>>,
    started: Instant,
    /// The launch-time update check has run (Windows auto-update).
    startup_checked: bool,
    /// The current download was started automatically at launch.
    auto_installing: bool,
    /// The user asked to install as soon as the download is ready.
    install_now: bool,
    /// A downloaded installer waiting to run.
    ready_installer: Option<std::path::PathBuf>,
    /// Android: the update is being downloaded on its own, to go in when you leave RustDo.
    android_auto: bool,
    /// Android: waiting for you to allow RustDo to install apps (then it installs).
    awaiting_install_permission: bool,
    /// Android: the "Allow RustDo to install updates" explanation is open.
    install_permission_help: bool,
    /// Android: the last update's outcome has been looked at this session.
    update_error_checked: bool,
    /// The upcoming reminders last handed to the OS (None = not yet this session).
    /// The reminder helper has been started (or stopped) for the current setting.
    helper_handled: bool,
    /// A RustDo backup waiting for the user to confirm "replace all my tasks".
    /// A full backup to restore: file name, tasks, and the sticky notes it carries (if any).
    pending_restore: Option<(String, Store, Option<notes::Notes>)>,
    /// A sticky notes backup to merge in (desktop).
    pending_notes_restore: Option<(String, notes::Notes)>,
    /// Android: the "paste a backup" box, when open.
    paste_restore: Option<String>,
    backup_day: Option<NaiveDate>,
    last_backup: Option<Instant>,
    /// Data changed since the last automatic backup.
    backup_pending: bool,
    backup_error_shown: bool,
    export_nag_dismissed: bool,
    /// Android: space taken by the status bar, navigation bar and keyboard (points).
    insets: [f32; 4],
    insets_checked: Option<Instant>,
    /// Android: a new inset reading waiting for a second one that agrees (see
    /// `apply_safe_insets`).
    insets_pending: Option<[f32; 4]>,
    // Pull-to-refresh state.
    pull: f32,
    pull_active: bool,
    refresh_requested: bool,
    list_scroll_y: f32,
    list_rect: Option<Rect>,
    /// The web file picker is async; the chosen file lands here and is picked up next frame.
    #[cfg(target_arch = "wasm32")]
    web_import: std::rc::Rc<std::cell::RefCell<Option<(String, Vec<u8>)>>>,
    dirty: bool,
    view: View,
    selected: Option<Uuid>,
    search: String,
    new_task: String,
    new_list: String,
    new_step: String,
    /// Tasks whose subtasks are shown in the list.
    expanded: std::collections::HashSet<Uuid>,
    /// What's typed in each list "Add a subtask" box (by task).
    step_inputs: std::collections::HashMap<Uuid, String>,
    /// The task just added from "Add a task": its "Add a subtask" box is open under it.
    last_added: Option<(Uuid, View)>,
    renaming_list: Option<(Uuid, String)>,
    /// "Show list": the view whose open tasks are shown full screen, to read or hand over.
    show_list: Option<View>,
    /// Desktop: the list being dragged to a new place in the menu.
    list_drag: Option<Uuid>,
    rename_focus: bool,
    confirm_delete_list: Option<Uuid>,
    /// The templates dialog, with the one about to be deleted.
    templates_dialog: Option<Option<Uuid>>,
    /// Chores: who did how many, and who's away.
    fair_dialog: Option<fair::Dialog>,
    /// "Your name in chores lists" being typed; `Some(list)` turns that list into a
    /// chores list once a name is saved.
    name_prompt: Option<(String, Option<Uuid>)>,
    /// Chores lists: whose chores are shown (`None` = everyone's).
    chores_filter: Option<String>,
    /// What the week view shows.
    week: week::Shown,
    /// The chores list showing its repeating chores that aren't due for a while, too.
    show_upcoming: Option<Uuid>,
    alerts: Vec<Uuid>,
    /// How many reminders the reminders box showed last frame (a new one re-opens it).
    alerts_shown: usize,
    /// Whether the reminders box is expanded (false: just its header).
    alerts_open: bool,
    toast: Option<Toast>,
    focus_add: bool,
    focus_search: bool,
    pending_import: Option<PendingImport>,
    // Family sharing (RustDo Hub)
    sync_rx: Option<Receiver<Vec<Done>>>,
    sync_jobs: Vec<Job>,
    last_sync_at: Option<Instant>,
    /// Something changed: sync shortly instead of waiting for the regular round.
    sync_soon: bool,
    /// When the lists without instant sync were last asked for, and when all of them were.
    polled_at: Option<Instant>,
    polled_all_at: Option<Instant>,
    /// Instant sync: the connections, and the address of each list (the account under nil).
    live: crate::live::Live,
    live_at: std::collections::HashMap<Uuid, String>,
    live_looked: Option<Instant>,
    /// Who has what (to note who gave it away) and which nudges were shown (nudge.rs).
    people: nudge::People,
    focused: bool,
    nudged: nudge::Seen,
    /// Android: asked (once each start) to allow notifications for nudges.
    #[cfg(target_os = "android")]
    nudges_asked: bool,
    sync_error: Option<String>,
    share_dialog: Option<ShareDialog>,
    note_share: Option<NoteShareDialog>,
    /// The "How family sharing works" guide is open.
    hub_guide: bool,
    /// Help is open, with what's typed in its search box.
    help: Option<String>,
    /// "Start a household": the id its code is being made for.
    household_making: Option<Uuid>,
    /// Lists getting a code, to be shared with the household once they have it.
    household_pending: std::collections::HashSet<Uuid>,
    /// Codes of lists shared with the household that are being joined.
    household_joining: std::collections::HashSet<String>,
    household_error: Option<String>,
    /// The household's hub is too old for households (it drops the lists shared with it).
    household_old_hub: bool,
    /// The household was asked for in full since RustDo started.
    household_checked: bool,
    /// Whether an account round came back since RustDo started.
    account_checked: bool,
    /// "Start a household" on your own hub instead of RustDo sharing (`None`: not picked yet).
    household_own_hub: Option<bool>,
    /// "Leave household" asked to confirm.
    household_leave: bool,
    // "Sync my devices"
    account_rx: Option<Receiver<account::Done>>,
    account_last: Option<Instant>,
    account_soon: bool,
    account_error: Option<String>,
    account_dialog: Option<AccountDialog>,
    ms_import: Option<MsImportDialog>,
    // Backgrounds
    /// Your own background pictures on this device (id → JPEG).
    bg_images: backgrounds::Images,
    /// Drawn backgrounds: "builtin:<id>" or "custom:<id>" → texture.
    bg_textures: std::collections::HashMap<String, egui::TextureHandle>,
    /// "Background…" for one list (its id), from the list's menu.
    bg_dialog: Option<Uuid>,
    /// Web: a picture picked in the browser, waiting to be stored: (list or app-wide, bytes).
    bg_web_pick: WebPick,
    /// The look last applied: (dark theme, a background showing).
    bg_style: Option<(bool, bool)>,
    /// The zoom last set from Settings › Text size (so Ctrl +/− on desktop isn't undone).
    applied_zoom: Option<f32>,
    /// When the pictures folder was last checked for pictures added elsewhere (a sticky
    /// note's picture added in the companion), so they sync too.
    bg_scanned: Option<Instant>,
    /// Pictures removed by sync whose note textures should be dropped.
    bg_forget: Vec<String>,
    /// Android: RustDo's own photo picker, while it's open.
    #[cfg(target_os = "android")]
    photo_picker: Option<crate::photos::PhotoPicker>,
    /// Android: waiting for the system file picker (imports and backups).
    #[cfg(target_os = "android")]
    picking_file: bool,
    /// A lifted finger's PointerGone, held back one frame so scrolling keeps its fling
    /// (see `hold_back_pointer_gone`).
    held_pointer_gone: bool,
    /// Notes changes up to here are already known to the account sync.
    account_notes_seen: Option<Instant>,
    /// The "What's new" dialog: the releases to describe, newest first.
    whats_new: Option<Vec<changelog::Release>>,
    /// "Get RustDo for your other devices" is open.
    get_apps: bool,
    /// "Import from Google Keep": how to get the export, before picking it.
    keep_help: bool,
    /// Windows, "Import from Microsoft Sticky Notes": how it works, before importing.
    ms_notes_help: bool,
    /// The Settings section showing.
    settings_tab: SettingsTab,
    /// Desktop: the one-time "RustDo keeps running in the tray" message (shown instead of
    /// closing the first time).
    close_hint: bool,
    /// Closing for real (quit completely, or after the message): don't ask again.
    closing: bool,
}

impl TodoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        log::info!(target: "rustdo", "starting RustDo {}", update::CURRENT_VERSION);
        // The device's colour emojis, once its emoji font is read (in the background).
        crate::emoji::install(&cc.egui_ctx);
        let (storage, moved_notice) = Storage::for_platform();
        let bg_images = backgrounds::load(storage.folder().as_deref());
        let mut loaded = storage.load();
        // A load problem is more important to show than the "moved to Documents" notice.
        if loaded.warning.is_none() {
            loaded.warning = moved_notice;
        }
        if let Some(w) = &loaded.warning {
            log::warn!(target: "rustdo", "loading tasks: {w}");
        }
        log::info!(
            target: "rustdo",
            "{} lists, {} tasks; can save: {}",
            loaded.store.lists.len(),
            loaded.store.tasks.len(),
            loaded.can_save
        );
        apply_theme(&cc.egui_ctx, loaded.store.settings.theme);
        i18n::set(loaded.store.settings.language);
        let touch_mode = platform::prefers_touch();
        apply_style(&cc.egui_ctx, touch_mode);
        let notes = notes_ui::Shared::load(if notes::AVAILABLE { storage.folder() } else { None });

        // An automatic update that did finish: forget the attempt.
        if loaded.store.settings.update_attempt.as_deref().is_some_and(|v| {
            changelog::version_key(v) <= changelog::version_key(update::CURRENT_VERSION)
        }) {
            loaded.store.settings.update_attempt = None;
        }

        // "What's new" after an update. A brand-new install (no tasks yet) just records
        // the version: there's nothing "new" to someone who has never used RustDo.
        let mut first_run_dirty = false;
        let people = nudge::people(&loaded.store);
        let settings = &mut loaded.store.settings;
        let whats_new = if settings.last_seen_version.is_none() && loaded.store.tasks.is_empty() {
            settings.last_seen_version = Some(update::CURRENT_VERSION.to_string());
            first_run_dirty = loaded.can_save;
            None
        } else {
            let unseen = changelog::unseen(
                &changelog::releases(),
                settings.last_seen_version.as_deref(),
                update::CURRENT_VERSION,
            );
            (!unseen.is_empty()).then_some(unseen)
        };
        Self {
            touch_mode,
            store: loaded.store,
            storage,
            can_save: loaded.can_save,
            show_nav: false,
            show_settings: false,
            notes_page: false,
            notes,
            // Known from the first frame, so notes the companion shows don't flash up twice.
            companion_running: companion::SUPPORTED && companion::is_running(),
            companion_checked: None,
            link_checked: None,
            confirm_turn_off: None,
            _app_lock: if companion::SUPPORTED { companion::lock_app() } else { None },
            keyboard_shown: false,
            ime: Default::default(),
            window_focused: None,
            update_rx: None,
            update_manual: false,
            update_available: None,
            update_dismissed: false,
            install_rx: None,
            started: Instant::now(),
            startup_checked: false,
            auto_installing: false,
            install_now: false,
            ready_installer: None,
            android_auto: false,
            awaiting_install_permission: false,
            install_permission_help: false,
            update_error_checked: false,
            helper_handled: false,
            pending_restore: None,
            pending_notes_restore: None,
            paste_restore: None,
            backup_day: None,
            last_backup: None,
            backup_pending: false,
            backup_error_shown: false,
            export_nag_dismissed: false,
            insets: [0.0; 4],
            insets_pending: None,
            insets_checked: None,
            pull: 0.0,
            pull_active: false,
            refresh_requested: false,
            list_scroll_y: 0.0,
            list_rect: None,
            #[cfg(target_arch = "wasm32")]
            web_import: Default::default(),
            dirty: first_run_dirty,
            view: View::MyDay,
            selected: None,
            search: String::new(),
            new_task: String::new(),
            new_list: String::new(),
            new_step: String::new(),
            expanded: Default::default(),
            step_inputs: Default::default(),
            last_added: None,
            renaming_list: None,
            list_drag: None,
            show_list: None,
            rename_focus: false,
            confirm_delete_list: None,
            templates_dialog: None,
            fair_dialog: None,
            name_prompt: None,
            chores_filter: None,
            week: Default::default(),
            show_upcoming: None,
            alerts: Vec::new(),
            alerts_shown: 0,
            alerts_open: true,
            toast: loaded.warning.map(|text| Toast { text, undo: None, at: Instant::now() }),
            // Don't pop up the on-screen keyboard as soon as a phone opens the app.
            focus_add: !platform::IS_MOBILE_OR_WEB,
            focus_search: false,
            pending_import: None,
            sync_rx: None,
            sync_jobs: Vec::new(),
            last_sync_at: None,
            sync_soon: false,
            polled_at: None,
            polled_all_at: None,
            live: Default::default(),
            live_at: Default::default(),
            live_looked: None,
            people,
            focused: true,
            nudged: nudge::Seen::load(&storage::data_path()),
            #[cfg(target_os = "android")]
            nudges_asked: false,
            sync_error: None,
            share_dialog: None,
            note_share: None,
            hub_guide: false,
            help: None,
            household_making: None,
            household_pending: Default::default(),
            household_joining: Default::default(),
            household_error: None,
            household_old_hub: false,
            household_checked: false,
            account_checked: false,
            household_own_hub: None,
            household_leave: false,
            account_rx: None,
            account_last: None,
            account_soon: false,
            account_error: None,
            account_dialog: None,
            // Web: back from Microsoft's sign-in page, carry on with the import.
            ms_import: resume_ms_import(&cc.egui_ctx),
            bg_images,
            bg_textures: Default::default(),
            bg_dialog: None,
            bg_web_pick: Default::default(),
            bg_scanned: None,
            bg_forget: Vec::new(),
            #[cfg(target_os = "android")]
            photo_picker: None,
            #[cfg(target_os = "android")]
            picking_file: false,
            held_pointer_gone: false,
            bg_style: None,
            applied_zoom: None,
            account_notes_seen: None,
            whats_new,
            get_apps: false,
            keep_help: false,
            ms_notes_help: false,
            settings_tab: SettingsTab::default(),
            close_hint: false,
            closing: false,
        }
    }

    /// Desktop: choose a RustDo backup to restore, starting in the Backups folder.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn pick_restore_file(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new()
            .set_title(tr("Restore RustDo backup"))
            .add_filter(tr("RustDo backup"), &["json"]);
        if let Some(dir) = self.storage.folder() {
            let backups = dir.join("Backups");
            dialog = dialog.set_directory(if backups.is_dir() { backups } else { dir });
        }
        if let Some(path) = dialog.pick_file() {
            self.read_picked_file(&path);
        }
        let _ = ctx;
    }

    /// Web: the browser's file picker serves both import and restore.
    #[cfg(target_arch = "wasm32")]
    fn pick_restore_file(&mut self, ctx: &egui::Context) {
        self.pick_import_file(ctx);
    }

    /// Android: a backup file from the system file picker.
    #[cfg(target_os = "android")]
    fn pick_restore_file(&mut self, ctx: &egui::Context) {
        self.pick_import_file(ctx);
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn read_picked_file(&mut self, path: &std::path::Path) {
        match std::fs::read(path) {
            Ok(bytes) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.load_import(&name, &bytes);
            }
            Err(e) => self.notify(trf("Couldn't read {path}: {e}", &[("path", &path.display()), ("e", &e)])),
        }
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn pick_import_file(&mut self, _ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title(tr("Import from Microsoft To Do"))
            .add_filter(tr("Microsoft To Do / Outlook export"), &["json", "csv"])
            .add_filter(tr("All files"), &["*"])
            .pick_file();
        if let Some(path) = picked {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    self.load_import(&name, &bytes);
                }
                Err(e) => self.notify(trf("Couldn't read {path}: {e}", &[("path", &path.display()), ("e", &e)])),
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pick_import_file(&mut self, ctx: &egui::Context) {
        let slot = self.web_import.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let file = rfd::AsyncFileDialog::new()
                .add_filter(tr("Microsoft To Do / Outlook export"), &["json", "csv"])
                .pick_file()
                .await;
            if let Some(file) = file {
                let bytes = file.read().await;
                *slot.borrow_mut() = Some((file.file_name(), bytes));
                ctx.request_repaint();
            }
        });
    }

    /// Android: the system file picker; the answer is collected by `picked_file_tick`.
    #[cfg(target_os = "android")]
    fn pick_import_file(&mut self, ctx: &egui::Context) {
        if platform::android_pick_file() {
            self.picking_file = true;
            ctx.request_repaint_after(StdDuration::from_millis(300));
        } else {
            self.notify(tr("Couldn't open Android's file picker."));
        }
    }

    /// Android: a file picked for importing or restoring. A Takeout zip is read straight
    /// from the copy (it can be large); anything else goes the usual way.
    #[cfg(target_os = "android")]
    fn picked_file_tick(&mut self, ctx: &egui::Context) {
        if !self.picking_file {
            return;
        }
        match platform::android_picked_file() {
            platform::PickedFile::Waiting => ctx.request_repaint_after(StdDuration::from_millis(300)),
            platform::PickedFile::Cancelled => self.picking_file = false,
            platform::PickedFile::Failed => {
                self.picking_file = false;
                self.notify(tr("Couldn't read that file."));
            }
            platform::PickedFile::File { path, name } => {
                self.picking_file = false;
                let is_zip = std::fs::File::open(&path)
                    .and_then(|mut f| {
                        let mut head = [0u8; 2];
                        std::io::Read::read_exact(&mut f, &mut head).map(|_| head == *b"PK")
                    })
                    .unwrap_or(false);
                if is_zip {
                    self.finish_keep_import(keep::parse_file(&path, Local::now().naive_local()));
                } else {
                    match std::fs::read(&path) {
                        Ok(bytes) => self.load_import(&name, &bytes),
                        Err(e) => self.notify(trf("Couldn't read {path}: {e}", &[("path", &name), ("e", &e)])),
                    }
                }
                let _ = std::fs::remove_file(&path);
            }
        }
    }

    /// Google Keep: a Takeout zip (or one note's .json).
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn pick_keep_file(&mut self, _ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title(tr("Import from Google Keep"))
            .add_filter(tr("Google Takeout export"), &["zip", "json"])
            .add_filter(tr("All files"), &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.read_picked_file(&path);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pick_keep_file(&mut self, ctx: &egui::Context) {
        let slot = self.web_import.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let file = rfd::AsyncFileDialog::new().add_filter(tr("Google Takeout export"), &["zip", "json"]).pick_file().await;
            if let Some(file) = file {
                let bytes = file.read().await;
                *slot.borrow_mut() = Some((file.file_name(), bytes));
                ctx.request_repaint();
            }
        });
    }

    #[cfg(target_os = "android")]
    fn pick_keep_file(&mut self, ctx: &egui::Context) {
        self.pick_import_file(ctx);
    }

    /// Whether a list has a card on the sticky notes wall (not archived).
    fn list_card_showing(&self, list: Uuid) -> bool {
        notes_ui::lock(&self.notes).notes.card_for(list).is_some_and(|n| !n.archived)
    }

    /// 📌: pins a list (or shows its hidden card), or unpins it.
    fn toggle_pin(&mut self, list: Uuid) {
        let name = self.store.list_name(list).to_string();
        if self.list_card_showing(list) {
            notes_ui::unpin_list(&self.notes, list);
            self.notify(trf("Unpinned “{list}”.", &[("list", &name)]));
        } else {
            notes_ui::pin_list(&self.notes, list, &name);
            self.notify(trf("Pinned “{list}” to your sticky notes.", &[("list", &name)]));
        }
    }

    /// Pinned lists: carries out what was done on their cards (here, or in the background
    /// companion's windows), and gives the cards the lists' current tasks.
    fn pinned_tick(&mut self, ctx: &egui::Context, now: NaiveDateTime) {
        let (lists, actions) = {
            let mut s = notes_ui::lock(&self.notes);
            (s.notes.pinned_lists(), std::mem::take(&mut s.card_actions))
        };
        // Desktop: also what was done on the background companion's cards. Android: ticks
        // on the home-screen widget and reminders shown while RustDo was in the background.
        #[cfg(not(target_arch = "wasm32"))]
        let actions = [actions, crate::pinned::handoff::take()].concat();
        if !actions.is_empty() && crate::pinned::apply(&mut self.store, &actions, now) {
            self.dirty = true;
            // This frame's lists were drawn already: show the change now.
            ctx.request_repaint();
        }
        if notes::AVAILABLE {
            let cards = crate::pinned::cards_from_store(&self.store, lists, now.date());
            notes_ui::set_cards(ctx, &self.notes, cards);
        }
    }

    /// Windows, Microsoft Sticky Notes import: what it reads and what comes across, then
    /// "Import notes" (this PC's Sticky Notes) or a `plum.sqlite` from another PC.
    #[cfg(windows)]
    fn ms_notes_help_dialog(&mut self, ctx: &egui::Context) {
        if !self.ms_notes_help {
            return;
        }
        let found = crate::msnotes::default_path();
        let mut open = true;
        let mut import = false;
        let mut pick = false;
        let mut close = false;
        dialog_window(ctx, tr("Import from Microsoft Sticky Notes"), self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 460.0));
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.7).show(ui, |ui| {
                ui.add(egui::Label::new(tr("RustDo copies the notes the Sticky Notes app keeps on this PC. No sign-in, and Sticky Notes can stay open.")).wrap());
                ui.add_space(6.0);
                ui.label(RichText::new(tr("Before you import")).strong());
                for step in [
                    tr("1. Open Sticky Notes on this PC and wait until all your notes show up. Notes from your phone, another PC or Outlook arrive through your Microsoft account."),
                    tr("2. Click Import notes below."),
                ] {
                    ui.add(egui::Label::new(step).wrap());
                }
                ui.add_space(4.0);
                if found.is_some() {
                    ui.label(RichText::new(tr("✔ Sticky Notes found on this PC.")).color(success()).small());
                } else {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr("Sticky Notes wasn't found on this PC. The newer Sticky Notes inside OneNote keeps its notes in OneNote, which RustDo can't read."))
                                .color(danger())
                                .small(),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(8.0);
                ui.label(RichText::new(tr("From another PC")).strong());
                ui.add(
                    egui::Label::new(tr(
                        "On that PC, copy the file plum.sqlite from %LOCALAPPDATA%\\Packages\\Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe\\LocalState, then choose it here.",
                    ))
                    .wrap(),
                );
                ui.add_space(8.0);
                ui.label(RichText::new(tr("What comes across")).strong());
                ui.add(
                    egui::Label::new(tr(
                        "Each note's text, colour and dates. Formatting such as bold or bullet points, and pictures, aren't brought over. Deleted notes are skipped.",
                    ))
                    .wrap(),
                );
                ui.add(egui::Label::new(RichText::new(tr("Importing again only adds notes you don't have yet.")).weak()).wrap());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let button = egui::Button::new(RichText::new(tr("Import notes")).color(Color32::WHITE)).fill(ACCENT_FILL);
                if ui.add_enabled(found.is_some(), button).clicked() {
                    import = true;
                }
                if ui.button(tr("Choose a plum.sqlite file…")).clicked() {
                    pick = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        if import || pick || close || !open {
            self.ms_notes_help = false;
        }
        let path = if import {
            found
        } else if pick {
            rfd::FileDialog::new()
                .set_title(tr("Import from Microsoft Sticky Notes"))
                .add_filter(tr("Sticky Notes database"), &["sqlite"])
                .pick_file()
        } else {
            None
        };
        if let Some(path) = path {
            self.import_ms_sticky_notes_from(&path);
        }
    }

    /// Android, the web and Linux: Sticky Notes lives on Windows, so either import there and
    /// let Sync my devices bring the notes over, or copy its `plum.sqlite` here.
    #[cfg(not(windows))]
    fn ms_notes_help_dialog(&mut self, ctx: &egui::Context) {
        if !self.ms_notes_help {
            return;
        }
        let mut open = true;
        let mut pick = false;
        let mut close = false;
        let signed_in = self.store.account.is_some();
        dialog_window(ctx, tr("Import from Microsoft Sticky Notes"), self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 460.0));
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.7).show(ui, |ui| {
                ui.add(egui::Label::new(tr("Sticky Notes keeps your notes on a Windows PC, so they come from there.")).wrap());
                ui.add_space(6.0);
                ui.label(RichText::new(tr("The easy way")).strong());
                ui.add(
                    egui::Label::new(tr(
                        "Install RustDo on your Windows PC and import there (Sticky notes › More › Import from Microsoft Sticky Notes). With Sync my devices on, on both, the notes come here too.",
                    ))
                    .wrap(),
                );
                if signed_in {
                    ui.label(RichText::new(tr("✔ Sync my devices is on here.")).color(success()).small());
                }
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Or copy the notes file")).strong());
                for step in [
                    tr("1. On the PC, open Sticky Notes and wait until all your notes show up, then close it."),
                    tr("2. Paste %LOCALAPPDATA%\\Packages\\Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe\\LocalState into File Explorer's address bar."),
                    tr("3. Copy the file plum.sqlite from there to this device (by email, a cloud drive or a USB cable), then choose it below."),
                ] {
                    ui.add(egui::Label::new(step).wrap());
                }
                ui.add_space(8.0);
                ui.label(RichText::new(tr("What comes across")).strong());
                ui.add(
                    egui::Label::new(tr(
                        "Each note's text, colour and dates. Formatting such as bold or bullet points, and pictures, aren't brought over. Deleted notes are skipped.",
                    ))
                    .wrap(),
                );
                ui.add(egui::Label::new(RichText::new(tr("Importing again only adds notes you don't have yet.")).weak()).wrap());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let button = egui::Button::new(RichText::new(tr("Choose a plum.sqlite file…")).color(Color32::WHITE)).fill(ACCENT_FILL);
                if ui.add(button).clicked() {
                    pick = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        if pick || close || !open {
            self.ms_notes_help = false;
        }
        if pick {
            self.pick_ms_notes_file(ctx);
        }
    }

    /// A `plum.sqlite`: it's recognised by `load_import`.
    #[cfg(not(any(windows, target_arch = "wasm32", target_os = "android")))]
    fn pick_ms_notes_file(&mut self, _ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title(tr("Import from Microsoft Sticky Notes"))
            .add_filter(tr("Sticky Notes database"), &["sqlite"])
            .add_filter(tr("All files"), &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.read_picked_file(&path);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pick_ms_notes_file(&mut self, ctx: &egui::Context) {
        let slot = self.web_import.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let file = rfd::AsyncFileDialog::new().add_filter(tr("Sticky Notes database"), &["sqlite"]).pick_file().await;
            if let Some(file) = file {
                let bytes = file.read().await;
                *slot.borrow_mut() = Some((file.file_name(), bytes));
                ctx.request_repaint();
            }
        });
    }

    #[cfg(target_os = "android")]
    fn pick_ms_notes_file(&mut self, ctx: &egui::Context) {
        self.pick_import_file(ctx);
    }

    /// Windows: copies the notes from a Sticky Notes `plum.sqlite`.
    #[cfg(windows)]
    fn import_ms_sticky_notes_from(&mut self, path: &std::path::Path) {
        self.finish_ms_notes_import(crate::msnotes::read(path, Local::now().naive_local()));
    }

    fn finish_ms_notes_import(&mut self, parsed: Result<Vec<notes::StickyNote>, String>) {
        match parsed {
            Ok(found) => {
                let total = found.len();
                let added = notes_ui::lock(&self.notes).import(found);
                self.notes_page = true;
                self.notify(if total == 0 {
                    tr("Sticky Notes has no notes to import.").to_string()
                } else if added == 0 {
                    tr("Nothing new to import: you already have these Sticky Notes.").to_string()
                } else {
                    plural(added, "Imported {n} note from Microsoft Sticky Notes.", "Imported {n} notes from Microsoft Sticky Notes.")
                });
            }
            Err(e) => self.notify(trf("Couldn't read Sticky Notes: {e}", &[("e", &e)])),
        }
    }

    /// Adds the notes from a Google Keep export to the sticky notes.
    fn import_keep(&mut self, bytes: &[u8]) {
        self.finish_keep_import(keep::parse(bytes, Local::now().naive_local()));
    }

    fn finish_keep_import(&mut self, parsed: Result<keep::KeepImport, String>) {
        match parsed {
            Ok(found) => {
                let total = found.notes.len();
                let added = notes_ui::lock(&self.notes).import(found.notes);
                self.notes_page = true;
                self.notify(if total == 0 {
                    tr("Nothing to import: these Keep notes are all in Keep's trash.").to_string()
                } else if added == 0 {
                    tr("Nothing new to import: you already have these Keep notes.").to_string()
                } else {
                    plural(added, "Imported {n} note from Google Keep.", "Imported {n} notes from Google Keep.")
                });
            }
            Err(e) => self.notify(e),
        }
    }

    fn load_import(&mut self, file_name: &str, bytes: &[u8]) {
        // A Microsoft Sticky Notes database (plum.sqlite): into the sticky notes.
        if notes::AVAILABLE && crate::sqlite_file::is_sqlite(bytes) {
            self.finish_ms_notes_import(crate::msnotes::read_bytes(bytes, Local::now().naive_local()));
            return;
        }
        // A Google Takeout zip, or one Keep note: into the sticky notes.
        if notes::AVAILABLE && (bytes.starts_with(b"PK") || keep::looks_like_note(bytes)) {
            self.import_keep(bytes);
            return;
        }
        // A RustDo backup is restored (after confirmation) rather than merged.
        if let Ok(store) = storage::parse_backup(bytes) {
            let carried = notes::parse_backup(bytes).ok().filter(|_| notes::AVAILABLE);
            self.pending_restore = Some((file_name.to_string(), store, carried));
            return;
        }
        // A sticky notes backup (desktop) is merged in (after confirmation).
        if notes::AVAILABLE {
            if let Ok(found) = notes::parse_backup(bytes) {
                self.pending_notes_restore = Some((file_name.to_string(), found));
                return;
            }
        }
        match import::parse_bytes(file_name, bytes) {
            Ok(import) => {
                self.pending_import = Some(PendingImport {
                    file_name: file_name.to_string(),
                    import,
                    include_completed: false,
                });
            }
            Err(e) => self.notify(e),
        }
    }

    // ------------------------------------------------------------------ updates

    /// Whether this copy can update itself silently at startup: the installed Windows app
    /// (a portable exe is left alone; it only shows the banner).
    fn can_auto_update(&self) -> bool {
        cfg!(all(windows, feature = "updates")) && self.store.settings.auto_update && update::is_installed_copy()
    }

    /// Android: whether this build updates itself from GitHub (the APK, not Google Play's).
    fn android_updates(&self) -> bool {
        cfg!(all(target_os = "android", feature = "updates")) && platform::self_update::supported()
    }

    /// Starts an update check: at launch when auto-update is on (Windows), otherwise at
    /// most once a day (desktop and Android; the web app updates itself).
    fn maybe_check_updates(&mut self, ctx: &egui::Context, now: NaiveDateTime) {
        // The web app updates itself, the Store updates a Store copy and Google Play its own.
        if cfg!(target_arch = "wasm32")
            || store_package::is_packaged()
            || platform::self_update::from_play()
            || self.update_rx.is_some()
            || self.update_available.is_some()
        {
            return;
        }
        let at_launch = self.can_auto_update() && !self.startup_checked;
        let due = self
            .store
            .settings
            .last_update_check
            .is_none_or(|last| now - last >= Duration::hours(24) || last > now);
        if self.update_manual || at_launch || (self.store.settings.check_updates && due) {
            self.startup_checked = true;
            self.store.settings.last_update_check = Some(now);
            self.dirty = true;
            self.update_rx = Some(update::check_in_background(ctx.clone()));
        }
    }

    fn poll_updates(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.update_rx {
            if let Ok(result) = rx.try_recv() {
                self.update_rx = None;
                let manual = std::mem::take(&mut self.update_manual);
                match result {
                    CheckResult::Available(release) => {
                        self.update_dismissed = false;
                        // Found right after launch: update straight away, no questions.
                        let version = release.version.clone();
                        // An earlier automatic update to this version didn't finish (we're
                        // still running the old one): don't close RustDo for it again.
                        let failed_before = self.store.settings.update_attempt.as_deref() == Some(version.as_str());
                        let auto = self.can_auto_update()
                            && self.started.elapsed() < AUTO_UPDATE_WINDOW
                            && release.download_url.is_some()
                            && !failed_before;
                        if failed_before {
                            self.notify(trf(
                                "The last automatic update to {version} didn't finish. Use “Update & restart” to try again.",
                                &[("version", &version)],
                            ));
                        }
                        let android_auto = self.android_updates()
                            && self.store.settings.auto_update
                            && release.download_url.is_some()
                            && !failed_before;
                        self.update_available = Some(release);
                        if android_auto {
                            // Downloaded now, installed when you leave RustDo.
                            self.android_auto = true;
                            self.start_download(ctx);
                        }
                        if auto {
                            self.auto_installing = true;
                            self.install_update(ctx);
                            self.notify(trf("Updating RustDo to {version}… it will reopen in a moment.", &[("version", &version)]));
                        }
                    }
                    CheckResult::UpToDate if manual => {
                        self.notify(trf("You're up to date (RustDo {version}).", &[("version", &update::CURRENT_VERSION)]))
                    }
                    CheckResult::Failed(e) if manual => self.notify(trf("Couldn't check for updates: {e}", &[("e", &e)])),
                    _ => {}
                }
            }
        }
        if let Some(rx) = &self.install_rx {
            if let Ok(result) = rx.try_recv() {
                self.install_rx = None;
                match result {
                    Ok(installer) => {
                        if self.android_auto && !self.install_now {
                            if let Some(r) = &self.update_available {
                                platform::self_update::install_when_left(&installer, &r.version);
                            }
                        }
                        self.ready_installer = Some(installer);
                        // An automatic update that took too long to download becomes a
                        // "Restart to update" banner instead of restarting out of the blue.
                        if self.auto_installing && self.started.elapsed() >= AUTO_UPDATE_WINDOW {
                            self.auto_installing = false;
                            self.update_dismissed = false;
                        }
                    }
                    Err(e) => {
                        self.auto_installing = false;
                        self.android_auto = false;
                        self.install_now = false;
                        self.notify(trf("Couldn't download the update: {e}", &[("e", &e)]));
                    }
                }
            }
        }
        // Android: the last update didn't go in (Android said why), and coming back from
        // "Install unknown apps" with it allowed.
        if !ctx.input(|i| i.focused) {
            // Checked again when you come back (an install can fail while you're away).
            self.update_error_checked = false;
        } else if cfg!(target_os = "android") && !self.update_error_checked {
            self.update_error_checked = true;
            if let Some(e) = platform::self_update::take_error() {
                self.notify(trf("The update didn't install: {e}", &[("e", &e)]));
            }
        }
        if self.awaiting_install_permission && ctx.input(|i| i.focused) && platform::self_update::allowed() {
            self.awaiting_install_permission = false;
            self.install_permission_help = false;
            self.install_now = true;
        }
        // Manual "Update & restart": install now. Automatic: wait until you're not typing.
        if self.ready_installer.is_some() && !self.auto_installing_waiting(ctx) && (self.auto_installing || self.install_now) {
            self.launch_installer(ctx);
        }
    }

    /// An automatic update holds off while there's half-typed text that isn't saved yet
    /// (edits to existing tasks save instantly) or a dialog is open.
    fn auto_installing_waiting(&self, _ctx: &egui::Context) -> bool {
        self.auto_installing
            && (!self.new_task.trim().is_empty()
                || !self.new_step.trim().is_empty()
                || !self.new_list.trim().is_empty()
                || self.renaming_list.is_some()
                || self.paste_restore.is_some()
                || self.pending_import.is_some()
                || self.pending_restore.is_some()
                || self.pending_notes_restore.is_some()
                || self.confirm_delete_list.is_some()
                || self.templates_dialog.is_some()
                || self.fair_dialog.is_some()
                || self.name_prompt.is_some()
                || self.share_dialog.is_some())
    }

    /// Android: hands the downloaded APK to Android, which closes RustDo to put it in
    /// (asking first the first time). Without permission to install apps, explains that.
    fn install_apk(&mut self) {
        let Some(apk) = self.ready_installer.clone() else { return };
        self.install_now = false;
        let version = self.update_available.as_ref().map(|r| r.version.clone()).unwrap_or_default();
        if !platform::self_update::allowed() {
            self.install_permission_help = true;
            return;
        }
        self.persist();
        if platform::self_update::install(&apk, &version) {
            self.store.settings.update_attempt = Some(version);
            self.dirty = true;
            self.notify(tr("Installing the update… RustDo closes for a moment, then it's updated."));
        } else {
            let e = platform::self_update::take_error().unwrap_or_else(|| tr("Android refused it").to_string());
            self.notify(trf("The update didn't install: {e}", &[("e", &e)]));
        }
    }

    /// Runs the downloaded installer silently (no wizard; it reopens RustDo when done).
    fn launch_installer(&mut self, ctx: &egui::Context) {
        if cfg!(target_os = "android") {
            self.install_apk();
            return;
        }
        let Some(installer) = self.ready_installer.take() else { return };
        self.install_now = false;
        // Test hook (debug builds only): stop right before installing.
        if cfg!(debug_assertions) && std::env::var_os("RUSTDO_TEST_NO_INSTALL").is_some() {
            self.auto_installing = false;
            self.notify(format!("TEST: would now run {} silently", installer.display()));
            return;
        }
        // The reminder helper runs from this same exe: stop it so the installer can replace it.
        notify::stop_helper();
        // Remember the attempt: if RustDo starts again still on the old version, the update
        // failed and we won't retry it automatically at every start.
        if self.auto_installing {
            self.store.settings.update_attempt = self.update_available.as_ref().map(|r| r.version.clone());
        }
        let mut args = vec![
            "/VERYSILENT".to_string(),
            "/SUPPRESSMSGBOXES".into(),
            "/NORESTART".into(),
            "/CLOSEAPPLICATIONS".into(),
        ];
        // A log next to the tasks, for when an update goes wrong.
        if let Some(dir) = self.storage.folder() {
            args.push(format!("/LOG={}", dir.join("update-install.log").display()));
        }
        log::info!(target: "rustdo", "running the installer {} {args:?}", installer.display());
        match std::process::Command::new(&installer).args(&args).spawn() {
            Ok(_) => {
                // The installer replaces this program, so get out of its way.
                self.persist();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => {
                self.auto_installing = false;
                self.notify(trf("Couldn't start the installer: {e}", &[("e", &e)]));
            }
        }
    }

    fn install_update(&mut self, ctx: &egui::Context) {
        // Already downloaded (e.g. "Restart to update"): install it right away.
        if self.ready_installer.is_some() {
            self.install_now = true;
            return;
        }
        if !self.auto_installing {
            self.install_now = true;
        }
        if self.install_rx.is_some() {
            return;
        }
        let Some(release) = self.update_available.clone() else { return };
        if (cfg!(windows) || self.android_updates()) && self.start_download(ctx) {
            self.notify(tr("Downloading the update…"));
            return;
        }
        // Android (APK) and anything without an installer: open the download in the browser.
        let url = release.download_url.unwrap_or(release.notes_url);
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }

    /// Downloads the update's installer or APK in the background. False where there's
    /// nothing to download (or this build can't).
    fn start_download(&mut self, ctx: &egui::Context) -> bool {
        #[cfg(all(any(windows, target_os = "android"), feature = "updates"))]
        if let Some(release) = &self.update_available {
            if let (Some(url), Some(name)) = (release.download_url.clone(), release.download_name.clone()) {
                let sha256 = release.sha256.clone();
                let (tx, rx) = std::sync::mpsc::channel();
                let ctx2 = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(update::download_installer(&url, &name, sha256.as_deref()));
                    ctx2.request_repaint();
                });
                self.install_rx = Some(rx);
                return true;
            }
        }
        let _ = ctx;
        false
    }

    /// Android: "Allow RustDo to install updates", shown when Android doesn't let it yet.
    fn install_permission_dialog(&mut self, ctx: &egui::Context) {
        if !self.install_permission_help {
            return;
        }
        let mut open = true;
        let mut close = false;
        dialog_window(ctx, tr("Allow RustDo to install updates"), self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_width(dialog_width(ui, 380.0));
            ui.add(egui::Label::new(tr("Android asks you once to let RustDo install apps, so it can put in its own updates from GitHub (only RustDo's, signed like this one; Android checks).")).wrap());
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr("In the page that opens, turn on “Allow from this source”, then come back: the update installs.")).weak()).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(tr("Open Android settings")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                    platform::self_update::open_settings();
                    self.awaiting_install_permission = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        if !open || close {
            self.install_permission_help = false;
            self.awaiting_install_permission = false;
        }
    }

    /// Web app: "RustDo is also an app", with the Microsoft Store, Android and Linux (the
    /// one for this device first) and "More…". Closing it hides it for good in this browser.
    fn apps_banner(&mut self, ui: &mut egui::Ui) {
        if !cfg!(target_arch = "wasm32") || self.store.settings.apps_banner_closed {
            return;
        }
        #[derive(Clone, Copy, PartialEq)]
        enum App {
            Windows,
            WindowsExe,
            Android,
            Play,
            Linux,
        }
        let v = update::CURRENT_VERSION;
        let repo = update::REPO;
        let link = |app: App| match app {
            App::Windows => "https://apps.microsoft.com/detail/9PK0DF0QBWWM".to_string(),
            App::WindowsExe => format!("https://github.com/{repo}/releases/download/v{v}/RustDo-{v}-setup.exe"),
            App::Android => format!("https://github.com/{repo}/releases/download/v{v}/RustDo-{v}.apk"),
            App::Play => PLAY_TESTING.to_string(),
            App::Linux => format!("https://github.com/{repo}/releases/tag/v{v}"),
        };
        let mut apps = [App::Windows, App::WindowsExe, App::Android, App::Play, App::Linux];
        let here = platform::user_agent().to_lowercase();
        if here.contains("android") {
            apps = [App::Play, App::Android, App::Windows, App::WindowsExe, App::Linux];
        } else if here.contains("linux") || here.contains("cros") {
            apps = [App::Linux, App::Windows, App::WindowsExe, App::Android, App::Play];
        }
        let mut close = false;
        let mut more = false;
        egui::Frame::group(ui.style())
            .fill(accent().gamma_multiply(0.12))
            .stroke(Stroke::new(1.0_f32, accent().gamma_multiply(0.6)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("RustDo is also an app")).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(egui::Button::new("✖").frame(false)).tip(tr("Close (it won't come back)")).clicked() {
                            close = true;
                        }
                    });
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(tr("Reminders that pop up even when it's closed, sticky notes on your desktop, and a home-screen widget. Free, like this one."))
                            .weak()
                            .small(),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for app in apps {
                        let label = match app {
                            App::Windows => tr("Microsoft Store"),
                            App::WindowsExe => tr("Windows (.exe)"),
                            App::Android => tr("Android"),
                            App::Play => tr("Google Play (early access)"),
                            App::Linux => tr("Linux"),
                        };
                        let tip = match app {
                            App::Windows => tr("Get RustDo from the Microsoft Store for Windows"),
                            App::WindowsExe => tr("Download the Windows installer (.exe), without the Store. A portable .exe is under More…"),
                            App::Android => tr("Download the Android app (APK)"),
                            App::Play => tr("RustDo is coming to Google Play: testers needed. Join early and help it get there"),
                            App::Linux => tr("Downloads for Linux: .deb, .rpm, AppImage"),
                        };
                        let button = egui::Button::new(RichText::new(format!("      {label}")).color(Color32::WHITE)).fill(ACCENT_FILL).min_size(Vec2::new(0.0, 30.0));
                        let r = ui.add(button).on_hover_text(tip);
                        // A small picture at the button's left: original pictograms, not the
                        // platforms' own logos.
                        let c = Pos2::new(r.rect.left() + 15.0, r.rect.center().y);
                        let p = ui.painter();
                        let white = Color32::WHITE;
                        match app {
                            App::Windows | App::WindowsExe => {
                                for (dx, dy) in [(-4.5, -4.5), (0.5, -4.5), (-4.5, 0.5), (0.5, 0.5)] {
                                    p.rect_filled(Rect::from_min_size(c + Vec2::new(dx, dy), Vec2::splat(4.0)), 0.5, white);
                                }
                            }
                            App::Android | App::Play => {
                                let phone = Rect::from_center_size(c, Vec2::new(9.0, 15.0));
                                p.rect_stroke(phone, 2.0, Stroke::new(1.5_f32, white), egui::StrokeKind::Inside);
                                p.circle_filled(Pos2::new(c.x, phone.bottom() - 2.5), 1.0, white);
                            }
                            App::Linux => {
                                let screen = Rect::from_center_size(c, Vec2::new(14.0, 11.0));
                                p.rect_stroke(screen, 1.5, Stroke::new(1.5_f32, white), egui::StrokeKind::Inside);
                                let s = Stroke::new(1.3_f32, white);
                                p.line_segment([c + Vec2::new(-4.0, -2.5), c + Vec2::new(-1.5, 0.0)], s);
                                p.line_segment([c + Vec2::new(-1.5, 0.0), c + Vec2::new(-4.0, 2.5)], s);
                                p.line_segment([c + Vec2::new(0.5, 2.5), c + Vec2::new(4.0, 2.5)], s);
                            }
                        }
                        if r.clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(link(app)));
                        }
                    }
                    if ui.button(tr("More…")).on_hover_text(tr("Every download, and the RustDo Hub")).clicked() {
                        more = true;
                    }
                });
            });
        ui.add_space(6.0);
        if close {
            self.store.settings.apps_banner_closed = true;
            self.dirty = true;
        }
        if more {
            self.get_apps = true;
        }
    }

    fn update_banner(&mut self, ui: &mut egui::Ui) {
        if self.update_dismissed {
            return;
        }
        let Some(release) = self.update_available.clone() else { return };
        let mut install = false;
        egui::Frame::group(ui.style())
            .fill(accent().gamma_multiply(0.18))
            .stroke(Stroke::new(1.0_f32, accent()))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(trf("RustDo {version} is available.", &[("version", &release.version)])).strong());
                    let busy = self.install_rx.is_some() || (self.auto_installing && self.ready_installer.is_some());
                    let android = cfg!(target_os = "android") && self.android_updates();
                    let label = if android && busy {
                        tr("Downloading…")
                    } else if android {
                        tr("Install now")
                    } else if self.auto_installing && self.ready_installer.is_some() {
                        tr("Updating when you finish typing…")
                    } else if busy {
                        tr("Downloading…")
                    } else if self.ready_installer.is_some() {
                        tr("Restart to update")
                    } else if cfg!(windows) {
                        tr("Update & restart")
                    } else {
                        tr("Update now")
                    };
                    if ui
                        .add_enabled(!busy, egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(ACCENT_FILL))
                        .clicked()
                    {
                        install = true;
                    }
                    if android && self.android_auto && self.ready_installer.is_some() {
                        ui.label(RichText::new(tr("Or it installs when you leave RustDo.")).weak());
                    }
                    ui.hyperlink_to(tr("What's new"), &release.notes_url);
                    if ui.button(tr("Later")).clicked() {
                        self.update_dismissed = true;
                    }
                });
            });
        ui.add_space(6.0);
        if install {
            let ctx = ui.ctx().clone();
            self.install_update(&ctx);
        }
    }

    /// The ⚙ button: Settings as a pane on the right on wide screens, a full page on
    /// phones. Pressing it again (or ✖, or Escape) closes it.
    fn settings_button(&mut self, ui: &mut egui::Ui, _narrow: bool) {
        if ui.add(egui::Button::new("⚙").selected(self.show_settings)).tip(tr("Settings")).clicked() {
            self.show_settings = !self.show_settings;
        }
    }

    /// Wide screens: Settings as a full-height pane on the right (where a task's details
    /// go), with room for each section.
    fn settings_pane(&mut self, ctx: &egui::Context) {
        let side = self.side_frame(ctx);
        let mut close = false;
        egui::SidePanel::right("settings_pane")
            .frame(side)
            .resizable(true)
            .default_width(420.0)
            .width_range(340.0..=600.0)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("Settings")).size(20.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = small_btn(ui, "✖").tip(tr("Close")).clicked();
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    self.settings_contents(ui);
                    ui.add_space(24.0);
                });
            });
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_settings = false;
        }
    }

    /// Phones: settings as their own scrolling page with a Back button.
    fn settings_page(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if back_button(ui, tr("Back")).clicked() {
                    self.show_settings = false;
                }
                ui.label(RichText::new(tr("Settings")).size(20.0).strong());
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                self.settings_contents(ui);
                ui.add_space(24.0);
            });
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_settings = false;
        }
    }

    /// Done with settings: closes the pop-up menu, or leaves the phone settings page.
    fn close_settings(&mut self, ui: &mut egui::Ui) {
        ui.close_menu();
        self.show_settings = false;
    }

    fn settings_contents(&mut self, ui: &mut egui::Ui) {
        // Sections as tabs: one at a time, so it's short and easy to scan.
        ui.horizontal_wrapped(|ui| {
            for tab in SettingsTab::ALL {
                if ui.selectable_label(self.settings_tab == tab, tab.label()).clicked() {
                    self.settings_tab = tab;
                }
            }
        });
        ui.add_space(6.0);
        match self.settings_tab {
            SettingsTab::Appearance => card(ui, |ui| self.settings_appearance(ui)),
            SettingsTab::Reminders => {
                card(ui, |ui| self.notification_menu_items(ui));
                if companion::SUPPORTED {
                    card(ui, |ui| self.companion_menu_items(ui));
                }
            }
            SettingsTab::Sync => {
                card(ui, |ui| self.account_menu_items(ui));
                card(ui, |ui| self.sharing_menu_items(ui));
            }
            SettingsTab::Backups => card(ui, |ui| self.backup_menu_items(ui)),
            SettingsTab::About => card(ui, |ui| self.settings_about(ui)),
        }
    }

    /// Settings › Appearance: language, background, clock, sharp text.
    fn settings_appearance(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("Language")).strong());
        let mut language = self.store.settings.language;
        egui::ComboBox::from_id_salt("language")
            .selected_text(language.label())
            .show_ui(ui, |ui| {
                for l in i18n::Language::ALL {
                    ui.selectable_value(&mut language, l, l.label());
                }
            });
        if language != self.store.settings.language {
            self.store.settings.language = language;
            i18n::set(language);
            // The default list follows the language while it still has its default name.
            let default = self.store.default_list;
            if let Some(list) = self.store.lists.iter_mut().find(|l| l.id == default) {
                if i18n::default_list_names().contains(&list.name.as_str()) {
                    list.name = tr("Tasks").to_string();
                }
            }
            self.dirty = true;
        }
        ui.separator();
        ui.label(RichText::new(tr("Background")).strong());
        self.background_picker(ui, None);
        let any = self.store.settings.background != Background::None || !self.store.settings.list_backgrounds.is_empty();
        if any {
            ui.horizontal(|ui| {
                ui.label(tr("Dim background"));
                let mut dim = self.store.settings.background_dim;
                if ui.add(egui::Slider::new(&mut dim, 0.0..=0.9).show_value(false)).changed() {
                    self.store.settings.background_dim = (dim * 20.0).round() / 20.0;
                    self.dirty = true;
                }
            });
        }
        ui.separator();
        ui.label(RichText::new(tr("Accessibility")).strong());
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Text size"));
            for pct in [100, 125, 150, 175, 200] {
                let v = pct as f32 / 100.0;
                let on = (self.store.settings.text_scale - v).abs() < 0.01;
                if ui.selectable_label(on, format!("{pct}%")).clicked() && !on {
                    self.store.settings.text_scale = v;
                    self.dirty = true;
                }
            }
        });
        if !cfg!(target_os = "android") && !cfg!(target_arch = "wasm32") {
            ui.label(RichText::new(tr("Ctrl + and Ctrl − zoom too. Screen readers such as Narrator, NVDA and Orca can read RustDo, and Tab moves between buttons and fields.")).weak().small());
        }
        if cfg!(target_arch = "wasm32") {
            if ui.checkbox(&mut self.store.settings.read_aloud, tr("Read aloud")).changed() {
                self.dirty = true;
            }
            ui.label(RichText::new(tr("Says the button or field you move to with Tab, in your browser's voice. For a full screen reader, use the RustDo app for Windows or Linux.")).weak().small());
        }
        ui.separator();
        ui.label(RichText::new(tr("Time")).strong());
        let s = &mut self.store.settings;
        if ui.radio_value(&mut s.clock_24h, false, tr("12-hour clock (9:30 PM)")).changed()
            | ui.radio_value(&mut s.clock_24h, true, tr("24-hour clock (21:30)")).changed()
        {
            self.dirty = true;
        }
        if cfg!(target_os = "android") || platform::web_touch_screen() {
            if ui.checkbox(&mut self.store.settings.crisp_text, tr("Sharp text")).changed() {
                self.dirty = true;
            }
            let native = ui.ctx().native_pixels_per_point().unwrap_or(1.0);
            ui.label(
                RichText::new(trf(
                    "Rounds the screen scale to whole pixels so letters render evenly (screen {native}x, drawn at {drawn}x). Turn off if things look too big.",
                    &[("native", &format!("{native:.3}")), ("drawn", &format!("{:.3}", ui.ctx().pixels_per_point()))],
                ))
                .weak()
                .small(),
            );
        }
        // Desktop: where sticky notes are, and how one gets onto the desktop.
        if notes::SUPPORTED {
            ui.separator();
            ui.label(RichText::new(tr("Sticky notes")).strong());
            ui.add(
                egui::Label::new(
                    RichText::new(tr(
                        "Your notes are on the Sticky notes wall in this window. To keep one on your desktop as its own window, click 🖥 on it; closing that window puts it back on the wall only. Notes never go on the desktop by themselves.",
                    ))
                    .weak()
                    .small(),
                )
                .wrap(),
            );
        }
    }

    /// Settings › About: version and updates, help, other devices and links.
    fn settings_about(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("RustDo {}", update::CURRENT_VERSION)).strong());
            if ui.button(tr("What's new")).clicked() {
                self.whats_new = Some(changelog::releases());
                self.close_settings(ui);
            }
            if ui.button(tr("❓ Help")).clicked() {
                self.help = Some(String::new());
                self.close_settings(ui);
            }
        });
        ui.hyperlink_to(tr("🔒 Privacy policy"), update::PRIVACY);
        ui.hyperlink_to(tr("Accessibility statement"), update::ACCESSIBILITY);
        ui.add(
            egui::Label::new(
                RichText::new(tr("No accounts, ads or tracking. It explains what sharing and sync send (encrypted), and how to delete it."))
                    .weak()
                    .small(),
            )
            .wrap(),
        );
        ui.separator();
        if cfg!(target_arch = "wasm32") {
            ui.label(RichText::new(tr("The web app updates itself automatically.")).weak());
        } else if store_package::is_packaged() {
            ui.label(RichText::new(tr("Updates come from the Microsoft Store.")).weak());
        } else if platform::self_update::from_play() {
            ui.label(RichText::new(tr("Updates come from Google Play.")).weak());
        } else {
            if ui.checkbox(&mut self.store.settings.check_updates, tr("Check for updates daily")).changed() {
                self.dirty = true;
            }
            if cfg!(windows) {
                let installed = update::is_installed_copy();
                let r = ui.add_enabled(
                    installed,
                    egui::Checkbox::new(&mut self.store.settings.auto_update, tr("Install updates automatically")),
                );
                if r.changed() {
                    self.dirty = true;
                }
                let note = if installed {
                    tr("Checks each time RustDo opens and updates itself silently, then reopens.")
                } else {
                    tr("Only for the installed version (this is the portable exe).")
                };
                ui.label(RichText::new(note).weak().small());
            }
            if cfg!(target_os = "android") && self.android_updates() {
                let r = ui.add_enabled(
                    self.store.settings.check_updates,
                    egui::Checkbox::new(&mut self.store.settings.auto_update, tr("Install updates automatically")),
                );
                if r.changed() {
                    self.dirty = true;
                }
                ui.label(
                    RichText::new(tr("Downloads new versions from GitHub and installs them when you leave RustDo. Android asks once to allow RustDo to install apps."))
                        .weak()
                        .small(),
                );
                if !platform::self_update::allowed() && ui.button(tr("Allow installing updates…")).clicked() {
                    self.install_permission_help = true;
                }
            }
            ui.label(
                RichText::new(tr("Asks GitHub for the latest version. No task data is sent."))
                    .weak()
                    .small(),
            );
            let checking = self.update_rx.is_some();
            if ui.add_enabled(!checking, egui::Button::new(tr("Check now"))).clicked() {
                self.update_manual = true;
                self.update_available = None;
                self.close_settings(ui);
            }
        }
        self.help_menu_items(ui);
        #[cfg(target_os = "android")]
        {
            ui.separator();
            let (jni, content) = platform::android_inset_sources();
            let fmt = |v: Option<[i32; 4]>| {
                v.map_or("none".to_string(), |[l, t, r, b]| format!("{t} top, {b} bottom, {l}/{r} sides"))
            };
            ui.label(
                RichText::new(format!("Screen edges (px): system {} · window {}", fmt(jni), fmt(content)))
                    .weak()
                    .small(),
            );
        }
        ui.separator();
        // The full Releases page: newest version first, with every earlier one below.
        let releases = format!("https://github.com/{}/releases", update::REPO);
        if ui.button(tr("⬇ Get RustDo for your other devices…")).on_hover_text(tr("Windows, Android, Linux, the web app and the Hub")).clicked() {
            self.get_apps = true;
            ui.close_menu();
        }
        if !cfg!(target_arch = "wasm32") {
            ui.hyperlink_to(tr("Downloads & release notes"), releases);
        }
        ui.hyperlink_to(tr("Join the RustDo Discord"), update::DISCORD)
            .on_hover_text(tr("Chat, ideas and help: opens in your browser"));
        ui.hyperlink_to(tr("Project page"), format!("https://github.com/{}", update::REPO));
    }

    /// Windows: starts the background reminder helper shortly after launch (and again
    /// whenever the setting changes), so reminders still pop up after RustDo is closed.
    fn maybe_start_helper(&mut self) {
        if self.helper_handled || self.started.elapsed() < StdDuration::from_secs(1) || !self.can_save {
            return;
        }
        self.helper_handled = true;
        // Make sure the helper reads the current setting from disk before it starts.
        if self.dirty {
            self.persist();
        }
        // Start (or wake, or stop) the background companion and keep its sign-in entry current.
        if companion::SUPPORTED {
            let settings = self.store.settings.clone();
            std::thread::spawn(move || companion::ensure(&settings));
        } else if cfg!(windows) {
            notify::register_app();
        }
    }

    /// Settings › Help (desktop): the log, and a summary to paste into a problem report.
    fn help_menu_items(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        {
            ui.separator();
            ui.label(RichText::new(tr("Help")).strong());
            ui.add(
                egui::Label::new(
                    RichText::new(tr("Something not working? Copy the diagnostic info and send it with your report."))
                        .weak()
                        .small(),
                )
                .wrap(),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Copy diagnostic info")).on_hover_text(tr("Version, system and the last lines of the log")).clicked() {
                    platform::copy_text(ui.ctx(), diagnostic_report());
                    self.close_settings(ui);
                    self.notify(tr("Diagnostic info copied. Paste it into your message or the Discord."));
                }
                if let Some(dir) = diagnostics::log_dir() {
                    if ui.button(tr("Open logs folder")).on_hover_text(dir.display().to_string()).clicked() {
                        let _ = std::fs::create_dir_all(&dir);
                        self.close_settings(ui);
                        platform::open_folder(&dir);
                    }
                }
            });
        }
        #[cfg(target_os = "android")]
        {
            ui.separator();
            ui.label(RichText::new(tr("Help")).strong());
            ui.add(
                egui::Label::new(
                    RichText::new(tr("Something not working? Copy the diagnostic info and send it with your report. It includes RustDo's recent log, also from the time before it was last closed."))
                        .weak()
                        .small(),
                )
                .wrap(),
            );
            if ui.button(tr("Copy diagnostic info")).clicked() {
                platform::copy_text(ui.ctx(), android_diagnostic_report());
                self.close_settings(ui);
                self.notify(tr("Diagnostic info copied. Paste it into your message or the Discord."));
            }
        }
        let _ = ui;
    }

    /// Desktop: once a second, see whether the companion runs, pick up notes it saved, and
    /// come to the front if its tray icon's "Open RustDo" asked.
    /// How often to sync with the hub or RustDo sharing: every 30 seconds while RustDo is the
    /// window in use, every 2 minutes in the background (a window left open all day would
    /// otherwise ask 2,880 times a day). Changes made here still go up within 2 seconds.
    fn sync_every(&self) -> StdDuration {
        StdDuration::from_secs(if self.window_focused == Some(false) { 120 } else { 30 })
    }

    /// Opened from a RustDo link (rustdo.app/join#CODE or /sync#KEY): the web app when it
    /// starts, the Android app whenever a link opens it. Opens the dialog, filled in.
    fn link_tick(&mut self, ctx: &egui::Context) {
        let due = if cfg!(target_os = "android") {
            self.link_checked.is_none_or(|t| t.elapsed() >= StdDuration::from_secs(1))
        } else {
            ctx.cumulative_pass_nr() == 0
        };
        if !due {
            return;
        }
        self.link_checked = Some(Instant::now());
        if cfg!(target_os = "android") {
            ctx.request_repaint_after(StdDuration::from_secs(1));
        }
        match platform::take_link() {
            Some(platform::Link::Join(code)) => {
                self.open_share_dialog(None);
                if let Some(d) = self.share_dialog.as_mut() {
                    d.own_hub = false;
                    d.code = code;
                }
                self.show_settings = false;
            }
            Some(platform::Link::Sync(key)) => {
                if self.store.account.is_some() {
                    platform::clear_link();
                    self.notify(tr("Sync is already on on this device. To use another sync key, turn it off in Settings first."));
                } else {
                    self.account_dialog = Some(AccountDialog {
                        own_hub: false,
                        moving: false,
                        renew: None,
                        hub: String::new(),
                        join: true,
                        key,
                        busy: false,
                        error: None,
                        show_key: None,
                    });
                    self.show_settings = false;
                }
            }
            Some(platform::Link::Open(view)) => {
                // From the widget: its list (if it still exists), task details closed.
                let exists = match view {
                    View::List(id) => self.store.lists.iter().any(|l| l.id == id),
                    _ => true,
                };
                if exists {
                    self.view = view;
                    self.notes_page = false;
                    self.search.clear();
                    self.show_nav = false;
                    self.show_settings = false;
                    self.selected = None;
                }
            }
            None => {}
        }
    }

    fn companion_tick(&mut self, ctx: &egui::Context) {
        if !companion::SUPPORTED {
            return;
        }
        if self.companion_checked.is_some_and(|t| t.elapsed() < StdDuration::from_secs(1)) {
            return;
        }
        self.companion_checked = Some(Instant::now());
        self.companion_running = companion::is_running();
        notes_ui::lock(&self.notes).reload_if_changed();
        if companion::take_quit_app_request() {
            // The tray's "Quit RustDo completely".
            self.closing = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if companion::take_show_app_request() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        ctx.request_repaint_after(StdDuration::from_secs(1));
    }

    /// Desktop: the first time the window is closed while the background helper keeps
    /// running, say where RustDo went (the tray) and offer to quit completely.
    fn close_hint_check(&mut self, ctx: &egui::Context) {
        if !companion::SUPPORTED || self.closing {
            return;
        }
        let s = &self.store.settings;
        if ctx.input(|i| i.viewport().close_requested()) && companion::wanted(s) && !s.close_hint_seen {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.close_hint = true;
        }
        if !self.close_hint {
            return;
        }
        let what = if s.companion && companion::reminders_when_closed(s) {
            tr("Your sticky notes stay on the desktop and reminders keep coming.")
        } else if s.companion {
            tr("Your sticky notes stay on the desktop.")
        } else {
            tr("Reminders keep coming.")
        };
        let mut choice = None;
        dialog_window(ctx, tr("RustDo keeps running in the tray"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 420.0));
            ui.add(egui::Label::new(what).wrap());
            ui.add(egui::Label::new(tr("Find it by the RustDo icon near the clock: it opens RustDo again or quits it completely. You can change this in Settings › Reminders.")).wrap());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add(egui::Button::new(RichText::new(tr("OK, close the window")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                    choice = Some(false);
                }
                if ui.button(tr("Quit RustDo completely")).clicked() {
                    choice = Some(true);
                }
            });
        });
        if let Some(quit) = choice {
            self.close_hint = false;
            self.closing = true;
            self.store.settings.close_hint_seen = true;
            self.persist();
            if quit {
                companion::request_quit();
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Settings › Reminders › When RustDo is closed (desktop): the companion and its tray icon.
    fn companion_menu_items(&mut self, ui: &mut egui::Ui) {
        if !companion::SUPPORTED {
            return;
        }
        ui.label(RichText::new(tr("When RustDo is closed")).strong());
        let s = &mut self.store.settings;
        let mut changed = ui
            .checkbox(&mut s.companion, tr("Keep sticky notes running in the background"))
            .on_hover_text(tr("A tray icon keeps your sticky notes on the desktop after you close RustDo."))
            .changed();
        let sign_in = if cfg!(windows) { tr("Start with Windows") } else { tr("Start when I sign in") };
        changed |= ui
            .add_enabled(s.companion, egui::Checkbox::new(&mut s.companion_autostart, sign_in))
            .changed();
        if cfg!(windows) {
            changed |= ui
                .add_enabled(s.notifications, egui::Checkbox::new(&mut s.background_reminders, tr("Remind me even when RustDo is closed")))
                .on_hover_text(tr("RustDo keeps running in the tray to show reminders."))
                .changed();
        }
        let note = if !s.companion {
            tr("Sticky notes show only while RustDo is open.")
        } else if cfg!(windows) {
            tr("The RustDo tray icon (by the clock) opens RustDo, adds a note, or shows and hides notes. Reminders keep arriving after you close RustDo.")
        } else {
            tr("The RustDo tray icon opens RustDo, adds a note, or shows and hides notes. GNOME needs the AppIndicator extension to show tray icons.")
        };
        ui.add(egui::Label::new(RichText::new(note).weak().small()).wrap());
        if changed {
            self.dirty = true;
            self.helper_handled = false; // start, wake or stop the companion
        }
        if self.companion_running && ui.button(tr("Quit RustDo completely")).on_hover_text(tr("Closes this window and the tray icon. RustDo starts again when you open it.")).clicked() {
            companion::request_quit();
            self.closing = true;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    // ------------------------------------------------------------------ backgrounds

    /// The background for what's on screen: the open list's own, else the app's. Pages
    /// meant for reading (Settings on a phone, Show list) stay plain.
    fn current_background(&self) -> Background {
        if self.show_list.is_some() || self.show_settings {
            return Background::None;
        }
        if let (View::List(id), false) = (self.view, self.notes_page) {
            if let Some(b) = self.store.settings.list_backgrounds.get(&id) {
                return b.clone();
            }
        }
        self.store.settings.background.clone()
    }

    /// The texture for a background (made once, then kept).
    fn bg_texture(&mut self, ctx: &egui::Context, bg: &Background) -> Option<egui::TextureHandle> {
        let (key, image) = match bg {
            Background::None => return None,
            Background::Builtin(id) => {
                let key = format!("builtin:{id}");
                if let Some(t) = self.bg_textures.get(&key) {
                    return Some(t.clone());
                }
                let b = backgrounds::builtin(id)?;
                let (w, h) = (480, 300);
                (key, egui::ColorImage::from_rgba_unmultiplied([w, h], &backgrounds::render_builtin(b, w, h)))
            }
            Background::Custom(id) => {
                let key = format!("custom:{id}");
                if let Some(t) = self.bg_textures.get(&key) {
                    return Some(t.clone());
                }
                let (w, h, px) = backgrounds::decode(self.bg_images.get(id)?)?;
                (key, egui::ColorImage::from_rgba_unmultiplied([w, h], &px))
            }
        };
        let texture = ctx.load_texture(&key, image, egui::TextureOptions::LINEAR);
        self.bg_textures.insert(key, texture.clone());
        Some(texture)
    }

    /// Draws the background behind everything, toned down by the Dim setting. Returns
    /// whether one is showing.
    fn paint_background(&mut self, ctx: &egui::Context) -> bool {
        let bg = self.current_background();
        let Some(texture) = self.bg_texture(ctx, &bg) else { return false };
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.image(texture.id(), screen, cover_uv(texture.size_vec2(), screen.size()), Color32::WHITE);
        let base = if ctx.style().visuals.dark_mode { egui::Visuals::dark() } else { egui::Visuals::light() }.panel_fill;
        let dim = (self.store.settings.background_dim.clamp(0.0, 0.9) * 255.0) as u8;
        painter.rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), dim));
        true
    }

    /// Over a background: panels let it show through and task rows become see-through
    /// cards; without one, the normal look.
    fn apply_background_style(&mut self, ctx: &egui::Context, showing: bool) {
        let dark = ctx.style().visuals.dark_mode;
        if self.bg_style == Some((dark, showing)) {
            return;
        }
        self.bg_style = Some((dark, showing));
        DARK_THEME.store(dark, std::sync::atomic::Ordering::Relaxed);
        let v = readable_visuals(dark, showing);
        ctx.set_visuals(v);
    }

    /// The frame for the side panels (menu, details): a little see-through over a background.
    fn side_frame(&self, ctx: &egui::Context) -> egui::Frame {
        let frame = egui::Frame::side_top_panel(&ctx.style());
        if self.bg_style.is_some_and(|(_, showing)| showing) {
            let p = if ctx.style().visuals.dark_mode { egui::Visuals::dark() } else { egui::Visuals::light() }.panel_fill;
            frame.fill(Color32::from_rgba_unmultiplied(p.r(), p.g(), p.b(), 200))
        } else {
            frame
        }
    }

    /// Sets the app-wide background (`target` None) or a list's (`Some(list)`; `None` value =
    /// use the app background).
    fn set_background(&mut self, target: Option<Uuid>, value: Option<Background>) {
        match (target, value) {
            (None, value) => self.store.settings.background = value.unwrap_or_default(),
            (Some(list), Some(value)) => {
                self.store.settings.list_backgrounds.insert(list, value);
            }
            (Some(list), None) => {
                self.store.settings.list_backgrounds.remove(&list);
            }
        }
        self.dirty = true;
    }

    /// Stores a picked picture (shrunk to a JPEG copy) and uses it.
    fn add_picture(&mut self, target: PicFor, bytes: &[u8]) {
        match backgrounds::prepare(bytes) {
            Ok(jpeg) => {
                let id = backgrounds::image_id(&jpeg);
                if let Err(e) = backgrounds::save(self.storage.folder().as_deref(), &id, &jpeg) {
                    self.notify(e);
                    return;
                }
                self.bg_images.insert(id.clone(), jpeg);
                let picture = Background::Custom(id);
                match target {
                    PicFor::App => self.set_background(None, Some(picture)),
                    PicFor::List(list) => self.set_background(Some(list), Some(picture)),
                    PicFor::Note(note) => {
                        let mut s = notes_ui::lock(&self.notes);
                        if let Some(n) = s.notes.get_mut(note) {
                            n.picture = Some(picture);
                            s.changed();
                        }
                    }
                }
            }
            Err(e) => self.notify(e),
        }
    }

    /// Picks up pictures stored by another RustDo process (a sticky note's picture added
    /// in the companion), so they're shown and synced too. Checked every few seconds.
    fn scan_pictures(&mut self) {
        if self.bg_scanned.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(4)) {
            return;
        }
        self.bg_scanned = Some(Instant::now());
        let folder = self.storage.folder();
        for id in backgrounds::list_ids(folder.as_deref()) {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.bg_images.entry(id) {
                if let Some(jpeg) = backgrounds::load_one(folder.as_deref(), slot.key()) {
                    slot.insert(jpeg);
                }
            }
        }
    }

    /// Removes a picture from this device (and, through sync, your others).
    fn remove_picture(&mut self, id: &str) {
        self.bg_images.remove(id);
        backgrounds::delete(self.storage.folder().as_deref(), id);
        self.bg_textures.retain(|k, _| !k.ends_with(id));
        let gone = Background::Custom(id.to_string());
        if self.store.settings.background == gone {
            self.store.settings.background = Background::None;
        }
        self.store.settings.list_backgrounds.retain(|_, b| *b != gone);
        self.dirty = true;
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn pick_picture(&mut self, _ctx: &egui::Context, target: PicFor) {
        let picked = rfd::FileDialog::new()
            .set_title(tr("Pick a picture"))
            .add_filter(tr("Pictures"), &["jpg", "jpeg", "png"])
            .pick_file();
        if let Some(path) = picked {
            match std::fs::read(&path) {
                Ok(bytes) => self.add_picture(target, &bytes),
                Err(e) => self.notify(trf("Couldn't read {path}: {e}", &[("path", &path.display()), ("e", &e)])),
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pick_picture(&mut self, ctx: &egui::Context, target: PicFor) {
        let slot = self.bg_web_pick.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let file = rfd::AsyncFileDialog::new().add_filter(tr("Pictures"), &["jpg", "jpeg", "png"]).pick_file().await;
            if let Some(file) = file {
                *slot.borrow_mut() = Some((target, file.read().await));
                ctx.request_repaint();
            }
        });
    }

    #[cfg(target_os = "android")]
    fn pick_picture(&mut self, _ctx: &egui::Context, target: PicFor) {
        self.photo_picker = Some(crate::photos::PhotoPicker::new(target));
    }

    /// A list's icon, the same in the menu and on its page: 👥 shared, 🏠 the default list,
    /// 📋 any other (not ☰, which is the menu button beside it on phones).
    fn list_icon(&self, id: Uuid) -> &'static str {
        if self.store.is_chores(id) {
            chores_icon()
        } else if self.store.is_shopping(id) {
            shopping_ui::icon()
        } else if self.store.shares.iter().any(|s| s.list_id == id) {
            "👥"
        } else if id == self.store.default_list {
            "🏠"
        } else {
            LIST_ICON
        }
    }

    /// Android: RustDo's own photo picker, while it's open.
    #[cfg(target_os = "android")]
    fn photo_picker_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut picker) = self.photo_picker.take() else { return };
        let mut outcome = crate::photos::Outcome::Open;
        dialog_window(ctx, tr("Pick a picture"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 480.0));
            outcome = picker.ui(ui);
        });
        match outcome {
            crate::photos::Outcome::Open => self.photo_picker = Some(picker),
            crate::photos::Outcome::Cancelled => {}
            crate::photos::Outcome::Picked(bytes) => self.add_picture(picker.target, &bytes),
            crate::photos::Outcome::Failed(e) => self.notify(e),
        }
    }

    /// The background choices as swatches: for the app (`target` None) or one list.
    fn background_picker(&mut self, ui: &mut egui::Ui, target: Option<Uuid>) {
        let current: Option<Background> = match target {
            None => Some(self.store.settings.background.clone()),
            Some(id) => self.store.settings.list_backgrounds.get(&id).cloned(),
        };
        // (value, name, texture): None value = "use the app background".
        let mut choices: Vec<(Option<Background>, String, Option<egui::TextureHandle>)> = Vec::new();
        if target.is_some() {
            let app = self.store.settings.background.clone();
            let tex = self.bg_texture(ui.ctx(), &app);
            choices.push((None, tr("App background").to_string(), tex));
        }
        choices.push((Some(Background::None), tr("Plain").to_string(), None));
        for b in &backgrounds::BUILTINS {
            let bg = Background::Builtin(b.id.to_string());
            let tex = self.bg_texture(ui.ctx(), &bg);
            choices.push((Some(bg), backgrounds::builtin_name(b.id).to_string(), tex));
        }
        let custom: Vec<String> = self.bg_images.keys().cloned().collect();
        for id in custom {
            let bg = Background::Custom(id);
            let tex = self.bg_texture(ui.ctx(), &bg);
            choices.push((Some(bg), tr("Your picture").to_string(), tex));
        }
        let touch = is_touch(ui);
        let size = if touch { Vec2::new(84.0, 56.0) } else { Vec2::new(68.0, 44.0) };
        let mut chosen: Option<Option<Background>> = None;
        let mut remove: Option<String> = None;
        let mut pick = false;
        ui.horizontal_wrapped(|ui| {
            for (value, name, tex) in &choices {
                let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                let p = ui.painter();
                let corner = egui::CornerRadius::same(6);
                match tex {
                    Some(t) => {
                        p.add(egui::epaint::RectShape::filled(rect, corner, Color32::WHITE).with_texture(t.id(), cover_uv(t.size_vec2(), rect.size())));
                    }
                    None => {
                        p.rect_filled(rect, corner, ui.visuals().extreme_bg_color);
                    }
                }
                if value.is_none() {
                    p.text(rect.center(), Align2::CENTER_CENTER, tr("App"), FontId::proportional(12.0), ui.visuals().strong_text_color());
                } else if *value == Some(Background::None) {
                    p.text(rect.center(), Align2::CENTER_CENTER, tr("Plain"), FontId::proportional(12.0), ui.visuals().text_color());
                }
                let selected = *value == current;
                let stroke = if selected { Stroke::new(3.0_f32, accent()) } else { Stroke::new(1.0_f32, ui.visuals().weak_text_color()) };
                p.rect_stroke(rect, corner, stroke, egui::StrokeKind::Inside);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, name.as_str()));
                let resp = resp.on_hover_text(name.as_str()).on_hover_cursor(CursorIcon::PointingHand);
                if resp.clicked() {
                    chosen = Some(value.clone());
                }
                if let Some(Background::Custom(id)) = value {
                    resp.context_menu(|ui| {
                        if ui.button(tr("🗑  Remove picture")).clicked() {
                            remove = Some(id.clone());
                            ui.close_menu();
                        }
                    });
                }
            }
            if CAN_IMPORT_FILE && ui.add(egui::Button::new(tr("+ Picture…")).min_size(size)).on_hover_text(tr("Use your own picture (JPG or PNG)")).clicked() {
                pick = true;
            }
        });
        if let Some(value) = chosen {
            self.set_background(target, value);
        }
        if let Some(id) = remove {
            self.remove_picture(&id);
        }
        if pick {
            let ctx = ui.ctx().clone();
            self.pick_picture(&ctx, target.map_or(PicFor::App, PicFor::List));
        }
    }

    /// "Background…" for one list.
    fn background_dialog(&mut self, ctx: &egui::Context) {
        let Some(list) = self.bg_dialog else { return };
        if !self.store.lists.iter().any(|l| l.id == list) {
            self.bg_dialog = None;
            return;
        }
        let name = self.store.list_name(list).to_string();
        let mut close = false;
        dialog_window(ctx, trf("Background for “{name}”", &[("name", &name)]), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 480.0));
            self.background_picker(ui, Some(list));
            ui.add_space(6.0);
            if ui.button(tr("Done")).clicked() {
                close = true;
            }
        });
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.bg_dialog = None;
        }
    }

    // ------------------------------------------------------------------ show list

    /// The view's open tasks, large and plain, to read or hand over; copy as text or print.
    fn show_list_page(&mut self, ctx: &egui::Context, view: View, today: NaiveDate) {
        let title = match view {
            View::MyDay => tr("My Day").to_string(),
            View::Important => tr("Important").to_string(),
            View::Planned => tr("Planned").to_string(),
            View::Week => tr("Week").to_string(),
            View::All => tr("All").to_string(),
            View::Completed => tr("Completed").to_string(),
            View::List(id) => self.store.list_name(id).to_string(),
        };
        let page = showlist::build(&self.store, view, &title, today);
        let mut close = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if back_button(ui, tr("Back")).clicked() {
                    close = true;
                }
                if ui.button(tr("📋 Copy as text")).clicked() {
                    platform::copy_text(ui.ctx(), showlist::to_text(&page));
                    self.notify(tr("Copied. Paste it into an email or a message."));
                }
                if !cfg!(target_os = "android") && ui.button(tr("Print or save as PDF")).clicked() {
                    match platform::open_printable(self.storage.folder(), &showlist::file_name(&title), &showlist::to_html(&page)) {
                        Ok(()) => self.notify(tr("Opened in your browser: use its Print button (it can also save a PDF).")),
                        Err(e) => self.notify(e),
                    }
                }
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(760.0));
                ui.label(RichText::new(&page.title).size(30.0).strong());
                ui.label(RichText::new(&page.date).size(16.0).weak());
                ui.add_space(10.0);
                if page.items.is_empty() {
                    ui.label(RichText::new(tr("Nothing in this list.")).size(18.0).weak());
                }
                for item in &page.items {
                    ui.separator();
                    ui.add(egui::Label::new(RichText::new(&item.title).size(22.0).strong()).wrap());
                    if !item.details.is_empty() {
                        ui.label(RichText::new(item.details.join(" · ")).size(16.0).weak());
                    }
                    if !item.notes.is_empty() {
                        ui.add(egui::Label::new(RichText::new(&item.notes).size(18.0)).wrap());
                    }
                    for (step, done) in &item.steps {
                        ui.label(RichText::new(format!("{} {step}", if *done { "☑" } else { "☐" })).size(18.0));
                    }
                    ui.add_space(4.0);
                }
                ui.add_space(24.0);
            });
        });
        if close {
            self.show_list = None;
        }
    }

    // ------------------------------------------------------------------ Microsoft To Do import

    fn ms_import_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.ms_import.as_mut() else { return };
        // What the sign-in sent.
        let mut download = None;
        if let Some(session) = &dialog.session {
            while let Ok(event) = session.rx.try_recv() {
                match event {
                    mstodo::Event::Code { user_code, url } => {
                        dialog.code = Some((user_code, url));
                        dialog.status = None;
                    }
                    mstodo::Event::Status(s) => dialog.status = Some(s),
                    mstodo::Event::Done(result) => download = Some(result),
                }
            }
        }
        match download {
            Some(Ok(json)) => {
                self.ms_import = None;
                match import::parse_download(&json) {
                    Ok(import) => {
                        self.pending_import = Some(PendingImport { file_name: "Microsoft To Do".into(), import, include_completed: false })
                    }
                    Err(e) => self.notify(e),
                }
                return;
            }
            Some(Err(e)) => {
                dialog.session = None;
                dialog.code = None;
                dialog.status = None;
                // An empty error: cancelled here.
                dialog.error = (!e.is_empty()).then_some(e);
            }
            None => {}
        }

        let mut close = false;
        let mut sign_in = false;
        let mut from_file = false;
        dialog_window(ctx, tr("Import from Microsoft To Do"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 440.0));
            if let Some((code, url)) = &dialog.code {
                ui.label(tr("1. Open the Microsoft sign-in page:"));
                if ui.link(url.as_str()).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
                ui.add_space(4.0);
                ui.label(tr("2. Enter this code and sign in with the account you use for To Do:"));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(code).monospace().size(24.0).strong());
                    copy_button(ui, tr("📋 Copy code"), || code.clone());
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(dialog.status.as_deref().unwrap_or(tr("Waiting for you to sign in…"))).weak());
                });
            } else if dialog.session.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(dialog.status.as_deref().unwrap_or(tr("Connecting to Microsoft…")));
                });
            } else {
                ui.add(
                    egui::Label::new(tr(
                        "Bring your lists, tasks, steps, notes, due dates and reminders over from Microsoft To Do. RustDo only reads them: nothing in To Do is changed.",
                    ))
                    .wrap(),
                );
                ui.add_space(6.0);
                if let Some(e) = &dialog.error {
                    ui.label(RichText::new(e).color(danger()).small());
                    ui.add_space(4.0);
                }
                if ui.add(egui::Button::new(RichText::new(tr("Sign in with Microsoft")).strong())).clicked() {
                    sign_in = true;
                }
                ui.label(
                    RichText::new(tr("Works with personal Microsoft accounts (Outlook.com) and work or school accounts."))
                        .weak()
                        .small(),
                );
                if CAN_IMPORT_FILE {
                    ui.add_space(6.0);
                    if ui
                        .button(tr("From an export file…"))
                        .on_hover_text(tr("Import a Microsoft To Do export (.json) or an Outlook tasks export (.csv).\nYou can also drop the file onto this window."))
                        .clicked()
                    {
                        from_file = true;
                    }
                }
            }
            ui.add_space(6.0);
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
        if sign_in {
            dialog.error = None;
            dialog.session = Some(mstodo::start(ctx));
        }
        if close || from_file {
            if let Some(s) = &dialog.session {
                s.cancel();
            }
            self.ms_import = None;
        }
        if from_file {
            self.pick_import_file(ctx);
        }
    }

    // ------------------------------------------------------------------ sync my devices

    fn account_menu_items(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("Sync my devices")).strong());
        match &self.store.account {
            None => {
                ui.label(
                    RichText::new(tr("Keep your lists, tasks and sticky notes the same on all your devices, end-to-end encrypted."))
                        .weak()
                        .small(),
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Turn on sync…")).clicked() {
                        // Someone with their own hub keeps using it; everyone else gets RustDo sharing.
                        let hub = self.store.settings.hub.clone().filter(|h| !sync::is_service(h)).unwrap_or_default();
                        self.account_dialog = Some(AccountDialog {
                            own_hub: !hub.is_empty(),
                            moving: false,
                            renew: None,
                            hub,
                            join: false,
                            key: String::new(),
                            busy: false,
                            error: None,
                            show_key: None,
                        });
                        self.close_settings(ui);
                    }
                });
            }
            Some(acc) => {
                let (text, color) = match &self.account_error {
                    Some(err) => (trf("Can't sync right now: {err}", &[("err", &err)]), danger()),
                    None => (
                        format!(
                            "{} · {} · {}",
                            tr("On"),
                            if sync::is_service(&acc.hub) {
                                tr("RustDo sharing").to_string()
                            } else {
                                acc.hub.trim_start_matches("https://").trim_start_matches("http://").to_string()
                            },
                            acc.last_sync.map_or(tr("not synced yet").into(), |t| trf("last synced {time}", &[("time", &format_time(t, self.store.settings.clock_24h))]))
                        ),
                        ui.visuals().weak_text_color(),
                    ),
                };
                ui.label(RichText::new(text).color(color).small());
                let (hub, key) = (acc.hub.clone(), acc.key.clone());
                let movable = !(sync::is_service(&hub) && account::is_encrypted(&key));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Sync now")).clicked() {
                        self.account_last = None;
                    }
                    if ui.button(tr("Sync key…")).on_hover_text(tr("Show the key to turn on sync on another device")).clicked() {
                        self.account_dialog = Some(AccountDialog {
                            own_hub: !sync::is_service(&hub),
                            moving: false,
                            renew: None,
                            hub: hub.clone(),
                            join: true,
                            key: String::new(),
                            busy: false,
                            error: None,
                            show_key: Some(key.clone()),
                        });
                        self.close_settings(ui);
                    }
                    // Synced through a hub (or not encrypted yet): offer RustDo sharing.
                    if movable
                        && ui
                            .button(tr("Move to RustDo sharing…"))
                            .on_hover_text(tr("Encrypted, and it works anywhere. You get a new sync key for your other devices."))
                            .clicked()
                    {
                        self.account_dialog = Some(AccountDialog {
                            own_hub: false,
                            moving: true,
                            renew: None,
                            hub: String::new(),
                            join: false,
                            key: String::new(),
                            busy: false,
                            error: None,
                            show_key: None,
                        });
                        self.close_settings(ui);
                    }
                    if ui
                        .button(tr("New sync key…"))
                        .on_hover_text(tr("Stop the old key working, say if a device was lost or someone has it who shouldn't"))
                        .clicked()
                    {
                        self.account_dialog = Some(AccountDialog {
                            own_hub: !sync::is_service(&hub),
                            moving: false,
                            renew: Some((hub.clone(), key.clone())),
                            hub: hub.clone(),
                            join: false,
                            key: String::new(),
                            busy: false,
                            error: None,
                            show_key: None,
                        });
                        self.close_settings(ui);
                    }
                    if self.confirm_turn_off.is_none()
                        && ui.button(tr("Turn off…")).on_hover_text(tr("Stop syncing this device. Your tasks and notes stay here.")).clicked()
                    {
                        self.confirm_turn_off = Some(false);
                    }
                });
                // Turning off: this device only, or also delete the copy on RustDo sharing (or
                // the hub), which stops every device syncing with this key.
                if let Some(mut delete) = self.confirm_turn_off {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(tr("Turn off sync on this device? Your tasks and notes stay here.")).small()).wrap());
                    let label = if sync::is_service(&hub) {
                        tr("Also delete everything from RustDo sharing (your other devices stop syncing too)")
                    } else {
                        tr("Also delete everything from the hub (your other devices stop syncing too)")
                    };
                    ui.checkbox(&mut delete, label);
                    self.confirm_turn_off = Some(delete);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Turn off")).clicked() {
                            if delete {
                                account::close(&hub, &key);
                            }
                            self.store.account = None;
                            self.account_error = None;
                            self.confirm_turn_off = None;
                            self.dirty = true;
                            self.notify(if delete {
                                tr("Sync is off, and your data was deleted from it. Your tasks and notes stay here.")
                            } else {
                                tr("Sync is off on this device. Your tasks and notes stay here.")
                            });
                        }
                        if ui.button(tr("Cancel")).clicked() {
                            self.confirm_turn_off = None;
                        }
                    });
                }
            }
        }
        if ui.button(tr("❓ How syncing and sharing work")).clicked() {
            self.hub_guide = true;
            self.close_settings(ui);
        }
    }

    /// Collects a finished sync round and starts the next: every 30 seconds, or a couple
    /// of seconds after a change here.
    /// Listens for changes to everything that's synced with RustDo sharing.
    fn live_tick(&mut self, ctx: &egui::Context) {
        if self.live_looked.is_some_and(|t| t.elapsed() < StdDuration::from_secs(1)) {
            return;
        }
        // RustDo was asleep (a phone in a pocket): the connections may be dead without knowing
        // it yet. Start over, and ask for everything now.
        if self.live_looked.is_some_and(|t| t.elapsed() > StdDuration::from_secs(45)) {
            self.live = Default::default();
            self.last_sync_at = None;
            self.account_last = None;
        }
        self.live_looked = Some(Instant::now());
        let mut at = std::collections::HashMap::new();
        let mut add = |id: Uuid, hub: &str, code: &str, account: bool| {
            if !sync::is_service(hub) {
                return;
            }
            let hub_id = if account { account::hub_key(code) } else { sync::hub_code(code) };
            if let Some(a) = crate::live::address(hub, &hub_id, account) {
                at.insert(id, a);
            }
        };
        if let Some(a) = &self.store.account {
            add(Uuid::nil(), &a.hub, &a.key, true);
        }
        if let Some(hh) = &self.store.household {
            add(hh.share.list_id, &hh.share.hub, &hh.share.code, false);
        }
        for s in &self.store.shares {
            add(s.list_id, &s.hub, &s.code, false);
        }
        for ns in &notes_ui::lock(&self.notes).notes.shares {
            add(ns.share.list_id, &ns.share.hub, &ns.share.code, false);
        }
        self.live_at = at;
        let mut wanted: Vec<String> = self.live_at.values().cloned().collect();
        wanted.sort();
        self.live.listen(&wanted, ctx);
    }

    /// Whether changes to this list are heard about at once.
    fn is_live(&self, list: Uuid) -> bool {
        self.live_at.get(&list).is_some_and(|a| self.live.on(a))
    }

    fn has_news(&self, list: Uuid, rev: u64) -> bool {
        self.live_at.get(&list).is_some_and(|a| self.live.news(a, rev))
    }

    fn account_tick(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.account_rx {
            match rx.try_recv() {
                Ok(done) => {
                    self.account_rx = None;
                    let theme = self.store.settings.theme;
                    self.account_done(done);
                    if self.store.settings.theme != theme {
                        apply_theme(ctx, self.store.settings.theme);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.account_rx = None,
            }
        }
        if self.account_rx.is_some() {
            return;
        }
        let Some(acc) = &self.store.account else { return };
        // Notes edited since the last round count as a change too.
        if notes::AVAILABLE {
            let changed = notes_ui::lock(&self.notes).last_change();
            if self.account_notes_seen.is_none_or(|seen| changed > seen) {
                self.account_notes_seen = Some(changed);
                self.account_soon = true;
            }
        }
        let since = self.account_last.map(|t| t.elapsed());
        let (every, news) = (if self.is_live(Uuid::nil()) { LIVE_CHECK } else { self.sync_every() }, self.has_news(Uuid::nil(), acc.rev));
        let due = since.is_none_or(|e| e >= every || (self.account_soon && e >= StdDuration::from_secs(2)) || (news && e >= StdDuration::from_secs(1)));
        if !due {
            return;
        }
        self.account_soon = false;
        self.account_last = Some(Instant::now());
        if let Some(a) = self.live_at.get(&Uuid::nil()) {
            self.live.handled(a);
        }
        let now_ms = chrono::Utc::now().timestamp_millis();
        let out = if notes::AVAILABLE {
            let s = notes_ui::lock(&self.notes);
            account::outgoing(&self.store, Some(&s.notes), Some(&self.bg_images), acc, now_ms)
        } else {
            account::outgoing(&self.store, None, Some(&self.bg_images), acc, now_ms)
        };
        self.account_rx = Some(account::sync(&acc.hub, out, ctx));
    }

    fn account_done(&mut self, done: account::Done) {
        match done {
            account::Done::Created { hub, result } => {
                let Some(dialog) = self.account_dialog.as_mut() else { return };
                dialog.busy = false;
                match result {
                    Ok(key) => {
                        dialog.show_key = Some(key.clone());
                        // Moving or a new key: everything goes up again, encrypted, to the new
                        // account; the old key is closed.
                        self.store.account = Some(account::Account::new(hub.clone(), key));
                        if let Some((old_hub, old_key)) = &dialog.renew {
                            account::close(old_hub, old_key);
                        }
                        if !sync::is_service(&hub) {
                            self.store.settings.hub = Some(hub);
                        }
                        self.account_error = None;
                        self.account_last = None;
                        self.dirty = true;
                    }
                    Err(e) => dialog.error = Some(e),
                }
            }
            account::Done::Synced(out, result) => {
                let Some(mut acc) = self.store.account.take().filter(|a| account::hub_key(&a.key) == out.request.key) else { return };
                let joining = self.account_dialog.as_ref().is_some_and(|d| d.busy);
                match result {
                    Ok(resp) => {
                        if acc.pull_only {
                            let fresh = account::is_fresh(&self.store, (notes::AVAILABLE).then(|| notes_ui::lock(&self.notes).notes.clone()).as_ref());
                            if fresh {
                                account::clear_for_pull(&mut self.store);
                            } else {
                                acc.pull_only = false;
                            }
                        }
                        nudge::note_given(&mut self.store, &mut self.people, Local::now().naive_local());
                        let applied = if notes::AVAILABLE {
                            let mut s = notes_ui::lock(&self.notes);
                            let applied = account::apply(&mut self.store, Some(&mut s.notes), Some(&mut self.bg_images), &mut acc, &out, &resp);
                            if applied.notes > 0 {
                                s.changed();
                                s.save_if_due(true);
                            }
                            self.account_notes_seen = Some(s.last_change());
                            applied
                        } else {
                            account::apply(&mut self.store, None, Some(&mut self.bg_images), &mut acc, &out, &resp)
                        };
                        self.people = nudge::people(&self.store);
                        // Background pictures that came or went: keep the device's copies in step.
                        let folder = self.storage.folder();
                        for id in &applied.images_saved {
                            if let Some(jpeg) = self.bg_images.get(id) {
                                if let Err(e) = backgrounds::save(folder.as_deref(), id, jpeg) {
                                    log::warn!(target: "rustdo", "couldn't store a synced background: {e}");
                                }
                            }
                            self.bg_textures.retain(|k, _| !k.ends_with(id.as_str()));
                        }
                        for id in &applied.images_removed {
                            backgrounds::delete(folder.as_deref(), id);
                            self.bg_textures.retain(|k, _| !k.ends_with(id.as_str()));
                            self.bg_forget.push(id.clone());
                        }
                        acc.last_sync = Some(Local::now().naive_local());
                        let again = !std::mem::replace(&mut self.account_checked, true) && acc.send_settings_again();
                        self.store.account = Some(acc);
                        self.account_error = None;
                        if self.selected.is_some_and(|id| self.store.task(id).is_none()) {
                            self.selected = None;
                        }
                        if let View::List(id) = self.view {
                            if !self.store.lists.iter().any(|l| l.id == id) {
                                self.view = View::MyDay;
                            }
                        }
                        if applied.joined > 0 {
                            // Fetch the shared lists' tasks straight away.
                            self.last_sync_at = None;
                        }
                        // Not after every round: saving asks for another round 2 seconds later,
                        // so that would never stop (it did, until 0.7.15).
                        if joining || applied.changed || again {
                            self.dirty = true;
                        }
                        if joining {
                            self.account_dialog = None;
                            platform::clear_link();
                            self.notify(tr("Sync is on. This device now has your lists and notes."));
                        }
                    }
                    Err(e) => {
                        if joining {
                            // The key or hub didn't work: this device isn't linked after all.
                            if let Some(d) = self.account_dialog.as_mut() {
                                d.busy = false;
                                d.error = Some(e);
                            }
                            self.dirty = true;
                        } else {
                            self.account_error = Some(e);
                            self.store.account = Some(acc);
                        }
                    }
                }
            }
        }
    }

    fn account_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.account_dialog.as_mut() else { return };
        let mut close = false;
        let mut submit = false;
        let mut guide = false;
        let title = match (&dialog.show_key, dialog.moving, dialog.renew.is_some()) {
            (Some(_), _, _) => tr("Your sync key"),
            (None, true, _) => tr("Move to RustDo sharing"),
            (None, false, true) => tr("New sync key"),
            (None, false, false) => tr("Turn on sync"),
        };
        dialog_window(ctx, title, self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 440.0));
            if let Some(key) = &dialog.show_key {
                let service = !dialog.own_hub;
                if dialog.renew.is_some() {
                    ui.add(egui::Label::new(tr("This device now uses the new key, and the old one no longer works. On each of your other devices: open Settings, Sync my devices, Turn off, then Turn on sync, choose \"I already have a sync key\" and enter this key.")).wrap());
                } else if dialog.moving {
                    ui.add(egui::Label::new(tr("This device now syncs through RustDo sharing, encrypted. On each of your other devices: open Settings, Sync my devices, Turn off, then Turn on sync, choose \"I already have a sync key\" and enter this key.")).wrap());
                } else if service {
                    ui.add(egui::Label::new(tr("To sync another device, open Settings there, choose Turn on sync, pick \"I already have a sync key\", and enter this key.")).wrap());
                } else {
                    ui.add(egui::Label::new(tr("To sync another device, open Settings there, choose Turn on sync, pick \"I already have a sync key\", and enter the hub address and this key.")).wrap());
                }
                ui.add_space(6.0);
                if !service {
                    ui.label(RichText::new(tr("Hub address")).small());
                    ui.label(RichText::new(&dialog.hub).monospace());
                }
                ui.label(RichText::new(tr("Sync key")).small());
                ui.add(egui::Label::new(RichText::new(key).monospace().size(18.0).strong()).selectable(true).wrap());
                ui.add_space(4.0);
                if account::is_encrypted(key) {
                    ui.add(egui::Label::new(RichText::new(tr("🔒 End-to-end encrypted: your tasks and notes are locked with this key before they leave the device.")).color(success()).small()).wrap());
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(tr("Keep it private, like a password: it's the key to all your tasks and notes. If you lose it, your devices still have everything; turn on sync again for a new one."))
                            .weak()
                            .small(),
                    )
                    .wrap(),
                );
                // On RustDo sharing: a QR code a phone can scan (the link opens Turn on sync
                // with the key filled in).
                let secret = crate::e2e::Secret::parse(key).filter(|_| service);
                let qr_id = Id::new("sync_key_qr");
                let mut show_qr = ui.data(|d| d.get_temp::<bool>(qr_id)).unwrap_or(false);
                if let (Some(secret), true) = (&secret, show_qr) {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(tr("Scan it with your phone's camera: RustDo opens Turn on sync with the key filled in.")).small()).wrap());
                    ui.vertical_centered(|ui| qr_code(ui, &secret.sync_link(), 220.0));
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    copy_button(ui, tr("📋 Copy key"), || key.clone());
                    if secret.is_some() {
                        let label = if show_qr { tr("Hide QR code") } else { tr("QR code") };
                        if ui.button(label).clicked() {
                            show_qr = !show_qr;
                        }
                    }
                    if ui.button(tr("Done")).clicked() {
                        close = true;
                    }
                });
                ui.data_mut(|d| d.insert_temp(qr_id, show_qr));
                return;
            }
            if dialog.renew.is_some() {
                ui.add(egui::Label::new(tr("This makes a new sync key, and the old one stops working everywhere: your other devices stop syncing until you enter the new key there. Use it if a device was lost, or someone has your key who shouldn't. Your tasks and notes stay on every device.")).wrap());
            } else if dialog.moving {
                ui.add(egui::Label::new(tr("Your tasks and notes will sync through RustDo sharing instead: free, encrypted on your devices, and it works anywhere. This device gets a new sync key; your other devices need it too (they stop syncing with this one until they switch).")).wrap());
            } else {
                ui.add(egui::Label::new(tr("Your lists, tasks, sticky notes and settings stay the same on every device with the same sync key. Lists you share with family keep their own codes.")).wrap());
                ui.add_space(4.0);
                ui.radio_value(&mut dialog.own_hub, false, tr("RustDo sharing: free, encrypted, works anywhere"));
                ui.radio_value(&mut dialog.own_hub, true, tr("My own RustDo Hub"));
                if !dialog.own_hub {
                    ui.hyperlink_to(RichText::new(tr("What RustDo sharing stores (privacy policy)")).small(), update::PRIVACY);
                }
                if dialog.own_hub {
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr("Hub address")).small());
                    field_with_paste(ui, &mut dialog.hub, tr("e.g. https://todo.example.com or 192.168.1.20"), "sync_hub");
                }
                ui.add_space(4.0);
                ui.radio_value(&mut dialog.join, false, tr("This is my first device: start syncing"));
                ui.radio_value(&mut dialog.join, true, tr("I already have a sync key"));
                if dialog.join {
                    field_with_paste(ui, &mut dialog.key, tr("Sync key"), "sync_key");
                }
            }
            if let Some(err) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(err).color(danger()).small()).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let label = if dialog.moving {
                    tr("Move")
                } else if dialog.renew.is_some() {
                    tr("Make a new key")
                } else {
                    tr("Turn on sync")
                };
                if ui.add_enabled(!dialog.busy, egui::Button::new(label)).clicked() {
                    submit = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
                if dialog.busy {
                    ui.spinner();
                }
            });
            if dialog.own_hub
                && dialog.renew.is_none()
                && ui.add(egui::Button::new(RichText::new(tr("No hub yet? How syncing works")).small()).frame(false)).clicked()
            {
                guide = true;
            }
        });
        if guide {
            self.hub_guide = true;
        }
        if close {
            // Cancelled while joining: don't stay half-linked.
            if dialog.busy && dialog.show_key.is_none() && !dialog.moving {
                self.store.account = None;
                self.account_rx = None;
            }
            self.account_dialog = None;
            platform::clear_link();
            return;
        }
        if !submit || dialog.busy {
            return;
        }
        dialog.error = None;
        let hub = if dialog.own_hub {
            let Some(hub) = sync::normalize_hub(&dialog.hub) else {
                dialog.error = Some(tr("Enter the hub's address, e.g. https://todo.example.com or 192.168.1.20").into());
                return;
            };
            dialog.hub = hub.clone();
            hub
        } else {
            sync::service()
        };
        if dialog.join && !dialog.moving {
            let Some(key) = account::normalize_key(&dialog.key) else {
                dialog.error = Some(tr("A sync key has 24 letters and numbers, like K7QM-2XPD-…, or 20 for a key from a RustDo Hub.").into());
                return;
            };
            // A hub's 20-character key can't be on RustDo sharing.
            if !dialog.own_hub && !account::is_encrypted(&key) {
                dialog.error = Some(tr("That key is from a RustDo Hub: choose “My own RustDo Hub” and enter the hub's address.").into());
                return;
            }
            let fresh = account::is_fresh(&self.store, (notes::AVAILABLE).then(|| notes_ui::lock(&self.notes).notes.clone()).as_ref());
            let mut acc = account::Account::new(hub.clone(), key);
            // An empty device takes the account as it is; otherwise both are combined.
            acc.pull_only = fresh;
            self.store.account = Some(acc);
            if dialog.own_hub {
                self.store.settings.hub = Some(hub);
            }
            self.account_rx = None;
            self.account_last = None;
            self.account_error = None;
            dialog.busy = true;
        } else {
            dialog.busy = true;
            self.account_rx = Some(account::create(hub, ctx));
        }
    }

    // ------------------------------------------------------------------ family sharing

    fn sharing_menu_items(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("Family sharing")).strong());
        let shared = self.store.shares.len();
        let status = if shared == 0 {
            // No arrows here: egui's built-in fonts have no "→" and draw a box instead.
            let how = if is_touch(ui) { tr("long-press it and choose Share list") } else { tr("right-click it and choose Share list") };
            trf("Share a list with family and friends: {how}. It's encrypted, and works anywhere.", &[("how", &how)])
        } else if let Some(err) = &self.sync_error {
            trf("Can't sync right now: {err}", &[("err", &err)])
        } else {
            let last = self.store.shares.iter().filter_map(|s| s.last_sync).max();
            format!(
                "{} · {}",
                plural(shared, "{n} shared list", "{n} shared lists"),
                last.map_or(tr("not synced yet").into(), |t| trf("last synced {time}", &[("time", &format_time(t, self.store.settings.clock_24h))]))
            )
        };
        let color = if self.sync_error.is_some() && shared > 0 { danger() } else { ui.visuals().weak_text_color() };
        ui.label(RichText::new(status).color(color).small());
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Join a shared list…")).clicked() {
                self.open_share_dialog(None);
                self.close_settings(ui);
            }
            if shared > 0 && ui.button(tr("Sync now")).clicked() {
                self.last_sync_at = None;
            }
        });
        if ui.button(tr("❓ How to share a list")).clicked() {
            self.hub_guide = true;
            self.close_settings(ui);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(tr("Your name in chores lists"));
            let r = ui.add(egui::TextEdit::singleline(&mut self.store.settings.my_name).hint_text(tr("Your name")).desired_width(140.0));
            keep_above_keyboard(&r);
            if r.changed() {
                self.dirty = true;
            }
            if r.lost_focus() {
                let trimmed = self.store.settings.my_name.trim().to_string();
                self.store.settings.my_name = trimmed;
            }
        });
        if sync::SUPPORTED {
            self.household_menu_items(ui);
        }
    }

    fn open_share_dialog(&mut self, list: Option<Uuid>) {
        // The hub used last for sharing, or else the one "Sync my devices" uses. Someone who
        // has their own hub keeps using it; everyone else gets RustDo sharing.
        let hub = self
            .store
            .settings
            .hub
            .clone()
            .or_else(|| self.store.account.as_ref().map(|a| a.hub.clone()))
            .filter(|h| !sync::is_service(h))
            .unwrap_or_default();
        self.share_dialog = Some(ShareDialog {
            list,
            own_hub: !hub.is_empty(),
            hub,
            code: String::new(),
            busy: false,
            error: None,
            moving: false,
            confirm_new_code: false,
            renew: None,
            confirm_stop: None,
            household: false,
        });
    }

    /// Collects finished hub requests and starts the next round: every 30 seconds, or a
    /// couple of seconds after a change.
    fn sync_tick(&mut self, ctx: &egui::Context) {
        if !sync::SUPPORTED {
            return;
        }
        if let Some(rx) = &self.sync_rx {
            match rx.try_recv() {
                Ok(done) => {
                    self.sync_rx = None;
                    for d in done {
                        self.sync_done(d);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.sync_rx = None,
            }
        }
        if self.sync_rx.is_some() {
            return;
        }
        let since = self.last_sync_at.map(|t| t.elapsed());
        let note_shares = {
            let mut s = notes_ui::lock(&self.notes);
            // A shared note that was deleted here isn't shared from here any more.
            let before = s.notes.shares.len();
            let notes = &s.notes;
            let kept: Vec<sync::NoteShare> = notes.shares.iter().filter(|ns| notes.get(ns.note).is_some()).cloned().collect();
            if kept.len() != before {
                s.notes.shares = kept;
                s.changed();
            }
            !s.notes.shares.is_empty()
        };
        if self.sync_jobs.is_empty() && self.store.shares.is_empty() && !note_shares && self.store.household.is_none() {
            return;
        }
        // Everything when asked to; else what changed (here, or somewhere else as instant
        // sync says), and now and then whatever has no instant sync. With it, a look every
        // few minutes is enough.
        let passed = |t: Option<Instant>, d: StdDuration| t.is_none_or(|t| t.elapsed() >= d);
        let all = since.is_none() || passed(self.polled_all_at, LIVE_CHECK);
        let poll = passed(self.polled_at, self.sync_every());
        let soon = self.sync_soon && passed(self.last_sync_at, StdDuration::from_secs(2));
        let news = passed(self.last_sync_at, StdDuration::from_secs(1));
        let mut lists: Vec<(Uuid, u64)> = self.store.shares.iter().map(|s| (s.list_id, s.rev)).collect();
        lists.extend(self.store.household.iter().map(|hh| (hh.share.list_id, hh.share.rev)));
        lists.extend(notes_ui::lock(&self.notes).notes.shares.iter().map(|ns| (ns.share.list_id, ns.share.rev)));
        let asked: std::collections::HashSet<Uuid> =
            lists.iter().filter(|(id, rev)| all || (poll && !self.is_live(*id)) || (news && self.has_news(*id, *rev))).map(|(id, _)| *id).collect();
        if self.sync_jobs.is_empty() && asked.is_empty() && !soon {
            return;
        }
        if soon || all {
            self.sync_soon = false;
        }
        let now_ms = chrono::Utc::now().timestamp_millis();
        let mut jobs = std::mem::take(&mut self.sync_jobs);
        for share in &self.store.shares {
            if asked.contains(&share.list_id) || (soon && sync::has_changes(&self.store, share)) {
                jobs.push(Job::Sync { hub: share.hub.clone(), out: sync::outgoing(&self.store, share, now_ms) });
            }
        }
        let household = self.store.household.as_ref().is_some_and(|hh| asked.contains(&hh.share.list_id)) || (soon && sync::household_has_changes(&self.store));
        // Once each start, everything in the household again: finds lists the hub never kept.
        if let Some(hh) = self.store.household.as_mut().filter(|_| household && !self.household_checked) {
            hh.share.rev = 0;
            self.household_checked = true;
        }
        if let (true, Some(hh), Some(out)) = (household, &self.store.household, sync::household_outgoing(&self.store, now_ms)) {
            jobs.push(Job::Sync { hub: hh.share.hub.clone(), out });
        }
        {
            let s = notes_ui::lock(&self.notes);
            for ns in &s.notes.shares {
                if asked.contains(&ns.share.list_id) || (soon && sync::note_has_changes(&s.notes, ns)) {
                    jobs.push(Job::Sync { hub: ns.share.hub.clone(), out: sync::note_outgoing(&s.notes, ns, now_ms) });
                }
            }
        }
        if poll || all {
            self.polled_at = Some(Instant::now());
        }
        if all {
            self.polled_all_at = Some(Instant::now());
        }
        if jobs.is_empty() {
            return;
        }
        self.last_sync_at = Some(Instant::now());
        for j in &jobs {
            if let Job::Sync { out, .. } = j {
                if let Some(a) = self.live_at.get(&out.list_id) {
                    self.live.handled(a);
                }
            }
        }
        self.sync_rx = Some(sync::run(jobs, ctx.clone()));
    }

    fn sync_done(&mut self, done: Done) {
        match done {
            Done::Synced(out, Ok(resp)) if self.store.household.as_ref().is_some_and(|h| h.share.list_id == out.list_id) => {
                self.household_synced(&out, &resp);
            }
            Done::Synced(out, Ok(resp)) => {
                let Some(idx) = self.store.shares.iter().position(|s| s.list_id == out.list_id) else {
                    self.note_synced(&out, &resp);
                    return;
                };
                if resp.list_id != out.list_id {
                    self.sync_error = Some(tr("the hub has a different list under this code").into());
                    return;
                }
                // Taken out while applying: `apply` changes the store it lives in.
                let mut share = self.store.shares.remove(idx);
                let before = share.rev;
                nudge::note_given(&mut self.store, &mut self.people, Local::now().naive_local());
                sync::apply(&mut self.store, &mut share, &out, &resp);
                let had = std::mem::replace(&mut self.people, nudge::people(&self.store));
                if before > 0 {
                    let found = nudge::new_for_me(&had, &self.store, Local::now().naive_local());
                    self.show_nudges(found);
                }
                share.last_sync = Some(Local::now().naive_local());
                let changed = share.rev != before || !out.sent.is_empty();
                if share.list_ready {
                    self.last_sync_at = None; // the list's own change goes up right away
                }
                self.store.shares.insert(idx, share);
                if self.selected.is_some_and(|id| self.store.task(id).is_none()) {
                    self.selected = None;
                }
                self.sync_error = None;
                if changed {
                    self.dirty = true;
                }
            }
            Done::Synced(_, Err(e)) => self.sync_error = Some(e),
            Done::Closed => {}
            Done::Shared { list_id, hub, result } if self.note_share.as_ref().is_some_and(|d| d.making == Some(list_id)) => {
                self.note_shared(list_id, hub, result);
            }
            Done::Shared { list_id, hub, result } if self.household_making == Some(list_id) => {
                self.household_making = None;
                match result {
                    Ok(code) => {
                        let mut new = sync::Household::new(list_id, hub, code);
                        let on_service = sync::is_service(&new.share.hub);
                        // Moved from your own hub: its lists come along.
                        let lists: Vec<Uuid> = match self.store.household.take() {
                            Some(old) => {
                                new.auto = old.auto;
                                new.left = old.left;
                                self.store.shares.iter().filter(|s| s.household).map(|s| s.list_id).collect()
                            }
                            None => Vec::new(),
                        };
                        self.store.household = Some(new);
                        self.household_old_hub = false;
                        for id in lists {
                            self.household_add(id);
                        }
                        // From now on that's where things are shared from here.
                        if on_service {
                            self.store.settings.hub = None;
                        }
                        self.household_error = None;
                        self.dirty = true;
                        self.last_sync_at = None;
                    }
                    Err(e) => self.household_error = Some(e),
                }
            }
            Done::Shared { list_id, hub, result } => {
                let household = self.household_pending.remove(&list_id);
                if household {
                    match &result {
                        Ok(_) => self.household_error = None,
                        Err(e) => self.household_error = Some(e.clone()),
                    }
                }
                let dialog = self.share_dialog.as_mut().filter(|d| d.list == Some(list_id));
                match result {
                    Ok(code) => {
                        // Moved to RustDo sharing: the old share is replaced, and everything
                        // goes up again (encrypted) on the next round.
                        let moving = self.share_dialog.as_ref().is_some_and(|d| d.list == Some(list_id) && d.moving);
                        if moving {
                            self.store.shares.retain(|s| s.list_id != list_id);
                        }
                        // A new code: the old one is closed on its hub.
                        let renew = self.share_dialog.as_mut().filter(|d| d.list == Some(list_id)).and_then(|d| {
                            d.moving = false;
                            d.confirm_new_code = false;
                            d.renew.take()
                        });
                        if let Some((old_hub, old_code)) = renew {
                            self.sync_jobs.push(Job::Close { hub: old_hub, code: old_code });
                        }
                        // Moving to where the household is: the old code is replaced.
                        if household {
                            self.store.shares.retain(|s| s.list_id != list_id);
                        }
                        let dialog = self.share_dialog.as_mut().filter(|d| d.list == Some(list_id));
                        if self.store.lists.iter().any(|l| l.id == list_id) && !self.store.shares.iter().any(|s| s.list_id == list_id) {
                            self.store.shares.push(sync::Share {
                                list_id,
                                hub,
                                code,
                                rev: 0,
                                known: Default::default(),
                                last_sync: None,
                                list_base: None,
                                list_ready: false,
                                household: false,
                            });
                            self.dirty = true;
                            self.last_sync_at = None; // upload it right away
                        }
                        if household {
                            if let Some(s) = self.store.shares.iter_mut().find(|s| s.list_id == list_id) {
                                s.household = true;
                                self.dirty = true;
                                self.last_sync_at = None;
                            }
                        }
                        if let Some(d) = dialog {
                            d.busy = false;
                        }
                    }
                    Err(e) => {
                        if let Some(d) = dialog {
                            d.busy = false;
                            d.error = Some(e);
                        }
                    }
                }
            }
            Done::Joined { hub, code, result } if self.household_joining.contains(&code) => {
                self.household_joining.remove(&code);
                match result {
                    Ok(resp) => self.joined_for_household(&hub, &code, &resp),
                    Err(e) => log::warn!(target: "rustdo", "household: couldn't join a list: {e}"),
                }
            }
            Done::Joined { hub, code, result } if result.as_ref().is_ok_and(|r| sync::is_household(&code, r)) => {
                if let Ok(resp) = result {
                    self.join_household(hub, code, &resp);
                }
            }
            Done::Joined { hub, code, result } => {
                if let Ok(resp) = &result {
                    if let Some((note, ns)) = sync::join_note(&hub, &code, resp, Local::now().naive_local()) {
                        self.joined_note(note, ns);
                        return;
                    }
                }
                let dialog = self.share_dialog.as_mut().filter(|d| d.list.is_none());
                match result {
                    Ok(resp) => match sync::join(&mut self.store, &hub, &code, &resp) {
                        Some(mut share) => {
                            share.last_sync = Some(Local::now().naive_local());
                            let id = share.list_id;
                            self.store.shares.push(share);
                            self.dirty = true;
                            self.view = View::List(id);
                            self.notes_page = false;
                            self.show_nav = false;
                            self.share_dialog = None;
                            platform::clear_link();
                            self.notify(trf("Joined “{name}”", &[("name", &self.store.list_name(id))]));
                        }
                        None => {
                            if let Some(d) = dialog {
                                d.busy = false;
                                d.error = Some(tr("You already have this list.").into());
                            }
                        }
                    },
                    Err(e) => {
                        if let Some(d) = dialog {
                            d.busy = false;
                            d.error = Some(e);
                        }
                    }
                }
            }
        }
    }

    /// The household's round with the hub came back: lists shared with it are joined.
    fn household_synced(&mut self, out: &sync::Outgoing, resp: &sync::SyncResponse) {
        if resp.list_id != out.list_id {
            self.sync_error = Some(tr("the hub has a different list under this code").into());
            return;
        }
        let shares = self.store.shares.len();
        let before = self.store.household.clone();
        if out.request.changes.iter().any(|c| c.kind == "share") {
            self.household_old_hub = !sync::household_refused(out, resp).is_empty();
        }
        let joins = sync::household_apply(&mut self.store, out, resp);
        if let Some(hh) = self.store.household.as_mut() {
            hh.share.last_sync = Some(Local::now().naive_local());
        }
        for (hub, code) in joins {
            if self.household_joining.insert(code.clone()) {
                self.sync_jobs.push(Job::Join { hub, code });
            }
        }
        let changed = shares != self.store.shares.len()
            || before.as_ref().map(|h| (h.share.rev, &h.share.known)) != self.store.household.as_ref().map(|h| (h.share.rev, &h.share.known));
        if changed {
            self.dirty = true;
        }
        if self.selected.is_some_and(|id| self.store.task(id).is_none()) {
            self.selected = None;
        }
        self.sync_error = None;
    }

    /// A list shared with the household was joined.
    fn joined_for_household(&mut self, hub: &str, code: &str, resp: &sync::SyncResponse) {
        match sync::join(&mut self.store, hub, code, resp) {
            Some(mut share) => {
                share.household = true;
                share.last_sync = Some(Local::now().naive_local());
                let id = share.list_id;
                self.store.shares.push(share);
                self.notify(trf("“{name}” is shared with your household", &[("name", &self.store.list_name(id))]));
            }
            // Already here (say, from "Sync my devices"): it's a household list now.
            None => match self.store.shares.iter_mut().find(|s| s.list_id == resp.list_id) {
                Some(s) => s.household = true,
                None => {
                    // The list is here but not shared: sync it under the household's code.
                    let share = sync::Share {
                        list_id: resp.list_id,
                        hub: hub.into(),
                        code: code.into(),
                        rev: 0,
                        known: Default::default(),
                        last_sync: None,
                        list_base: None,
                        list_ready: false,
                        household: true,
                    };
                    self.store.shares.push(share);
                }
            },
        }
        self.dirty = true;
        self.last_sync_at = None;
    }

    /// A household's code was entered (or its link opened).
    fn join_household(&mut self, hub: String, code: String, resp: &sync::SyncResponse) {
        let error = match &self.store.household {
            Some(hh) if hh.share.list_id == resp.list_id => Some(tr("You're already in this household.")),
            Some(_) => Some(tr("You're already in a household. Leave it first (Settings, Family sharing).")),
            None => None,
        };
        if let Some(e) = error {
            if let Some(d) = self.share_dialog.as_mut() {
                d.busy = false;
                d.error = Some(e.into());
            }
            return;
        }
        self.store.household = Some(sync::Household::new(resp.list_id, hub, code));
        self.dirty = true;
        self.last_sync_at = None;
        self.share_dialog = None;
        platform::clear_link();
        self.notify(tr("You joined the household. Its lists are on their way."));
    }

    /// Shares a list with the household (getting it a code first, if it has none).
    fn household_add(&mut self, list: Uuid) {
        let Some(hh) = self.store.household.as_mut() else { return };
        hh.left.retain(|l| *l != list);
        let hub = hh.share.hub.clone();
        let on_service = sync::is_service(&hub);
        match self.store.shares.iter_mut().find(|s| s.list_id == list) {
            // On a hub at home, in a household on RustDo sharing: it gets a code there, as the
            // others may not reach the hub. Until then it keeps syncing as it did.
            Some(s) if on_service && !sync::is_service(&s.hub) => {
                s.household = false;
                if self.household_pending.insert(list) {
                    self.sync_jobs.push(Job::Share { hub, list_id: list });
                }
            }
            Some(s) => {
                s.household = true;
                self.dirty = true;
                self.last_sync_at = None;
            }
            None => {
                if self.household_pending.insert(list) {
                    self.sync_jobs.push(Job::Share { hub, list_id: list });
                }
            }
        }
    }

    /// Takes a list out of the household: it stops syncing for everyone in it, and each
    /// keeps their copy.
    fn household_remove(&mut self, list: Uuid) {
        self.household_pending.remove(&list);
        self.store.shares.retain(|s| s.list_id != list);
        self.dirty = true;
        self.last_sync_at = None;
    }

    /// A new list: shared with the household straight away, if that's turned on.
    fn list_created(&mut self, list: Uuid) {
        if self.store.household.as_ref().is_some_and(|h| h.auto) {
            self.household_add(list);
        }
    }

    fn household_menu_items(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new(tr("🏠 Household")).strong());
        let small = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).weak().small()).wrap());
        };
        let Some(hh) = self.store.household.clone() else {
            let own_hub = self.store.settings.hub.clone().filter(|h| !sync::is_service(h));
            small(ui, tr("Share lists with the people you live with. Everyone in a household sees the lists shared with it, and new lists show up for them by themselves."));
            // Someone with their own hub: say where the household goes (their hub, unless they
            // pick RustDo sharing).
            let mut use_own = own_hub.is_some() && self.household_own_hub.unwrap_or(true);
            if let Some(hub) = &own_hub {
                ui.radio_value(&mut use_own, false, tr("RustDo sharing: free, encrypted, works anywhere"));
                ui.radio_value(&mut use_own, true, format!("{} ({hub})", tr("My own RustDo Hub")));
                self.household_own_hub = Some(use_own);
            }
            ui.horizontal_wrapped(|ui| {
                let busy = self.household_making.is_some();
                if ui.add_enabled(!busy, egui::Button::new(tr("Start a household"))).clicked() {
                    let id = Uuid::new_v4();
                    self.household_making = Some(id);
                    self.household_error = None;
                    let hub = own_hub.clone().filter(|_| use_own).unwrap_or_else(sync::service);
                    self.sync_jobs.push(Job::Share { hub, list_id: id });
                }
                if ui.add_enabled(!busy, egui::Button::new(tr("Join a household…"))).clicked() {
                    self.open_share_dialog(None);
                    if let Some(d) = self.share_dialog.as_mut() {
                        d.household = true;
                    }
                    self.close_settings(ui);
                }
                if busy {
                    ui.spinner();
                }
            });
            if let Some(e) = &self.household_error {
                ui.label(RichText::new(e).color(danger()).small());
            }
            return;
        };
        small(ui, tr("Send this code or link to the people who should join your household:"));
        ui.add(egui::Label::new(RichText::new(&hh.share.code).monospace().strong()).selectable(true).wrap());
        ui.horizontal_wrapped(|ui| {
            copy_button(ui, tr("Copy code"), || hh.share.code.clone());
            if let Some(secret) = crate::e2e::Secret::parse(&hh.share.code).filter(|_| sync::is_service(&hh.share.hub)) {
                let link = secret.link();
                copy_button(ui, tr("Copy link"), move || link.clone());
            }
        });
        if sync::is_service(&hh.share.hub) {
            small(ui, tr("On their phone: Settings, Sync & sharing, Join a household…"));
        } else {
            // The code alone isn't enough: they need the hub's address too.
            small(ui, tr("On their phone: Settings, Sync & sharing, Join a household…, then “My own RustDo Hub” with this address and the code:"));
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(&hh.share.hub).monospace()).selectable(true).wrap());
                copy_button(ui, tr("Copy address"), || hh.share.hub.clone());
            });
            small(ui, tr("Easier: move the household and its lists to RustDo sharing. Then a link is all they need, and it works away from home. Anything else using these lists' old codes (like Home Assistant) has to join again."));
            ui.horizontal(|ui| {
                let busy = self.household_making.is_some();
                if ui.add_enabled(!busy, egui::Button::new(tr("Move to RustDo sharing"))).clicked() {
                    let id = Uuid::new_v4();
                    self.household_making = Some(id);
                    self.household_error = None;
                    self.sync_jobs.push(Job::Share { hub: sync::service(), list_id: id });
                }
                if busy {
                    ui.spinner();
                }
            });
        }
        if self.household_old_hub {
            ui.add(
                egui::Label::new(
                    RichText::new(tr("Your RustDo Hub is too old for households, so the others don't get these lists yet. Update it to 0.7.8 or newer; the lists follow by themselves."))
                        .color(danger())
                        .small(),
                )
                .wrap(),
            );
        }
        let mut auto = hh.auto;
        if ui.checkbox(&mut auto, tr("Share new lists with the household")).changed() {
            if let Some(h) = self.store.household.as_mut() {
                h.auto = auto;
            }
            self.dirty = true;
        }
        ui.label(RichText::new(tr("Shared with the household:")).small());
        let lists: Vec<(Uuid, String)> = self.store.lists.iter().map(|l| (l.id, l.name.clone())).collect();
        for (id, name) in lists {
            let on = self.household_pending.contains(&id) || self.store.shares.iter().any(|s| s.list_id == id && s.household);
            let mut ticked = on;
            ui.horizontal(|ui| {
                if ui.checkbox(&mut ticked, &name).changed() {
                    if ticked {
                        self.household_add(id);
                    } else {
                        self.household_remove(id);
                    }
                }
                if self.household_pending.contains(&id) {
                    ui.spinner();
                }
            });
        }
        small(ui, tr("Unticking a list stops it syncing for everyone in the household. Each of you keeps your own copy."));
        if let Some(e) = &self.household_error {
            ui.label(RichText::new(e).color(danger()).small());
        }
        if !self.household_leave {
            if ui.button(tr("Leave household…")).clicked() {
                self.household_leave = true;
            }
        } else {
            small(ui, tr("Leave the household on this device? Your lists stay here and keep syncing; new lists won't be shared."));
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr("Leave household")).color(Color32::WHITE)).clicked() {
                    self.store.household = None;
                    for s in &mut self.store.shares {
                        s.household = false;
                    }
                    self.household_leave = false;
                    self.dirty = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    self.household_leave = false;
                }
            });
        }
    }

    /// A shared note's round with the hub came back.
    fn note_synced(&mut self, out: &sync::Outgoing, resp: &sync::SyncResponse) {
        let mut s = notes_ui::lock(&self.notes);
        let Some(idx) = s.notes.shares.iter().position(|ns| ns.share.list_id == out.list_id) else { return };
        let mut ns = s.notes.shares.remove(idx);
        let before = ns.share.rev;
        sync::note_apply(&mut s.notes, &mut ns, out, resp);
        ns.share.last_sync = Some(Local::now().naive_local());
        let changed = ns.share.rev != before || !out.sent.is_empty();
        s.notes.shares.insert(idx, ns);
        if changed {
            s.changed();
        }
        self.sync_error = None;
    }

    /// "Share note": RustDo sharing made the note's code (or couldn't).
    fn note_shared(&mut self, list_id: Uuid, hub: String, result: Result<String, String>) {
        let Some(d) = self.note_share.as_mut() else { return };
        d.making = None;
        match result {
            Ok(code) => {
                let note = d.note;
                let mut s = notes_ui::lock(&self.notes);
                if s.notes.get(note).is_some() && !s.notes.shares.iter().any(|ns| ns.note == note) {
                    let share = sync::Share { list_id, hub, code, rev: 0, known: Default::default(), last_sync: None, list_base: None, list_ready: false, household: false };
                    s.notes.shares.push(sync::NoteShare { note, share });
                    s.changed();
                }
                self.last_sync_at = None; // upload it right away
            }
            Err(e) => d.error = Some(e),
        }
    }

    /// Someone's shared note was joined: it goes on the Sticky notes page.
    fn joined_note(&mut self, note: notes::StickyNote, ns: sync::NoteShare) {
        let title = note.title().to_string();
        let mut s = notes_ui::lock(&self.notes);
        if s.notes.get(note.id).is_some() {
            drop(s);
            if let Some(d) = self.share_dialog.as_mut() {
                d.busy = false;
                d.error = Some(tr("You already have this note.").into());
            }
            return;
        }
        let mut ns = ns;
        ns.share.last_sync = Some(Local::now().naive_local());
        s.notes.notes.push(note);
        s.notes.shares.push(ns);
        s.changed();
        drop(s);
        self.share_dialog = None;
        self.notes_page = true;
        self.show_nav = false;
        platform::clear_link();
        self.notify(trf("Joined the shared note “{title}”", &[("title", &title)]));
    }

    fn open_note_share(&mut self, note: Uuid) {
        self.note_share = Some(NoteShareDialog { note, making: None, error: None });
    }

    /// "Share note": make a code for a sticky note, or show it, or stop sharing.
    fn note_share_dialog(&mut self, ctx: &egui::Context) {
        let Some(d) = self.note_share.as_ref() else { return };
        let note = d.note;
        let busy = d.making.is_some();
        let error = d.error.clone();
        let (title, existing) = {
            let s = notes_ui::lock(&self.notes);
            let Some(n) = s.notes.get(note) else {
                drop(s);
                self.note_share = None;
                return;
            };
            (n.title().to_string(), s.notes.shares.iter().find(|ns| ns.note == note).cloned())
        };
        let mut open = true;
        let mut share = false;
        let mut stop = false;
        let heading = if existing.is_some() { tr("Shared note") } else { tr("Share note") };
        dialog_window(ctx, heading, self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 380.0));
            match &existing {
                Some(ns) => {
                    ui.add(egui::Label::new(trf("“{title}” is shared. Anyone with this code or link can add it to their RustDo; edits show up for everyone:", &[("title", &title)])).wrap());
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&ns.share.code).monospace().size(18.0).strong()).selectable(true).wrap());
                    if let Some(secret) = crate::e2e::Secret::parse(&ns.share.code) {
                        let qr_id = Id::new(("note_share_qr", note));
                        let mut show_qr = ui.data(|d| d.get_temp::<bool>(qr_id)).unwrap_or(false);
                        ui.horizontal_wrapped(|ui| {
                            copy_button(ui, tr("Copy code"), || ns.share.code.clone());
                            let link = secret.link();
                            copy_button(ui, tr("Copy link"), move || link.clone());
                            let label = if show_qr { tr("Hide QR code") } else { tr("QR code") };
                            if ui.button(label).clicked() {
                                show_qr = !show_qr;
                            }
                        });
                        ui.data_mut(|d| d.insert_temp(qr_id, show_qr));
                        if show_qr {
                            ui.add(egui::Label::new(RichText::new(tr("Scan it with a phone's camera: RustDo opens with the code filled in.")).small()).wrap());
                            ui.vertical_centered(|ui| qr_code(ui, &secret.link(), 220.0));
                        }
                    }
                    ui.label(RichText::new(tr("🔒 End-to-end encrypted: the hub can't read this note.")).color(success()).small());
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr("Shared: the text, checklist and colours. Where the note sits, its section and pin stay yours. To add it, the other person opens the link, or chooses Join a shared list and types the code."))
                                .weak()
                                .small(),
                        )
                        .wrap(),
                    );
                    let status = match (&self.sync_error, ns.share.last_sync) {
                        (Some(e), _) => RichText::new(trf("Can't sync right now: {e}", &[("e", &e)])).color(danger()),
                        (None, Some(t)) => RichText::new(trf("Last synced {time}", &[("time", &format_time(t, self.store.settings.clock_24h))])).weak(),
                        (None, None) => RichText::new(tr("Syncing…")).weak(),
                    };
                    ui.label(status.small());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Done")).clicked() {
                            self.note_share = None;
                        }
                        if ui.button(tr("Stop sharing on this device")).on_hover_text(tr("The note stays here, but stops syncing with the others")).clicked() {
                            stop = true;
                        }
                    });
                }
                None => {
                    ui.add(egui::Label::new(trf("Share “{title}” with someone: they get their own copy, and edits show up for both of you.", &[("title", &title)])).wrap());
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr("Shared through RustDo sharing, end-to-end encrypted. Only the text, checklist and colours are shared; where the note sits, its section and pin stay yours."))
                                .weak()
                                .small(),
                        )
                        .wrap(),
                    );
                    if let Some(e) = &error {
                        ui.colored_label(danger(), e);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!busy, egui::Button::new(RichText::new(tr("Share")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                            share = true;
                        }
                        if busy {
                            ui.spinner();
                        }
                        if ui.button(tr("Cancel")).clicked() {
                            self.note_share = None;
                        }
                    });
                }
            }
        });
        if !open {
            self.note_share = None;
        }
        if share {
            let list_id = Uuid::new_v4();
            if let Some(d) = self.note_share.as_mut() {
                d.making = Some(list_id);
                d.error = None;
            }
            self.sync_jobs.push(Job::Share { hub: sync::service(), list_id });
        }
        if stop {
            let mut s = notes_ui::lock(&self.notes);
            s.notes.shares.retain(|ns| ns.note != note);
            s.changed();
            drop(s);
            self.note_share = None;
            self.notify(tr("The note isn't shared from this device any more."));
        }
    }

    fn share_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.share_dialog.as_mut() else { return };
        let mut open_guide = false;
        let list = dialog.list;
        let existing = list.and_then(|id| self.store.shares.iter().find(|s| s.list_id == id)).cloned();
        let title = match (list, &existing) {
            (None, _) if dialog.household => tr("Join a household"),
            (None, _) => tr("Join a shared list"),
            (Some(_), Some(_)) => tr("Shared list"),
            (Some(_), None) => tr("Share list"),
        };
        let list_name = list.map(|id| self.store.list_name(id).to_string()).unwrap_or_default();
        let mut close = false;
        let mut stop_sharing = false;
        let mut submit = false;
        let mut move_to_service = false;
        let mut new_code = false;
        let mut delete_shared = false;
        dialog_window(ctx, title, self.insets)
            .show(ctx, |ui| {
                ui.set_max_width(dialog_width(ui, 380.0));
                if let Some(share) = &existing {
                    ui.label(trf("“{list_name}” is shared. Anyone with this code can join it from their RustDo:", &[("list_name", &list_name)]));
                    ui.add_space(4.0);
                    let secret = crate::e2e::Secret::parse(&share.code);
                    if let Some(secret) = &secret {
                        // Encrypted (0.6): a longer code, and a link that fills it in.
                        ui.add(egui::Label::new(RichText::new(&share.code).monospace().size(18.0).strong()).selectable(true).wrap());
                        // Links (and their QR codes) open RustDo with RustDo sharing chosen:
                        // only for lists shared there.
                        let on_service = sync::is_service(&share.hub);
                        let qr_id = Id::new(("share_qr", share.list_id));
                        let mut show_qr = ui.data(|d| d.get_temp::<bool>(qr_id)).unwrap_or(false);
                        ui.horizontal_wrapped(|ui| {
                            copy_button(ui, tr("Copy code"), || share.code.clone());
                            if on_service {
                                let link = secret.link();
                                copy_button(ui, tr("Copy link"), move || link.clone());
                                let label = if show_qr { tr("Hide QR code") } else { tr("QR code") };
                                if ui.button(label).clicked() {
                                    show_qr = !show_qr;
                                }
                            }
                        });
                        ui.data_mut(|d| d.insert_temp(qr_id, show_qr));
                        if on_service && show_qr {
                            ui.add(egui::Label::new(RichText::new(tr("Scan it with a phone's camera: RustDo opens with the code filled in.")).small()).wrap());
                            ui.vertical_centered(|ui| qr_code(ui, &secret.link(), 220.0));
                        }
                        ui.label(RichText::new(tr("🔒 End-to-end encrypted: the hub can't read this list.")).color(success()).small());
                    } else {
                        ui.horizontal(|ui| {
                            ui.add(egui::Label::new(RichText::new(&share.code).monospace().size(26.0).strong()).selectable(true));
                            copy_button(ui, tr("Copy"), || share.code.clone());
                        });
                    }
                    if sync::is_service(&share.hub) {
                        ui.label(RichText::new(tr("Shared through RustDo sharing")).weak().small());
                    } else {
                        ui.label(RichText::new(trf("Hub: {hub}", &[("hub", &share.hub)])).weak().small());
                    }
                    let status = match (&self.sync_error, share.last_sync) {
                        (Some(e), _) => RichText::new(trf("Can't sync right now: {e}", &[("e", &e)])).color(danger()),
                        (None, Some(t)) => RichText::new(trf("Last synced {time}", &[("time", &format_time(t, self.store.settings.clock_24h))])).weak(),
                        (None, None) => RichText::new(tr("Syncing…")).weak(),
                    };
                    ui.label(status.small());
                    ui.add_space(8.0);
                    // A list shared before 0.6, on a hub: offer to move it to RustDo sharing.
                    if secret.is_none() {
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    "Move it to RustDo sharing: encrypted, and it works anywhere. You get a new code; the others need to join again with it (their copy stops syncing with yours until they do).",
                                ))
                                .weak()
                                .small(),
                            )
                            .wrap(),
                        );
                        ui.horizontal(|ui| {
                            if ui.add_enabled(!dialog.busy, egui::Button::new(tr("Move to RustDo sharing"))).clicked() {
                                move_to_service = true;
                            }
                            if dialog.busy {
                                ui.spinner();
                            }
                        });
                    }
                    // A new code: the old one (and its link) stop working for everyone.
                    if dialog.confirm_new_code {
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    "Make a new code? The old code and link stop working, for everyone. Send the new one to the people who should still have the list; they join again with it (their own copy stays on their device).",
                                ))
                                .small(),
                            )
                            .wrap(),
                        );
                        ui.horizontal(|ui| {
                            if ui.add_enabled(!dialog.busy, egui::Button::new(RichText::new(tr("Make a new code")).color(Color32::WHITE)).fill(DANGER_FILL)).clicked() {
                                new_code = true;
                            }
                            if ui.button(tr("Cancel")).clicked() {
                                dialog.confirm_new_code = false;
                            }
                            if dialog.busy {
                                ui.spinner();
                            }
                        });
                    }
                    if let Some(e) = &dialog.error {
                        ui.label(RichText::new(e).color(danger()).small());
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr("Close")).clicked() {
                            close = true;
                        }
                        if !dialog.confirm_new_code
                            && ui.button(tr("New code…")).on_hover_text(tr("Stop the old code and link working, say if it reached the wrong person")).clicked()
                        {
                            dialog.confirm_new_code = true;
                        }
                        if dialog.confirm_stop.is_none() && ui.button(tr("Stop syncing on this device…")).clicked() {
                            dialog.confirm_stop = Some(false);
                        }
                    });
                    // Stopping: this device only, or also delete the list from RustDo sharing
                    // (or the hub), for everyone in it.
                    if let Some(mut delete) = dialog.confirm_stop {
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(tr("Stop syncing this list on this device? It stays here as a normal list.")).small()).wrap());
                        let label = if sync::is_service(&share.hub) {
                            tr("Also delete the list from RustDo sharing, for everyone in it")
                        } else {
                            tr("Also delete the list from the hub, for everyone in it")
                        };
                        ui.checkbox(&mut delete, label);
                        dialog.confirm_stop = Some(delete);
                        ui.horizontal(|ui| {
                            if ui.button(tr("Stop syncing")).clicked() {
                                stop_sharing = true;
                                delete_shared = delete;
                            }
                            if ui.button(tr("Cancel")).clicked() {
                                dialog.confirm_stop = None;
                            }
                        });
                    }
                    return;
                }
                // Where: RustDo sharing (the default), or your own hub.
                ui.radio_value(&mut dialog.own_hub, false, tr("RustDo sharing: free, encrypted, works anywhere"));
                ui.radio_value(&mut dialog.own_hub, true, tr("My own RustDo Hub"));
                if !dialog.own_hub {
                    ui.hyperlink_to(RichText::new(tr("What RustDo sharing stores (privacy policy)")).small(), update::PRIVACY);
                }
                ui.add_space(4.0);
                let intro = match (list.is_some(), dialog.own_hub) {
                    (true, false) => trf(
                        "Share “{list_name}”. You'll get a code and a link to send. The list is encrypted on your devices: only people with the code can read it, not even RustDo.",
                        &[("list_name", &list_name)],
                    ),
                    (true, true) => trf(
                        "Share “{list_name}” through your RustDo Hub. You'll get a code; anyone who has it and can reach the hub can see and change this list.",
                        &[("list_name", &list_name)],
                    ),
                    (false, false) => tr("Enter the code, or paste the link someone sent you.").to_string(),
                    (false, true) => tr("Enter your RustDo Hub's address and the code someone gave you.").to_string(),
                };
                ui.add(egui::Label::new(RichText::new(intro).small()).wrap());
                ui.add_space(6.0);
                if dialog.own_hub {
                    ui.label(RichText::new(tr("Hub address")).small());
                    let example = if cfg!(target_arch = "wasm32") { "e.g. https://todo.example.com" } else { "e.g. 192.168.1.20:7979" };
                    let r = field_with_paste(ui, &mut dialog.hub, example, "share_hub");
                    if platform::page_is_https() && dialog.hub.trim_start().starts_with("http://") {
                        ui.label(RichText::new(tr("The web app can only reach a hub on an https:// address.")).color(danger()).small());
                    }
                    submit |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && list.is_some();
                }
                if list.is_none() {
                    ui.label(RichText::new(tr("Share code")).small());
                    let r = field_with_paste(ui, &mut dialog.code, tr("Code or link"), "share_code");
                    submit |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                }
                if let Some(e) = &dialog.error {
                    ui.label(RichText::new(e).color(danger()).small());
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let label = if list.is_some() { tr("Share") } else { tr("Join") };
                    if ui.add_enabled(!dialog.busy, egui::Button::new(label)).clicked() {
                        submit = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        close = true;
                    }
                    if dialog.busy {
                        ui.spinner();
                    }
                });
                if dialog.own_hub
                    && ui.add(egui::Button::new(RichText::new(tr("No hub yet? How syncing and sharing work")).small()).frame(false)).clicked()
                {
                    open_guide = true;
                }
            });

        if new_code && !dialog.busy {
            if let Some(share) = &existing {
                dialog.error = None;
                dialog.busy = true;
                dialog.moving = true;
                dialog.renew = Some((share.hub.clone(), share.code.clone()));
                // The same place: RustDo sharing, or the same hub.
                self.sync_jobs.push(Job::Share { hub: share.hub.clone(), list_id: share.list_id });
            }
        }
        if move_to_service && !dialog.busy {
            if let Some(list_id) = list {
                dialog.error = None;
                dialog.busy = true;
                dialog.moving = true;
                self.sync_jobs.push(Job::Share { hub: sync::service(), list_id });
            }
        }
        if submit && !dialog.busy {
            dialog.error = None;
            let hub = if dialog.own_hub { sync::normalize_hub(&dialog.hub) } else { Some(sync::service()) };
            let own_hub = dialog.own_hub;
            // A hub's 8-character code can't be on RustDo sharing.
            let hub_code_on_service = !own_hub && list.is_none() && sync::normalize_code(&dialog.code).is_some_and(|c| !sync::is_encrypted(&c));
            if hub_code_on_service {
                dialog.error = Some(tr("That code is from a RustDo Hub: choose “My own RustDo Hub” and enter the hub's address.").into());
            }
            match hub.filter(|_| !hub_code_on_service) {
                None if hub_code_on_service => {}
                None => dialog.error = Some(tr("Enter the hub's address, e.g. 192.168.1.20:7979").into()),
                Some(hub) => match list {
                    Some(list_id) => {
                        dialog.busy = true;
                        self.sync_jobs.push(Job::Share { hub: hub.clone(), list_id });
                        if own_hub {
                            self.store.settings.hub = Some(hub);
                            self.dirty = true;
                        }
                    }
                    None => match sync::normalize_code(&dialog.code) {
                        None => dialog.error = Some(tr("A share code looks like K7QM-2XPD, or for an encrypted list K7QM-2XPD-… (24 letters and numbers). A share link works too.").into()),
                        Some(code) => {
                            dialog.busy = true;
                            self.sync_jobs.push(Job::Join { hub: hub.clone(), code });
                            if own_hub {
                                self.store.settings.hub = Some(hub);
                                self.dirty = true;
                            }
                        }
                    },
                },
            }
        }
        if stop_sharing {
            if let Some(id) = list {
                if let Some(share) = existing.as_ref().filter(|_| delete_shared) {
                    self.sync_jobs.push(Job::Close { hub: share.hub.clone(), code: share.code.clone() });
                }
                // A household list: not joined again on this device (unless deleted for everyone,
                // which takes it out of the household too).
                if existing.as_ref().is_some_and(|s| s.household) && !delete_shared {
                    if let Some(hh) = self.store.household.as_mut() {
                        hh.left.push(id);
                        hh.share.known.remove(&id);
                    }
                }
                self.store.shares.retain(|s| s.list_id != id);
                self.dirty = true;
                self.notify(if delete_shared {
                    tr("The list was deleted from sharing and no longer syncs. It stays here as a normal list.")
                } else {
                    tr("This list no longer syncs on this device. It stays here as a normal list.")
                });
            }
            close = true;
        }
        if open_guide {
            self.hub_guide = true;
        }
        if close {
            self.share_dialog = None;
            platform::clear_link();
        }
    }

    fn notification_menu_items(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("Notifications")).strong());
        if ui
            .checkbox(&mut self.store.settings.notifications, tr("Notify me about reminders"))
            .changed()
        {
            self.dirty = true;
            self.helper_handled = false; // start or stop the Windows reminder helper
        }
        let note = if cfg!(target_os = "android") {
            tr("Shown as a notification at the reminder time, even when RustDo is closed. While RustDo is open, it shows its own pop-up.")
        } else if cfg!(windows) {
            tr("Windows shows them at the reminder time, even after you close RustDo (a small background helper starts with Windows).")
        } else if cfg!(target_arch = "wasm32") {
            tr("Shown while this app is open (browsers can't notify a closed web page).")
        } else {
            tr("Shown while RustDo is running (minimized is fine).")
        };
        ui.label(RichText::new(note).weak().small());
        ui.add_space(6.0);
        if ui.checkbox(&mut self.store.settings.nudges, tr("Tell me when someone gives me a chore")).changed() {
            self.dirty = true;
        }
        let id = Id::new("nudge_name");
        if self.store.settings.nudges && (self.store.settings.my_name.trim().is_empty() || ui.memory(|m| m.has_focus(id))) {
            // Without a name nothing can be yours.
            ui.horizontal(|ui| {
                let label = ui.label(tr("Your name in chores lists"));
                let r = ui.add(egui::TextEdit::singleline(&mut self.store.settings.my_name).id(id).hint_text(tr("Your name")).desired_width(140.0));
                if r.labelled_by(label.id).changed() {
                    self.dirty = true;
                }
            });
        }
        ui.label(RichText::new(nudge::note()).weak().small());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let label = ui.label(tr("Morning summary"));
            let clock = self.store.settings.clock_24h;
            let text = |t: Option<chrono::NaiveTime>| t.map_or_else(|| tr("Off").to_string(), |t| crate::model::format_time(t, clock));
            let morning = &mut self.store.settings.morning;
            let before = *morning;
            egui::ComboBox::from_id_salt("morning").selected_text(text(before)).show_ui(ui, |ui| {
                ui.selectable_value(morning, None, text(None));
                for t in nudge::morning_times() {
                    ui.selectable_value(morning, Some(t), text(Some(t)));
                }
            }).response.labelled_by(label.id);
            if *morning != before {
                self.dirty = true;
            }
        });
        ui.label(RichText::new(tr("What's due today, for you or anyone. Nothing due, no message.")).weak().small());
        #[cfg(target_os = "android")]
        if self.store.settings.notifications || self.store.settings.nudges || self.store.settings.morning.is_some() {
            if !platform::android_notifications_allowed() {
                ui.label(RichText::new(tr("Android isn't allowing RustDo's notifications, so they only show while RustDo is open.")).color(danger()).small());
                if ui.button(tr("Allow notifications")).clicked() {
                    platform::android_ask_notifications(true);
                }
            } else if !platform::android_exact_alarms_allowed() {
                ui.label(RichText::new(tr("Reminders may arrive a few minutes late. To get them on the minute, allow \"Alarms & reminders\" for RustDo.")).weak().small());
                if ui.button(tr("Allow exact times…")).clicked() {
                    platform::android_open_exact_alarm_settings();
                }
            }
            // Coming back from Android's settings: show the new state.
            ui.ctx().request_repaint_after(StdDuration::from_secs(1));
        }
        if cfg!(target_arch = "wasm32") && (self.store.settings.notifications || self.store.settings.nudges) {
            match notify::web_permission() {
                "default" => {
                    if ui.button(tr("Allow notifications")).clicked() {
                        notify::web_request_permission();
                    }
                }
                "denied" => {
                    ui.label(RichText::new(tr("Notifications are blocked in this browser's site settings.")).color(danger()).small());
                }
                "unsupported" => {
                    ui.label(RichText::new(tr("This browser doesn't support notifications.")).weak().small());
                }
                _ => {}
            }
        }
    }

    fn backup_menu_items(&mut self, ui: &mut egui::Ui) {
        let now = Local::now().naive_local();
        ui.label(RichText::new(tr("Backups")).strong());
        let where_text = if cfg!(target_arch = "wasm32") {
            tr("A backup is saved automatically each day in this browser (last 7 days).").to_string()
        } else if cfg!(target_os = "android") {
            tr("A backup is saved automatically each day on this phone (last 14 days). Uninstalling the app removes them.").to_string()
        } else {
            trf(
                "A backup of your tasks and sticky notes is saved automatically each day in the Backups folder (last {days} days).",
                &[("days", &storage::KEEP_BACKUPS)],
            )
        };
        ui.add(egui::Label::new(RichText::new(where_text).weak().small()).wrap())
            .on_hover_text(self.storage.backups_location());
        if let Some(last) = self.store.settings.last_export {
            let when = relative_date(last.date(), now.date()).to_lowercase();
            ui.label(RichText::new(trf("Last exported: {when}", &[("when", &when)])).weak().small());
        }

        let export_label = if cfg!(target_os = "android") { tr("Copy backup to clipboard") } else { tr("Export backup…") };
        if ui.button(export_label).clicked() {
            self.close_settings(ui);
            let ctx = ui.ctx().clone();
            self.export_backup(&ctx, now);
        }
        if cfg!(target_os = "android") && ui.button(tr("Restore from pasted backup…")).clicked() {
            self.close_settings(ui);
            self.paste_restore = Some(String::new());
        }
        if ui.button(tr("Restore from backup…")).clicked() {
            self.close_settings(ui);
            let ctx = ui.ctx().clone();
            self.pick_restore_file(&ctx);
        }

        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Back up sticky notes…")).on_hover_text(tr("Save just your sticky notes to a file")).clicked() {
                    self.close_settings(ui);
                    let ctx = ui.ctx().clone();
                    self.backup_notes(&ctx, now.date());
                }
                if ui.button(tr("Restore sticky notes…")).on_hover_text(tr("Bring notes back from a backup (your current notes are kept)")).clicked() {
                    self.close_settings(ui);
                    let ctx = ui.ctx().clone();
                    self.pick_notes_restore_file(&ctx);
                }
            });
            if let Some(dir) = self.storage.folder() {
                if ui
                    .button(tr("Open RustDo folder"))
                    .on_hover_text(format!("{}\n{}", dir.display(), tr("Your tasks (tasks.json) and the Backups folder")))
                    .clicked()
                {
                    self.close_settings(ui);
                    platform::open_folder(&dir);
                }
            }
            match self.store.settings.backup_dir.clone() {
                Some(extra) => {
                    ui.add(egui::Label::new(RichText::new(trf("Also backing up to {extra}", &[("extra", &extra)])).small()).wrap());
                    ui.horizontal(|ui| {
                        if small_btn(ui, tr("Change…")).clicked() {
                            self.close_settings(ui);
                            self.choose_backup_folder(now.date());
                        }
                        if small_btn(ui, tr("Stop")).clicked() {
                            self.store.settings.backup_dir = None;
                            self.dirty = true;
                            self.close_settings(ui);
                        }
                    });
                }
                None => {
                    if ui
                        .button(tr("Also back up to a folder…"))
                        .on_hover_text(tr("For example a OneDrive or USB folder, so a copy lives off this PC."))
                        .clicked()
                    {
                        self.close_settings(ui);
                        self.choose_backup_folder(now.date());
                    }
                }
            }
        }
    }

    /// Files dropped onto the window (desktop gives a path, the browser gives the bytes).
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.first().cloned());
        let Some(file) = dropped else { return };
        if let Some(bytes) = &file.bytes {
            self.load_import(&file.name, bytes);
            return;
        }
        if let Some(path) = &file.path {
            match std::fs::read(path) {
                Ok(bytes) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    self.load_import(&name, &bytes);
                }
                Err(e) => self.notify(trf("Couldn't read {path}: {e}", &[("path", &path.display()), ("e", &e)])),
            }
        }
    }

    fn import_dialog(&mut self, ctx: &egui::Context, now: NaiveDateTime) {
        let Some(pending) = &mut self.pending_import else { return };
        let mut confirm = false;
        let mut cancel = false;
        let existing: Vec<String> = self.store.lists.iter().map(|l| l.name.to_lowercase()).collect();
        dialog_window(ctx, tr("Import tasks"), self.insets)
            .show(ctx, |ui| {
                ui.set_max_width(dialog_width(ui, 480.0));
                let imp = &pending.import;
                ui.label(format!(
                    "{} from {}: {} list{}, {} task{} ({} completed).",
                    imp.source,
                    pending.file_name,
                    imp.lists.len(),
                    if imp.lists.len() == 1 { "" } else { "s" },
                    imp.task_count(),
                    if imp.task_count() == 1 { "" } else { "s" },
                    imp.completed_count(),
                ));
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    egui::Grid::new("import_lists").striped(true).num_columns(3).show(ui, |ui| {
                        ui.label(RichText::new(tr("List")).strong());
                        ui.label(RichText::new(tr("Open")).strong());
                        ui.label(RichText::new("").strong());
                        ui.end_row();
                        for l in &imp.lists {
                            let open = l.tasks.iter().filter(|t| !t.done).count();
                            ui.label(&l.name);
                            ui.label(open.to_string());
                            let note = if l.is_default {
                                tr("into your Tasks list")
                            } else if existing.contains(&l.name.trim().to_lowercase()) {
                                tr("merged with existing list")
                            } else {
                                tr("new list")
                            };
                            ui.label(RichText::new(note).weak());
                            ui.end_row();
                        }
                    });
                });
                if !imp.warnings.is_empty() {
                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(format!("⚠ {} note(s)", imp.warnings.len())).show(ui, |ui| {
                        for w in &imp.warnings {
                            ui.add(egui::Label::new(RichText::new(w).weak()).wrap());
                        }
                    });
                }
                ui.add_space(6.0);
                ui.checkbox(&mut pending.include_completed, trf("Also import {n} completed tasks", &[("n", &imp.completed_count())]));
                ui.label(
                    RichText::new(tr("Tasks you've already imported are skipped. A backup of your current tasks is saved first."))
                        .weak()
                        .small(),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(tr("Import")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                        confirm = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });

        if cancel {
            self.pending_import = None;
        } else if confirm {
            let pending = self.pending_import.take().unwrap();
            if self.can_save {
                if let Err(e) = self.storage.snapshot(&self.store, "before-import") {
                    self.notify(trf("Import cancelled: couldn't save a backup first ({e}).", &[("e", &e)]));
                    return;
                }
            }
            let report = import::apply(&mut self.store, &pending.import, pending.include_completed, now);
            self.dirty = true;
            self.view = View::All;
            self.notes_page = false;
            self.search.clear();
            self.notify(report.summary());
        }
    }

    /// A swipe ticked a task off: done, with Undo in the toast.
    fn complete_with_undo(&mut self, id: Uuid) {
        let Some(title) = self.store.task(id).filter(|t| !t.done).map(|t| t.title.clone()) else { return };
        let next = self.store.set_done(id, true, Local::now().naive_local());
        self.dirty = true;
        let text = if next.is_some() {
            trf("Completed “{title}”. The next one is scheduled.", &[("title", &title)])
        } else {
            trf("Completed “{title}”", &[("title", &title)])
        };
        self.toast = Some(Toast { text, undo: Some(UndoOp::Completed { id, next }), at: Instant::now() });
    }

    fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast { text: text.into(), undo: None, at: Instant::now() });
    }

    /// Nudges: a message in the window while it's in use, else a notification.
    fn show_nudges(&mut self, found: Vec<nudge::Nudge>) {
        for n in self.nudged.fresh(&self.store, found) {
            if cfg!(target_os = "android") || self.focused {
                self.notify(nudge::line(&n));
            } else {
                notify::show(&n.title, &n.body);
            }
        }
    }

    /// The morning summary, while RustDo is open (on Android an alarm brings it).
    fn morning_tick(&mut self, now: NaiveDateTime) {
        if !cfg!(target_os = "android") && nudge::is_morning(&self.store, now) {
            let found = nudge::morning(&self.store, now.date()).into_iter().collect();
            self.show_nudges(found);
        }
    }

    fn persist(&mut self) {
        self.dirty = false;
        if !self.can_save {
            return;
        }
        self.sync_soon = true;
        self.account_soon = true;
        nudge::note_given(&mut self.store, &mut self.people, Local::now().naive_local());
        match self.storage.save(&self.store) {
            Ok(()) => {
                self.backup_pending = true;
                #[cfg(target_os = "android")]
                platform::android_data_changed();
            }
            Err(e) => {
                log::error!(target: "rustdo", "saving tasks failed: {e}");
                self.notify(trf("Couldn't save: {e}", &[("e", &e)]));
            }
        }
    }

    // ------------------------------------------------------------------ backups

    /// Keeps today's automatic backup current: written at startup, on the first change of
    /// each day, and then at most every 5 minutes while you work.
    fn maybe_auto_backup(&mut self, today: NaiveDate) {
        if !self.can_save {
            return;
        }
        let new_day = self.backup_day != Some(today);
        let due = self.backup_pending
            && self.last_backup.is_none_or(|t| t.elapsed() >= StdDuration::from_secs(5 * 60));
        if !(new_day || due) {
            return;
        }
        self.backup_day = Some(today);
        self.last_backup = Some(Instant::now());
        self.backup_pending = false;
        let mut result = self.storage.auto_backup(&self.store, today);
        if notes::AVAILABLE && result.is_ok() {
            let snapshot = notes_ui::lock(&self.notes).notes.clone();
            result = self.storage.auto_backup_notes(&snapshot, &self.store.settings, today);
        }
        if let Err(e) = result {
            if !self.backup_error_shown {
                self.backup_error_shown = true;
                log::warn!(target: "rustdo", "automatic backup failed: {e}");
                self.notify(trf("Automatic backup failed: {e}", &[("e", &e)]));
            }
        }
    }

    fn export_backup(&mut self, ctx: &egui::Context, now: NaiveDateTime) {
        // Desktop: the backup carries the sticky notes too.
        let carried = notes::AVAILABLE.then(|| notes_ui::lock(&self.notes).notes.clone());
        let json = storage::export_json_with_notes(&self.store, carried.as_ref());
        let name = storage::backup_file_name(now.date());
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        {
            let _ = ctx;
            // Start in the folder used last time, else the RustDo folder in Documents.
            let start_dir = self
                .store
                .settings
                .last_export_dir
                .clone()
                .map(std::path::PathBuf::from)
                .filter(|d| d.is_dir())
                .or_else(|| self.storage.folder());
            let mut dialog = rfd::FileDialog::new()
                .set_title(tr("Export RustDo backup"))
                .set_file_name(&name)
                .add_filter(tr("RustDo backup"), &["json"]);
            if let Some(dir) = start_dir {
                dialog = dialog.set_directory(dir);
            }
            let Some(path) = dialog.save_file() else {
                return;
            };
            match std::fs::write(&path, json) {
                Ok(()) => {
                    self.store.settings.last_export_dir = path.parent().map(|d| d.display().to_string());
                    self.notify(trf("Backup saved to {path}", &[("path", &path.display())]));
                }
                Err(e) => {
                    self.notify(trf("Couldn't save the backup: {e}", &[("e", &e)]));
                    return;
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            if let Err(e) = platform::download_text(&name, &json) {
                self.notify(trf("Couldn't export: {e}", &[("e", &e)]));
                return;
            }
            self.notify(trf("Downloaded {name}. Keep it somewhere safe.", &[("name", &name)]));
        }
        #[cfg(target_os = "android")]
        {
            let _ = name;
            platform::copy_text(ctx, json);
            self.notify(tr("Backup copied. Paste it into a note or email to keep it safe."));
        }
        self.store.settings.last_export = Some(now);
        self.dirty = true;
    }

    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    fn choose_backup_folder(&mut self, today: NaiveDate) {
        if let Some(dir) = rfd::FileDialog::new().set_title("Also back up to this folder").pick_folder() {
            self.store.settings.backup_dir = Some(dir.display().to_string());
            self.dirty = true;
            // Write a backup there straight away so the user sees it works.
            self.backup_day = None;
            self.backup_error_shown = false;
            self.persist();
            self.maybe_auto_backup(today);
            if !self.backup_error_shown {
                self.notify(trf("Daily backups will also go to {path}", &[("path", &dir.display())]));
            }
        }
    }

    /// Help: short topics on how RustDo works, with a search box.
    fn help_dialog(&mut self, ctx: &egui::Context) {
        let Some(query) = self.help.as_mut() else { return };
        let mut close = false;
        let mut guide = false;
        let max_h = (ctx.screen_rect().height() - self.insets[1] - self.insets[3] - 190.0).clamp(160.0, 520.0);
        dialog_window(ctx, tr("Help"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 520.0));
            ui.add(egui::TextEdit::singleline(query).hint_text(tr("🔍 Search help")).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            let searching = !query.trim().is_empty();
            let topics: Vec<help::Topic> = help::topics().into_iter().filter(|t| t.matches(query)).collect();
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                if topics.is_empty() {
                    ui.label(RichText::new(tr("Nothing in Help matches that. Try another word.")).weak());
                }
                for t in &topics {
                    // Searching opens the topics it found.
                    egui::CollapsingHeader::new(RichText::new(&t.title).strong())
                        .id_salt(("help", searching, &t.title))
                        .default_open(searching)
                        .show(ui, |ui| {
                            for b in &t.blocks {
                                match b {
                                    help::Block::Text(text) => {
                                        ui.add(egui::Label::new(text.as_str()).wrap());
                                        ui.add_space(2.0);
                                    }
                                    help::Block::Item(text) => {
                                        ui.horizontal_top(|ui| {
                                            ui.label("•");
                                            ui.add(egui::Label::new(text.as_str()).wrap());
                                        });
                                    }
                                    help::Block::SharingGuide => {
                                        ui.add_space(4.0);
                                        if ui.button(tr("How syncing and sharing work")).clicked() {
                                            guide = true;
                                        }
                                    }
                                }
                            }
                            ui.add_space(4.0);
                        });
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(tr("Close")).clicked() {
                    close = true;
                }
                ui.hyperlink_to(tr("Ask on Discord"), update::DISCORD);
            });
        });
        if guide {
            self.help = None;
            self.hub_guide = true;
        } else if close {
            self.help = None;
        }
    }

    /// "What's new": the changelog for the releases since the user last looked.
    /// "How family sharing works": setting up a RustDo Hub and sharing a list, in the app.
    fn hub_guide_dialog(&mut self, ctx: &egui::Context) {
        if !self.hub_guide {
            return;
        }
        let mut close = false;
        let max_h = (ctx.screen_rect().height() - self.insets[1] - self.insets[3] - 170.0).clamp(160.0, 520.0);
        let releases = format!("https://github.com/{}/releases", update::REPO);
        dialog_window(ctx, tr("How syncing and sharing work"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 500.0));
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                let para = |ui: &mut egui::Ui, text: &str| {
                    ui.add(egui::Label::new(text).wrap());
                };
                let step = |ui: &mut egui::Ui, n: &str, title: &str| {
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new(format!("{n}. {title}")).strong().color(accent())).wrap());
                };
                para(ui, tr("RustDo can keep your own devices in sync and share lists with the people you choose. Both work with RustDo sharing, which is free and needs nothing set up, or with a RustDo Hub you run yourself."));

                step(ui, "1", tr("Share a list with family and friends"));
                let how = if is_touch(ui) { tr("Long-press") } else { tr("Right-click") };
                para(ui, &trf("{how} the list in the menu and choose Share list. With RustDo sharing, press Share: you get a code and a link to send to the people you're sharing with. They open the link, or choose Join a shared list in Settings, under Family sharing, and enter the code.", &[("how", &how)]));
                para(ui, tr("A shared list has its own code: they see only that list, never your other lists. The list is encrypted on your devices before it's sent, and the code is the key, so nobody else can read it, not even RustDo."));

                step(ui, "2", tr("Sync your own devices"));
                para(ui, tr("On your first device: Settings, Sync my devices, Turn on sync, and choose \"This is my first device\". RustDo shows a sync key."));
                para(ui, tr("On each other device: Turn on sync, choose \"I already have a sync key\", and enter the key. Your lists, tasks, sticky notes and a few settings (theme, clock, sort order) then stay the same everywhere, within about 30 seconds. Each device keeps its own reminder pop-ups."));

                step(ui, "3", tr("Your own RustDo Hub (optional)"));
                para(ui, tr("Prefer to keep everything at home? Run a RustDo Hub on a PC, NAS or home server that's usually on, and choose \"My own RustDo Hub\" when sharing or turning on sync. One hub is enough for the whole family."));
                ui.label(RichText::new(tr("On Windows")).strong());
                para(ui, tr("Download RustDo-Hub-<version>-windows.exe from the RustDo releases page and run it. It shows the hub's address, e.g. http://192.168.1.20:7979. When Windows Firewall asks, allow it on Private networks."));
                ui.hyperlink_to(tr("RustDo releases"), releases);
                ui.label(RichText::new(tr("With Docker (NAS, Raspberry Pi, Linux)")).strong());
                let cmd = "docker run -d --name rustdo-hub --init --restart unless-stopped -p 7979:7979 -v rustdo-hub-data:/data ghcr.io/metman2013/rustdo-hub:latest";
                ui.add(egui::Label::new(RichText::new(cmd).monospace().small()).wrap());
                if ui.small_button(tr("📋 Copy command")).clicked() {
                    platform::copy_text(ui.ctx(), cmd.to_string());
                }
                para(ui, tr("The hub's address is then the machine's address with port 7979, e.g. http://192.168.1.20:7979."));
                ui.label(RichText::new(tr("On a Synology NAS")).strong());
                para(ui, tr("In Container Manager, create a Project with the RustDo Hub compose file. The full guide has the steps, the firewall setting and how to update it."));
                ui.hyperlink_to(tr("Synology steps"), format!("{}#synology-nas", hub_docs()));
                ui.label(RichText::new(tr("On Linux without Docker")).strong());
                para(ui, tr("Download RustDo-Hub-<version>-linux-x86_64 (or -linux-arm64 for a Raspberry Pi), rustdo-hub.service and install-linux.sh from the releases page into one folder, then run: sudo sh install-linux.sh. The hub then starts with the computer."));

                step(ui, "?", tr("Good to know"));
                for item in [
                    tr("If the same task is changed in two places at the same time, the later change wins. Shared lists show a 👥 icon."),
                    tr("Offline? RustDo keeps working and catches up when it's back online."),
                    tr("Your own hub only answers at home. To use it away from home, use a VPN such as Tailscale, or put the hub behind an HTTPS reverse proxy on your own subdomain (e.g. https://todo.example.com). Don't open port 7979 on your router directly. In the web app, a hub needs an https:// address."),
                    tr("Keep your sync key private, like a password: it's the key to all your tasks and notes."),
                ] {
                    ui.horizontal_top(|ui| {
                        ui.label("•");
                        ui.add(egui::Label::new(item).wrap());
                    });
                }
                ui.add_space(4.0);
                ui.hyperlink_to(tr("Full guide, troubleshooting and reverse proxy setup"), hub_docs());
            });
            ui.add_space(6.0);
            if ui.button(tr("Got it")).clicked() {
                close = true;
            }
        });
        if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.hub_guide = false;
        }
    }

    /// Where to get RustDo on every kind of device.
    /// Google Keep import: what to get from Google Takeout and what comes across, then
    /// "Choose the zip…".
    fn keep_help_dialog(&mut self, ctx: &egui::Context) {
        if !self.keep_help {
            return;
        }
        let mut open = true;
        let mut pick = false;
        let mut close = false;
        dialog_window(ctx, tr("Import from Google Keep"), self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 460.0));
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.7).show(ui, |ui| {
                ui.add(egui::Label::new(tr("RustDo reads the export Google makes of your Keep notes. No sign-in: you download it yourself.")).wrap());
                ui.add_space(6.0);
                ui.label(RichText::new(tr("Get your Keep export")).strong());
                let steps = [
                    tr("1. Open Google Takeout and sign in:"),
                    "",
                    tr("2. Click “Deselect all”, then tick only “Keep”."),
                    tr("3. Click “Next step”. Keep “Export once” and “.zip”, then click “Create export”."),
                    tr("4. Google emails you when it's ready (usually a few minutes). Download the zip."),
                    tr("5. Come back here and choose the zip. There's no need to unzip it."),
                ];
                for step in steps {
                    if step.is_empty() {
                        if ui.link("takeout.google.com").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab("https://takeout.google.com"));
                        }
                        continue;
                    }
                    ui.add(egui::Label::new(step).wrap());
                }
                ui.add_space(8.0);
                ui.label(RichText::new(tr("What comes across")).strong());
                ui.add(
                    egui::Label::new(tr(
                        "Notes and checklists, their colours, pinned notes, labels (as sections) and archived notes. Notes in Keep's trash are skipped. Pictures, drawings, voice notes and reminders aren't brought over.",
                    ))
                    .wrap(),
                );
                ui.add(egui::Label::new(RichText::new(tr("Importing the same export again only adds notes you don't have yet.")).weak()).wrap());
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(tr("Choose the zip…")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                    pick = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        if pick {
            self.keep_help = false;
            self.pick_keep_file(ctx);
        } else if close || !open {
            self.keep_help = false;
        }
    }

    fn get_apps_dialog(&mut self, ctx: &egui::Context) {
        if !self.get_apps {
            return;
        }
        let v = update::CURRENT_VERSION;
        let repo = update::REPO;
        let release = format!("https://github.com/{repo}/releases/tag/v{v}");
        let apk = format!("https://github.com/{repo}/releases/download/v{v}/RustDo-{v}.apk");
        let hub = format!("https://github.com/{repo}/blob/main/docs/hub.md");
        let mut open = true;
        let mut close = false;
        dialog_window(ctx, tr("Get RustDo"), self.insets).open(&mut open).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 460.0));
            ui.label(tr("RustDo is free on all of these. Sync my devices keeps them in step, end-to-end encrypted."));
            ui.add_space(6.0);
            let row = |ui: &mut egui::Ui, name: &str, about: &str, links: &[(String, String)]| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(name).strong().size(16.0));
                    ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
                    ui.horizontal_wrapped(|ui| {
                        for (label, url) in links {
                            if ui.add(egui::Button::new(RichText::new(label.as_str()).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            };
            egui::ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.7).show(ui, |ui| {
                row(
                    ui,
                    "Windows",
                    tr("From the Microsoft Store (updates itself), or as an installer or a portable .exe."),
                    &[
                        (tr("Microsoft Store").to_string(), "https://apps.microsoft.com/detail/9PK0DF0QBWWM".to_string()),
                        (tr("Installer & portable").to_string(), release.clone()),
                    ],
                );
                row(
                    ui,
                    "Android",
                    tr("For phones and tablets: download the APK and open it. Android asks once to allow installing apps from your browser. RustDo is also coming to Google Play: testers needed, join early."),
                    &[
                        (tr("Download the APK").to_string(), apk),
                        (tr("Google Play (early access)").to_string(), PLAY_TESTING.to_string()),
                    ],
                );
                row(ui, "Linux", tr("A .deb (Debian, Ubuntu, Mint), an .rpm (Fedora, openSUSE), or for any distribution an AppImage or a .tar.gz with an install script."), &[(tr("Downloads").to_string(), release.clone())]);
                row(
                    ui,
                    tr("Web app"),
                    tr("Runs in any browser at rustdo.app, also on iPhone, iPad and Chromebook. Install it from the browser's menu: “Install app” or “Add to Home screen”."),
                    &[(tr("Open rustdo.app").to_string(), "https://rustdo.app".to_string())],
                );
                row(
                    ui,
                    "RustDo Hub",
                    tr("Your own small server for sharing lists and syncing your devices: Docker, Synology, Linux, Windows or a Home Assistant app."),
                    &[(tr("How to set it up").to_string(), hub)],
                );
            });
            if ui.button(tr("Close")).clicked() {
                close = true;
            }
        });
        if !open || close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.get_apps = false;
        }
    }

    fn whats_new_dialog(&mut self, ctx: &egui::Context) {
        let Some(releases) = &self.whats_new else { return };
        let mut close = false;
        let max_h = (ctx.screen_rect().height() - self.insets[1] - self.insets[3] - 170.0).clamp(160.0, 460.0);
        let title = match releases.as_slice() {
            [only] => trf("What's new in RustDo {version}", &[("version", &only.version)]),
            _ => tr("What's new in RustDo").to_string(),
        };
        dialog_window(ctx, title, self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 460.0));
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                for (i, r) in releases.iter().enumerate() {
                    if i > 0 {
                        ui.add_space(6.0);
                        ui.separator();
                    }
                    if releases.len() > 1 {
                        ui.label(RichText::new(trf("Version {version}", &[("version", &r.version)])).strong().size(17.0));
                    }
                    if !r.date.is_empty() {
                        ui.label(RichText::new(&r.date).weak().small());
                    }
                    for (section, items) in &r.sections {
                        ui.add_space(4.0);
                        ui.label(RichText::new(section).strong().color(accent()));
                        for item in items {
                            ui.horizontal_top(|ui| {
                                ui.label("•");
                                ui.add(egui::Label::new(item.as_str()).wrap());
                            });
                        }
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button(tr("Got it")).clicked() {
                    close = true;
                }
                ui.hyperlink_to(tr("All releases"), format!("https://github.com/{}/releases", update::REPO));
            });
        });
        if close {
            self.whats_new = None;
            let current = Some(update::CURRENT_VERSION.to_string());
            if self.store.settings.last_seen_version != current {
                self.store.settings.last_seen_version = current;
                self.dirty = true;
            }
        }
    }

    /// "Restore sticky notes?": merges a notes backup into the current notes.
    fn notes_restore_dialog(&mut self, ctx: &egui::Context) {
        let Some((name, found)) = &self.pending_notes_restore else { return };
        let mut confirm = false;
        let mut cancel = false;
        let count = found.notes.len();
        dialog_window(ctx, tr("Restore sticky notes?"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 420.0));
            ui.label(format!("{name}: {}.", plural(count, "{n} sticky note", "{n} sticky notes")));
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    "Your current notes are kept. Notes from the backup are added (hidden: show them \
                     from the Sticky notes page), and a note in both keeps whichever was edited last.",
                )
                .wrap(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(tr("Restore notes")).color(Color32::WHITE)).fill(ACCENT_FILL)).clicked() {
                    confirm = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
        if cancel {
            self.pending_notes_restore = None;
        } else if confirm {
            let (_, found) = self.pending_notes_restore.take().unwrap();
            let (added, updated) = notes_ui::lock(&self.notes).merge_in(&found);
            self.notes_page = true;
            self.notify(match (added, updated) {
                (0, 0) => tr("Nothing to restore: you already have these notes.").to_string(),
                (a, 0) => plural(a, "Restored {n} sticky note.", "Restored {n} sticky notes."),
                (a, u) => trf("Restored {a} sticky notes and updated {u}.", &[("a", &a), ("u", &u)]),
            });
        }
    }

    /// Desktop: saves every sticky note to a file of the user's choosing.
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    fn backup_notes(&mut self, _ctx: &egui::Context, today: NaiveDate) {
        let snapshot = notes_ui::lock(&self.notes).notes.clone();
        if snapshot.notes.is_empty() {
            self.notify(tr("There are no sticky notes to back up yet."));
            return;
        }
        let start_dir = self
            .store
            .settings
            .last_export_dir
            .clone()
            .map(std::path::PathBuf::from)
            .filter(|d| d.is_dir())
            .or_else(|| self.storage.folder());
        let mut dialog = rfd::FileDialog::new()
            .set_title(tr("Back up sticky notes"))
            .set_file_name(notes::backup_file_name(today))
            .add_filter(tr("Sticky notes backup"), &["json"]);
        if let Some(dir) = start_dir {
            dialog = dialog.set_directory(dir);
        }
        let Some(path) = dialog.save_file() else { return };
        match notes::file::save(&path, &snapshot) {
            Ok(()) => {
                self.store.settings.last_export_dir = path.parent().map(|d| d.display().to_string());
                self.dirty = true;
                let n = snapshot.notes.len();
                self.notify(format!("{} {}", plural(n, "{n} sticky note saved to", "{n} sticky notes saved to"), path.display()));
            }
            Err(e) => self.notify(trf("Couldn't save the notes backup: {e}", &[("e", &e)])),
        }
    }

    /// Desktop: choose a sticky notes backup (or a full RustDo backup) to restore notes from.
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    fn pick_notes_restore_file(&mut self, _ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new()
            .set_title(tr("Restore sticky notes"))
            .add_filter(tr("Sticky notes or RustDo backup"), &["json"]);
        if let Some(dir) = self.storage.folder() {
            let backups = dir.join("Backups");
            dialog = dialog.set_directory(if backups.is_dir() { backups } else { dir });
        }
        let Some(path) = dialog.pick_file() else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| notes::parse_backup(&b)) {
            Ok(found) => self.pending_notes_restore = Some((name, found)),
            Err(e) => self.notify(format!("{name}: {e}")),
        }
    }

    /// Web: downloads every sticky note as a file.
    #[cfg(target_arch = "wasm32")]
    fn backup_notes(&mut self, _ctx: &egui::Context, today: NaiveDate) {
        let snapshot = notes_ui::lock(&self.notes).notes.clone();
        if snapshot.notes.is_empty() {
            self.notify(tr("There are no sticky notes to back up yet."));
            return;
        }
        let name = notes::backup_file_name(today);
        let json = serde_json::to_string_pretty(&snapshot).unwrap_or_default();
        match platform::download_text(&name, &json) {
            Ok(()) => self.notify(trf("Downloaded {name}. Keep it somewhere safe.", &[("name", &name)])),
            Err(e) => self.notify(trf("Couldn't download the notes backup: {e}", &[("e", &e)])),
        }
    }

    /// Web: the browser's file picker; a notes backup it returns goes to the restore dialog.
    #[cfg(target_arch = "wasm32")]
    fn pick_notes_restore_file(&mut self, ctx: &egui::Context) {
        self.pick_import_file(ctx);
    }

    /// Android: copies every sticky note to the clipboard (paste it somewhere safe; paste it
    /// back with "Restore from pasted backup").
    #[cfg(target_os = "android")]
    fn backup_notes(&mut self, ctx: &egui::Context, _today: NaiveDate) {
        let snapshot = notes_ui::lock(&self.notes).notes.clone();
        if snapshot.notes.is_empty() {
            self.notify(tr("There are no sticky notes to back up yet."));
            return;
        }
        platform::copy_text(ctx, serde_json::to_string_pretty(&snapshot).unwrap_or_default());
        let n = snapshot.notes.len();
        self.notify(format!(
            "{} {}",
            plural(n, "{n} sticky note copied.", "{n} sticky notes copied."),
            tr("Paste them into a note or email to keep them safe.")
        ));
    }

    /// Android: paste a notes backup (or a full backup) into the restore box.
    #[cfg(target_os = "android")]
    fn pick_notes_restore_file(&mut self, _ctx: &egui::Context) {
        self.paste_restore = Some(String::new());
    }

    fn restore_dialog(&mut self, ctx: &egui::Context) {
        // Android: paste a backup that was exported to the clipboard.
        if let Some(text) = &mut self.paste_restore {
            let mut restore = false;
            let mut cancel = false;
            dialog_window(ctx, tr("Restore from a backup"), self.insets)
                .show(ctx, |ui| {
                    ui.set_max_width(dialog_width(ui, 420.0));
                    ui.label(tr("Paste the backup text you saved earlier:"));
                    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        let r = ui.add(egui::TextEdit::multiline(text).desired_rows(6).desired_width(f32::INFINITY));
                        crate::textmenu::text_menu(&r, text);
                    });
                    ui.horizontal(|ui| {
                        if ui.button(tr("Continue")).clicked() {
                            restore = true;
                        }
                        if ui.button(tr("Cancel")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if restore {
                let text = self.paste_restore.take().unwrap_or_default();
                match storage::parse_backup(text.as_bytes()) {
                    Ok(store) => {
                        let carried = notes::parse_backup(text.as_bytes()).ok().filter(|_| notes::AVAILABLE);
                        self.pending_restore = Some((tr("pasted backup").into(), store, carried));
                    }
                    // A sticky notes backup: merged in, after confirmation.
                    Err(_) if notes::AVAILABLE && notes::parse_backup(text.as_bytes()).is_ok() => {
                        if let Ok(found) = notes::parse_backup(text.as_bytes()) {
                            self.pending_notes_restore = Some((tr("pasted notes").into(), found));
                        }
                    }
                    Err(e) => self.notify(e),
                }
            } else if cancel {
                self.paste_restore = None;
            }
        }

        self.notes_restore_dialog(ctx);
        let Some((name, backup, carried)) = &self.pending_restore else { return };
        let note_count = carried.as_ref().map_or(0, |n| n.notes.len());
        let mut confirm = false;
        let mut cancel = false;
        let open = backup.tasks.iter().filter(|t| !t.done).count();
        let newest = backup.tasks.iter().map(|t| t.created).max();
        dialog_window(ctx, tr("Restore backup?"), self.insets)
            .show(ctx, |ui| {
                ui.set_max_width(dialog_width(ui, 420.0));
                let notes_part = match note_count {
                    0 => String::new(),
                    1 => tr(", 1 sticky note").to_string(),
                    n => trf(", {n} sticky notes", &[("n", &n)]),
                };
                ui.label(trf(
                    "{name}: {lists} lists, {tasks} tasks ({open} open){notes}.",
                    &[("name", &name), ("lists", &backup.lists.len()), ("tasks", &backup.tasks.len()), ("open", &open), ("notes", &notes_part)],
                ));
                if let Some(newest) = newest {
                    ui.label(RichText::new(trf("Newest task created {date}.", &[("date", &i18n::date_medium(newest.date()))])).weak());
                }
                ui.add_space(4.0);
                let what = if note_count > 0 {
                    "This replaces all your current tasks, lists and sticky notes with the backup. \
                     Your current tasks and notes are saved first, so this can be undone."
                } else {
                    "This replaces all your current tasks and lists with the backup. \
                     Your current tasks are saved first, so this can be undone."
                };
                ui.add(egui::Label::new(what).wrap());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(tr("Replace my tasks")).color(Color32::WHITE)).fill(DANGER_FILL))
                        .clicked()
                    {
                        confirm = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            self.pending_restore = None;
        } else if confirm {
            let (name, mut backup, carried) = self.pending_restore.take().unwrap();
            if self.can_save {
                if let Err(e) = self.storage.snapshot(&self.store, "before-restore") {
                    self.notify(trf("Restore cancelled: couldn't save your current tasks first ({e}).", &[("e", &e)]));
                    return;
                }
            }
            // Sticky notes first: if their safety copy fails, nothing has changed yet.
            if let Some(restored) = carried {
                let safety = self.storage.backup_dirs(&self.store.settings).into_iter().next();
                let replaced = notes_ui::lock(&self.notes).replace_all(restored, safety.as_deref());
                if let Err(e) = replaced {
                    self.notify(trf("Restore cancelled: {e}.", &[("e", &e)]));
                    return;
                }
            }
            // Keep this device's preferences (theme, update checks, backup folder).
            backup.settings = self.store.settings.clone();
            self.store = backup;
            self.selected = None;
            self.alerts.clear();
            self.view = View::MyDay;
            self.notes_page = false;
            self.search.clear();
            self.dirty = true;
            self.notify(trf("Restored from {name}.", &[("name", &name)]));
        }
    }

    /// Web only: browsers may clear stored data, so nudge towards a manual export.
    fn export_nag(&mut self, ui: &mut egui::Ui, now: NaiveDateTime) {
        if !cfg!(target_arch = "wasm32") || self.export_nag_dismissed || self.store.tasks.len() < 5 {
            return;
        }
        let stale = self.store.settings.last_export.is_none_or(|t| now - t > Duration::days(30));
        if !stale {
            return;
        }
        let mut export = false;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Your tasks are stored in this browser only. Keep a backup in case browser data is cleared."));
                if ui.button(tr("Export backup")).clicked() {
                    export = true;
                }
                if ui.button(tr("Not now")).clicked() {
                    self.export_nag_dismissed = true;
                }
            });
        });
        ui.add_space(6.0);
        if export {
            let ctx = ui.ctx().clone();
            self.export_backup(&ctx, now);
        }
    }

    /// Moves a task to another list (its menu, or dropped on a list in the sidebar), with
    /// Undo.
    fn move_to_list(&mut self, id: Uuid, list: Uuid) {
        let Some((was, position)) = self.store.move_to_list(id, list) else { return };
        let title = self.store.task(id).map(|t| t.title.clone()).unwrap_or_default();
        let name = self.store.list_name(list).to_string();
        self.toast = Some(Toast {
            text: trf("Moved “{title}” to {list}", &[("title", &title), ("list", &name)]),
            undo: Some(UndoOp::MovedList(id, was, position)),
            at: Instant::now(),
        });
        self.dirty = true;
    }

    fn delete_task(&mut self, id: Uuid) {
        if let Some((idx, task)) = self.store.remove_task(id) {
            if self.selected == Some(id) {
                self.selected = None;
            }
            self.alerts.retain(|a| *a != id);
            self.store.keep_count(&task, false, Local::now().date_naive());
            self.toast = Some(Toast {
                text: trf("Deleted “{title}”", &[("title", &task.title)]),
                undo: Some(UndoOp::Deleted(idx, Box::new(task))),
                at: Instant::now(),
            });
            self.dirty = true;
        }
    }

    fn apply(&mut self, action: Action, now: NaiveDateTime) {
        match action {
            Action::ToggleDone(id) => {
                if let Some(done) = self.store.task(id).map(|t| !t.done) {
                    if self.store.set_done(id, done, now).is_some() {
                        self.notify(tr("Nice! The next occurrence has been scheduled."));
                    }
                    self.dirty = true;
                }
            }
            Action::ToggleImportant(id) => {
                if let Some(t) = self.store.task_mut(id) {
                    t.important = !t.important;
                    self.dirty = true;
                }
            }
            Action::ToggleMyDay(id) => {
                let today = now.date();
                if let Some(t) = self.store.task_mut(id) {
                    t.my_day = if t.in_my_day(today) { None } else { Some(today) };
                    self.dirty = true;
                }
            }
            Action::Select(id) => {
                // Settings give the right-hand pane back to the task.
                let reopen = self.show_settings && self.selected == Some(id);
                self.selected = if self.selected == Some(id) && !reopen { None } else { Some(id) };
                self.show_settings = false;
                self.new_step.clear();
            }
            Action::Delete(id) => self.delete_task(id),
            Action::ToNote(id) => self.task_to_note(id),
            Action::SwipeDone(id) => self.complete_with_undo(id),
            Action::MoveTask(shown, id, to) => {
                self.dirty |= self.store.move_task(&shown, id, to);
            }
            Action::MoveToList(id, list) => self.move_to_list(id, list),
            Action::MoveToDay(id, day) => self.dirty |= self.store.move_to_day(id, day, now),
            Action::ClearBasket(list) => {
                if let Some(cleared) = self.store.clear_basket(list, now) {
                    self.selected = self.selected.filter(|id| self.store.task(*id).is_some());
                    self.toast = Some(Toast { text: tr("Basket emptied.").into(), undo: Some(UndoOp::Cleared(cleared)), at: Instant::now() });
                    self.dirty = true;
                }
            }
            Action::BuyAgain(list, name, quantity) => {
                // (By name and quantity apart: a name like "7 Up" has a number too.)
                if let Some(t) = self.store.add_named(list, &name, quantity, now).and_then(|id| self.store.task_mut(id)) {
                    t.title = name;
                    self.dirty = true;
                }
            }
            Action::ForgetBought(list, name) => {
                self.store.forget_bought(list, &name);
                self.dirty = true;
            }
            Action::MoveAisle(id, aisle) => {
                if let Some((list, title)) = self.store.task(id).map(|t| (t.list_id, t.title.clone())) {
                    if let Some(l) = self.store.lists.iter_mut().find(|l| l.id == list) {
                        l.move_to_aisle(&title, aisle);
                        self.dirty = true;
                    }
                }
            }
            Action::ToggleExpand(id) => {
                if !self.expanded.remove(&id) {
                    self.expanded.insert(id);
                } else if self.last_added.is_some_and(|(last, _)| last == id) {
                    self.last_added = None;
                }
            }
            Action::ToggleStep(task, step) => {
                let done = self.store.task(task).and_then(|t| t.steps.iter().find(|s| s.id == step)).is_some_and(|s| s.done);
                self.dirty |= self.store.set_step_done(task, step, !done, now);
            }
            Action::WhoToggle(task, who) => {
                if let Some(t) = self.store.task_mut(task) {
                    t.toggle_assignee(&who);
                    self.dirty = true;
                }
            }
            Action::WhoAnyone(task) => {
                if let Some(t) = self.store.task_mut(task) {
                    t.set_assignees::<&str>(&[]);
                    self.dirty = true;
                }
            }
            Action::StepWho(task, step, who) => {
                if let Some(s) = self.store.task_mut(task).and_then(|t| t.steps.iter_mut().find(|s| s.id == step)) {
                    s.set_assignees(&who.into_iter().collect::<Vec<_>>());
                    self.dirty = true;
                }
            }
            Action::StepWhoToggle(task, step, who) => {
                if let Some(s) = self.store.task_mut(task).and_then(|t| t.steps.iter_mut().find(|s| s.id == step)) {
                    s.toggle_assignee(&who);
                    self.dirty = true;
                }
            }
            Action::StepTurns(task, step, on) => {
                if let Some(s) = self.store.task_mut(task).and_then(|t| t.steps.iter_mut().find(|s| s.id == step)) {
                    s.stays = !on;
                    self.dirty = true;
                }
            }
            Action::AddStep(task, title) => {
                if let Some(t) = self.store.task_mut(task) {
                    t.steps.push(Step::new(title.trim()));
                    self.expanded.insert(task);
                    self.dirty = true;
                }
            }
            Action::RenameStep(task, step, title) => {
                if let Some(s) = self.store.task_mut(task).and_then(|t| t.steps.iter_mut().find(|s| s.id == step)) {
                    s.title = title.trim().to_string();
                    self.dirty = true;
                }
            }
            Action::MoveStep(task, step, to) => {
                if let Some(t) = self.store.task_mut(task) {
                    self.dirty |= t.move_step(step, to);
                }
            }
            Action::DeleteStep(task, step) => {
                if let Some(t) = self.store.task_mut(task) {
                    t.steps.retain(|s| s.id != step);
                    self.dirty = true;
                }
            }
        }
    }

    /// Back on a phone: closes what's on top, one step at a time; at the menu, leaves the app.
    fn phone_back(&mut self, ctx: &egui::Context) {
        // A dialog first.
        #[cfg(target_os = "android")]
        if self.photo_picker.take().is_some() {
            return;
        }
        if self.whats_new.is_some() {
            self.whats_new = None;
            let current = Some(update::CURRENT_VERSION.to_string());
            if self.store.settings.last_seen_version != current {
                self.store.settings.last_seen_version = current;
                self.dirty = true;
            }
            return;
        }
        if let Some(d) = self.ms_import.take() {
            if let Some(s) = &d.session {
                s.cancel();
            }
            return;
        }
        if self.account_dialog.as_ref().is_some_and(|d| !d.busy) {
            self.account_dialog = None;
            return;
        }
        if self.hub_guide {
            self.hub_guide = false;
            return;
        }
        if self.help.take().is_some() {
            return;
        }
        if self.share_dialog.as_ref().is_some_and(|d| !d.busy) {
            self.share_dialog = None;
            return;
        }
        if self.pending_import.take().is_some()
            || self.pending_restore.take().is_some()
            || self.pending_notes_restore.take().is_some()
            || self.paste_restore.take().is_some()
            || self.confirm_delete_list.take().is_some()
            || self.templates_dialog.take().is_some()
            || self.fair_dialog.take().is_some()
            || self.name_prompt.take().is_some()
            || self.renaming_list.take().is_some()
        {
            return;
        }
        // Then the on-screen keyboard.
        if ctx.wants_keyboard_input() {
            ctx.memory_mut(|m| m.stop_text_input());
            return;
        }
        // Then one screen back.
        if self.show_list.is_some() {
            self.show_list = None;
        } else if self.show_settings {
            self.show_settings = false;
        } else if !self.search.is_empty() {
            self.search.clear();
        } else if self.notes_page && !self.show_nav && notes_ui::clear_search(ctx) {
        } else if self.selected.is_some() {
            self.selected = None;
        } else if self.show_nav {
            // The menu slides over the list: back closes it.
            self.show_nav = false;
        } else if self.notes_page {
            self.notes_page = false;
            self.view = View::MyDay;
        } else if self.view != View::MyDay {
            self.view = View::MyDay;
        } else {
            platform::leave_app();
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (new, find, esc, del, help) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, Key::N),
                i.consume_key(Modifiers::COMMAND, Key::F),
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::Delete),
                i.consume_key(Modifiers::NONE, Key::F1),
            )
        });
        if help {
            self.help = Some(String::new());
        }
        if new {
            self.search.clear();
            if self.view == View::Completed {
                self.view = View::MyDay;
                self.notes_page = false;
            }
            self.focus_add = true;
        }
        if find {
            // On the Sticky notes page, its own search box; elsewhere, the sidebar's.
            if self.notes_page && self.search.trim().is_empty() {
                notes_ui::focus_search(ctx);
            } else {
                self.focus_search = true;
            }
        }
        if esc {
            if self.show_list.is_some() {
                self.show_list = None;
            } else if !self.search.is_empty() {
                self.search.clear();
            } else if self.notes_page && notes_ui::clear_search(ctx) {
            } else {
                self.selected = None;
            }
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        if del && !typing {
            if let Some(id) = self.selected {
                self.delete_task(id);
            }
        }
    }

    // ------------------------------------------------------------------ sidebar

    /// The list picker: a left side panel on wide screens, the whole screen on phones.
    fn sidebar(&mut self, ctx: &egui::Context, today: NaiveDate, narrow: bool) {
        let side = self.side_frame(ctx);
        // Wide but short screens (a tablet in landscape): everything doesn't fit with the
        // footer pinned to the bottom, so the whole sidebar scrolls as one, like on a phone.
        let flow = narrow || {
            let touch = ctx.data(|d| d.get_temp::<bool>(Id::new(TOUCH_ID))).unwrap_or(false);
            let row = if touch { 48.0 } else { 30.0 } + 4.0;
            let rows = 5.0 + self.store.lists.len().min(4) as f32 + if notes::AVAILABLE { 2.0 } else { 0.0 };
            let needed = 120.0 + rows * row + if touch { 140.0 } else { 86.0 } + SIDEBAR_FOOTER_H;
            // Not counting the on-screen keyboard: the layout mustn't change when it opens
            // (that would make the selected "+ New list" field a new widget and close it).
            let screen_h = ctx.screen_rect().height();
            let bottom = if self.insets[3] > screen_h * 0.2 { 0.0 } else { self.insets[3] };
            screen_h - self.insets[1] - bottom < needed
        };
        let mut body = |ui: &mut egui::Ui| {
                ui.add_space(10.0);
                let touch = is_touch(ui);
                ui.horizontal(|ui| {
                    if narrow && back_button(ui, "").tip(tr("Back")).clicked() {
                        self.show_nav = false;
                    }
                    let _ = touch;
                    // Very big text on a phone: the buttons need the room.
                    if ui.available_width() >= 220.0 {
                        ui.label(RichText::new(tr("✔ RustDo")).size(20.0).strong().color(accent()));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme = self.store.settings.theme;
                        let (icon, next, tip) = match theme {
                            ThemeChoice::System => ("🖥", ThemeChoice::Light, tr("Theme: system")),
                            ThemeChoice::Light => ("☀", ThemeChoice::Dark, tr("Theme: light")),
                            ThemeChoice::Dark => ("🌙", ThemeChoice::System, tr("Theme: dark")),
                        };
                        self.settings_button(ui, narrow);
                        if ui.add(egui::Button::new("❓").selected(self.help.is_some())).tip(tr("How RustDo works (F1)")).clicked() {
                            self.help = if self.help.is_some() { None } else { Some(String::new()) };
                        }
                        if ui.button(icon).tip(tip).clicked() {
                            self.store.settings.theme = next;
                            apply_theme(ui.ctx(), next);
                            self.dirty = true;
                        }
                    });
                });
                ui.add_space(6.0);

                let min = field_height(ui);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text(if touch { tr("🔍 Search") } else { tr("🔍 Search  (Ctrl+F)") })
                        .min_size(min)
                        .vertical_align(Align::Center)
                        .desired_width(f32::INFINITY),
                )
                .on_hover_text(tr("Searches tasks, their steps and notes, and sticky notes"));
                crate::textmenu::text_menu(&r, &mut self.search);
                if self.focus_search {
                    r.request_focus();
                    self.focus_search = false;
                }
                // On a phone, pressing Enter in the search box shows the results.
                if narrow && r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.search.trim().is_empty() {
                    self.show_nav = false;
                }
                ui.add_space(6.0);

                let searching = !self.search.trim().is_empty();
                let smart = [
                    (View::MyDay, "☀", tr("My Day")),
                    (View::Important, "★", tr("Important")),
                    (View::Planned, "📅", tr("Planned")),
                    (View::Week, "📆", tr("Week")),
                    (View::All, ALL_ICON, tr("All")),
                    (View::Completed, "✔", tr("Completed")),
                ];
                for (view, icon, name) in smart {
                    let count = if view == View::Completed {
                        0
                    } else {
                        self.store.open_count(view, today)
                    };
                    let selected = self.view == view && !searching;
                    if nav_row(ui, selected && !self.notes_page, icon, name, count).clicked() {
                        self.view = view;
                        self.notes_page = false;
                        self.search.clear();
                        self.show_nav = false;
                    }
                }
                ui.separator();

                let lists: Vec<(Uuid, String)> =
                    self.store.lists.iter().map(|l| (l.id, l.name.clone())).collect();
                // Room below the lists for "+ New list" (and Import), sized for the layout.
                let reserved = match (CAN_IMPORT, touch) {
                    (true, true) => 140.0,
                    (false, true) => 80.0,
                    (true, false) => 86.0,
                    (false, false) => 52.0,
                } + if notes::AVAILABLE { NOTES_SECTION_H } else { 0.0 }
                    + SIDEBAR_FOOTER_H;
                // Phone layout (and short screens): the whole sidebar scrolls as one page, so
                // show every list.
                let max_h = if flow { f32::INFINITY } else { (ui.available_height() - reserved).max(60.0) };
                egui::ScrollArea::vertical()
                    .max_height(max_h)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let list_count = lists.len();
                        let mut rows: Vec<(Uuid, egui::Rect)> = Vec::new();
                        for (index, (id, name)) in lists.into_iter().enumerate() {
                            let is_default = id == self.store.default_list;
                            if self.renaming_list.as_ref().is_some_and(|(rid, _)| *rid == id) {
                                let (_, buf) = self.renaming_list.as_mut().unwrap();
                                let r = ui.add(
                                    egui::TextEdit::singleline(buf).desired_width(f32::INFINITY),
                                );
                                crate::textmenu::text_menu(&r, buf);
                                if self.rename_focus {
                                    r.request_focus();
                                    self.rename_focus = false;
                                }
                                if r.lost_focus() {
                                    let (rid, buf) = self.renaming_list.take().unwrap();
                                    self.dirty |= self.store.rename_list(rid, &buf);
                                }
                                continue;
                            }
                            let count = self.store.open_count(View::List(id), today);
                            let shared = self.store.shares.iter().any(|s| s.list_id == id);
                            let icon = self.list_icon(id);
                            let selected = self.view == View::List(id) && !searching && !self.notes_page;
                            let r = nav_row(ui, selected, icon, &name, count);
                            rows.push((id, r.rect));
                            // A task being dragged (desktop): drop it on a list to move it there.
                            let task_drag = Id::new(("task_drag", self.view));
                            if let Some(task) = ui.ctx().data(|d| d.get_temp::<Uuid>(task_drag)) {
                                let (pos, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
                                if pos.is_some_and(|p| r.rect.contains(p)) && self.store.task(task).is_some_and(|t| t.list_id != id) {
                                    ui.painter().rect_stroke(r.rect, 6.0, Stroke::new(2.0_f32, accent()), egui::StrokeKind::Inside);
                                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                                    if released {
                                        ui.ctx().data_mut(|d| d.remove::<Uuid>(task_drag));
                                        self.move_to_list(task, id);
                                    }
                                }
                            }
                            // Desktop: drag a list to move it. Touch: dragging the row scrolls,
                            // so a ≡ handle (left of the count) moves it instead.
                            if !is_touch(ui) && r.drag_started() {
                                self.list_drag = Some(id);
                            }
                            if is_touch(ui) && list_count > 1 {
                                let h = Rect::from_center_size(Pos2::new(r.rect.right() - 62.0, r.rect.center().y), Vec2::new(40.0, r.rect.height()));
                                let handle = ui.interact(h, Id::new(("list_handle", id)), Sense::drag());
                                let color = if handle.dragged() { accent() } else { ui.visuals().weak_text_color() };
                                for dy in [-5.0, 0.0, 5.0] {
                                    ui.painter().hline((h.center().x - 8.0)..=(h.center().x + 8.0), h.center().y + dy, Stroke::new(2.0_f32, color));
                                }
                                if handle.drag_started() {
                                    self.list_drag = Some(id);
                                }
                            }
                            if r.clicked() {
                                self.view = View::List(id);
                                self.notes_page = false;
                                self.search.clear();
                                self.show_nav = false;
                            }
                            if r.double_clicked() {
                                self.renaming_list = Some((id, name.clone()));
                                self.rename_focus = true;
                            }
                            r.context_menu(|ui| {
                                if ui.button(tr("✏  Rename list")).clicked() {
                                    self.renaming_list = Some((id, name.clone()));
                                    self.rename_focus = true;
                                    ui.close_menu();
                                }
                                if sync::SUPPORTED {
                                    let label = if shared { tr("👥  Sharing…") } else { tr("👥  Share list…") };
                                    if ui.button(label).clicked() {
                                        self.open_share_dialog(Some(id));
                                        ui.close_menu();
                                    }
                                    let in_household = self.household_pending.contains(&id) || self.store.shares.iter().any(|s| s.list_id == id && s.household);
                                    if self.store.household.is_some() && !in_household && ui.button(tr("🏠  Share with household")).clicked() {
                                        self.household_add(id);
                                        ui.close_menu();
                                    }
                                }
                                if ui.button(tr("🖼  Background…")).clicked() {
                                    self.bg_dialog = Some(id);
                                    ui.close_menu();
                                }
                                let chores = self.store.is_chores(id);
                                let label = if chores { tr("Stop using as chores list") } else { tr("Use as chores list") };
                                let label = format!("{}  {label}", chores_icon());
                                let tip = tr("Chores say who does them and when they were last done, and can take turns between you.");
                                if ui.button(label).on_hover_text(tip).clicked() {
                                    if !chores && self.store.settings.my_name.trim().is_empty() {
                                        self.name_prompt = Some((String::new(), Some(id)));
                                    } else {
                                        self.set_chores(id, !chores);
                                    }
                                    ui.close_menu();
                                }
                                let shopping = self.store.is_shopping(id);
                                let label = if shopping { tr("Stop using as shopping list") } else { tr("Use as shopping list") };
                                let label = format!("{}  {label}", shopping_ui::icon());
                                let tip = tr("Items by aisle with how much of each, ticked into the basket and remembered to buy again.");
                                if ui.button(label).on_hover_text(tip).clicked() {
                                    self.set_shopping(id, !shopping);
                                    ui.close_menu();
                                }
                                if ui.button(tr("📋  Save as template")).on_hover_text(tr("Start new lists from it with 📋 next to + New list.")).clicked() {
                                    self.save_template(id);
                                    ui.close_menu();
                                }
                                if ui.button(tr("📄  Show list")).clicked() {
                                    self.show_list = Some(View::List(id));
                                    self.show_nav = false;
                                    ui.close_menu();
                                }
                                if notes::AVAILABLE {
                                    let label = if self.list_card_showing(id) { tr("📌  Unpin list") } else { tr("📌  Pin list") };
                                    if ui.button(label).clicked() {
                                        self.toggle_pin(id);
                                        ui.close_menu();
                                    }
                                }
                                if index > 0 && ui.button(tr("⬆  Move up")).clicked() {
                                    self.dirty |= self.store.move_list(id, index - 1);
                                    ui.close_menu();
                                }
                                if index + 1 < list_count && ui.button(tr("⬇  Move down")).clicked() {
                                    self.dirty |= self.store.move_list(id, index + 1);
                                    ui.close_menu();
                                }
                                if !is_default && ui.button(tr("🗑  Delete list")).clicked() {
                                    self.confirm_delete_list = Some(id);
                                    ui.close_menu();
                                }
                            });
                        }
                        // A list being dragged: show where it will go, move it on release.
                        if let Some(dragged) = self.list_drag {
                            let (pointer, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
                            if let Some(pos) = pointer {
                                let others: Vec<&(Uuid, egui::Rect)> = rows.iter().filter(|(id, _)| *id != dragged).collect();
                                let to = others.iter().filter(|(_, r)| r.center().y < pos.y).count();
                                let y = match others.get(to) {
                                    Some((_, r)) => r.top(),
                                    None => others.last().map_or(pos.y, |(_, r)| r.bottom()),
                                };
                                let x = ui.min_rect().x_range();
                                ui.painter().hline(x, y, Stroke::new(2.0_f32, accent()));
                                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                                if released {
                                    self.dirty |= self.store.move_list(dragged, to);
                                    self.list_drag = None;
                                }
                            } else if released {
                                self.list_drag = None;
                            }
                        }
                    });

                ui.separator();
                let min = field_height(ui);
                let r = ui
                    .with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
                        // Lists can also start from a template.
                        let size = Vec2::splat(min.y.max(24.0));
                        let b = ui.add_sized(size, egui::Button::new("📋")).on_hover_text(tr("New list from a template"));
                        b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr("New list from a template")));
                        if b.clicked() {
                            self.templates_dialog = Some(None);
                            self.show_nav = false;
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_list)
                                .hint_text(tr("+ New list"))
                                .min_size(Vec2::new(min.x, size.y))
                                .vertical_align(Align::Center)
                                .desired_width(f32::INFINITY),
                        )
                    })
                    .inner;
                crate::textmenu::text_menu(&r, &mut self.new_list);
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    if let Some(id) = self.store.add_list(&self.new_list) {
                        self.list_created(id);
                        self.new_list.clear();
                        self.view = View::List(id);
                        self.notes_page = false;
                        self.search.clear();
                        self.show_nav = false;
                        self.focus_add = !platform::IS_MOBILE_OR_WEB;
                        self.dirty = true;
                    }
                }
                ui.add_space(2.0);
                if CAN_IMPORT
                    && ui
                        .add_sized([ui.available_width(), 26.0], egui::Button::new(tr("⬇  Import from Microsoft To Do…")))
                        .on_hover_text(tr("Sign in with Microsoft to bring over your lists, or import an export file."))
                        .clicked()
                {
                    self.ms_import = Some(MsImportDialog::default());
                    self.show_nav = false;
                }

                // Sticky notes: their own section, apart from the to-do lists.
                if notes::AVAILABLE {
                    ui.add_space(4.0);
                    ui.separator();
                    let (heading, tip) = if cfg!(target_os = "android") {
                        (tr("STICKY NOTES"), tr("Sticky notes, kept on this phone"))
                    } else if notes::WALL {
                        (tr("STICKY NOTES"), tr("A wall of sticky notes, kept in this browser"))
                    } else {
                        (tr("STICKY NOTES"), tr("A wall of sticky notes, kept on this computer"))
                    };
                    ui.label(RichText::new(heading).small().weak());
                    // The notes on the wall (not archived).
                    let shown = notes_ui::lock(&self.notes).notes.notes.iter().filter(|n| !n.archived).count();
                    if nav_row(ui, self.notes_page, "📝", tr("Sticky notes"), shown)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        self.notes_page = true;
                        self.search.clear();
                        self.show_nav = false;
                    }
                }

                // Footer: version, What's new and Privacy, then the Discord and GitHub Issues
                // buttons. Wide screens pin it to the bottom of the sidebar (laid out from the
                // bottom up, so the order is reversed there); on a phone it ends the page.
                let footer = |ui: &mut egui::Ui, whats_new: &mut Option<Vec<changelog::Release>>, help: &mut Option<String>, up: bool| {
                    if up {
                        issues_button(ui);
                        ui.add_space(4.0);
                        discord_button(ui);
                        ui.add_space(2.0);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("RustDo {}", update::CURRENT_VERSION)).small().weak());
                        if ui.add(egui::Label::new(RichText::new(tr("What's new")).small().color(accent())).sense(Sense::click()))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            *whats_new = Some(changelog::releases());
                        }
                        if ui.add(egui::Label::new(RichText::new(tr("Help")).small().color(accent())).sense(Sense::click()))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(tr("How RustDo works (F1)"))
                            .clicked()
                        {
                            *help = Some(String::new());
                        }
                        ui.hyperlink_to(RichText::new(tr("Privacy")).small(), update::PRIVACY)
                            .on_hover_text(tr("What RustDo keeps, what sharing and sync send, and how to delete it"));
                    });
                    if !up {
                        ui.add_space(2.0);
                        discord_button(ui);
                        ui.add_space(4.0);
                        issues_button(ui);
                    }
                };
                if flow {
                    ui.add_space(8.0);
                    ui.separator();
                    footer(ui, &mut self.whats_new, &mut self.help, false);
                    ui.add_space(8.0);
                } else {
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        ui.add_space(4.0);
                        footer(ui, &mut self.whats_new, &mut self.help, true);
                        ui.separator();
                    });
                }
        };
        if narrow {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("lists_page")
                    .auto_shrink([false; 2])
                    .show(ui, body);
            });
        } else {
            egui::SidePanel::left("sidebar")
                .frame(side)
                .resizable(true)
                .default_width(250.0)
                .width_range(200.0..=400.0)
                .show(ctx, |ui| {
                    if flow {
                        egui::ScrollArea::vertical().id_salt("sidebar_page").auto_shrink([false; 2]).show(ui, |ui| body(ui));
                    } else {
                        body(ui);
                    }
                });
        }
    }

    /// A sticky note becomes a task in the default list: its first line the title, a
    /// checklist's items the subtasks (ticks kept), other text the task's note. The note
    /// goes away.
    /// "Task or list": a task or a new list made from a sticky note, which goes away
    /// (Turn into…) or stays (Copy as…).
    fn note_convert(&mut self, id: Uuid, to: notes_ui::Convert, keep: bool) {
        match to {
            notes_ui::Convert::Task => self.note_to_task(id, keep),
            notes_ui::Convert::List => self.note_to_list(id, keep),
        }
    }

    /// A new list from a note: named after its heading or first line, a task for each
    /// checklist item (ticks kept) or other line.
    fn note_to_list(&mut self, id: Uuid, keep: bool) {
        let Some(note) = notes_ui::lock(&self.notes).notes.get(id).cloned() else { return };
        let now = Local::now().naive_local();
        let (name, items) = note.as_list();
        let Some(list) = self.store.add_list(&name) else { return };
        self.list_created(list);
        // New tasks go to the top: add the last one first, so the list reads like the note.
        for item in items.into_iter().rev() {
            if let Some(task) = self.store.add_task(&item.text, View::List(list), now) {
                if item.done {
                    self.store.set_done(task, true, now);
                }
            }
        }
        if !keep {
            notes_ui::lock(&self.notes).delete(id);
        }
        self.dirty = true;
        self.view = View::List(list);
        self.notes_page = false;
        let count = self.store.tasks.iter().filter(|t| t.list_id == list).count();
        self.notify(trf("Made the list “{list}” ({count} tasks).", &[("list", &name), ("count", &count.to_string())]));
    }

    fn note_to_task(&mut self, id: Uuid, keep: bool) {
        let Some(note) = notes_ui::lock(&self.notes).notes.get(id).cloned() else { return };
        let now = Local::now().naive_local();
        let title = note.title().to_string();
        let list = self.store.default_list;
        let Some(task_id) = self.store.add_task(&title, View::List(list), now) else { return };
        if let Some(t) = self.store.task_mut(task_id) {
            if note.is_checklist() {
                t.steps = note
                    .items()
                    .into_iter()
                    .filter(|i| !i.text.trim().is_empty())
                    .map(|i| {
                        let mut step = Step::new(i.text.trim());
                        step.done = i.done;
                        step
                    })
                    .collect();
            } else {
                // Everything after the first line (which is the title).
                let mut lines = note.text.lines().skip_while(|l| l.trim().is_empty());
                lines.next();
                t.notes = lines.collect::<Vec<_>>().join("\n").trim().to_string();
            }
        }
        if keep {
            self.dirty = true;
            self.notify(trf("Copied “{title}” as a task in “{list}”.", &[("title", &title), ("list", &self.store.list_name(list))]));
            return;
        }
        notes_ui::lock(&self.notes).delete(id);
        self.dirty = true;
        self.notify(trf("“{title}” is now a task in “{list}”.", &[("title", &title), ("list", &self.store.list_name(list))]));
    }

    /// A task becomes a sticky note: its title the first line, subtasks a checklist below
    /// it (ticks kept), the task's note after. The task goes away.
    fn task_to_note(&mut self, id: Uuid) {
        let Some(task) = self.store.task(id).cloned() else { return };
        let mut lines = vec![task.title.clone()];
        for st in &task.steps {
            lines.push(format!("{}{}", if st.done { notes::CHECKED } else { notes::UNCHECKED }, st.title));
        }
        if !task.notes.trim().is_empty() {
            if !task.steps.is_empty() {
                lines.push(String::new());
            }
            lines.push(task.notes.trim().to_string());
        }
        {
            let mut s = notes_ui::lock(&self.notes);
            let note = s.new_note(None);
            if let Some(n) = s.notes.get_mut(note) {
                n.text = lines.join("\n");
            }
            s.changed();
        }
        self.delete_task(id);
        self.notify(trf("“{title}” is now a sticky note.", &[("title", &task.title)]));
    }

    /// The Sticky notes page (desktop), with a Back button on narrow windows.
    fn notes_panel(&mut self, ctx: &egui::Context) {
        let narrow = ctx.screen_rect().width() < NARROW_WIDTH;
        egui::CentralPanel::default().show(ctx, |ui| {
            // Same top as the task pages (☰ on phones, then the page's title and buttons).
            ui.add_space(10.0);
            match notes_ui::notes_page(ui, &self.notes, narrow) {
                notes_ui::PageAction::Backup => self.backup_notes(ctx, Local::now().date_naive()),
                notes_ui::PageAction::Restore => self.pick_notes_restore_file(ctx),
                notes_ui::PageAction::ShowLists => self.show_nav = true,
                notes_ui::PageAction::NoteConvert(id, to, keep) => self.note_convert(id, to, keep),
                notes_ui::PageAction::ShareNote(id) => self.open_note_share(id),
                notes_ui::PageAction::ImportKeep => self.keep_help = true,
                notes_ui::PageAction::ImportMsNotes => self.ms_notes_help = true,
                notes_ui::PageAction::Archived(id) => {
                    let title = notes_ui::lock(&self.notes).notes.get(id).map(|n| n.title().to_string()).unwrap_or_default();
                    self.toast = Some(Toast {
                        text: trf("“{title}” moved to the Archive", &[("title", &title)]),
                        undo: Some(UndoOp::Archived(id)),
                        at: Instant::now(),
                    });
                }
                notes_ui::PageAction::None => {}
            }
        });
    }

    // ------------------------------------------------------------------ task list

    fn main_panel(&mut self, ctx: &egui::Context, now: NaiveDateTime, narrow: bool) {
        let today = now.date();
        let mut actions = Vec::new();
        let mut open_notes = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            let query = self.search.trim().to_lowercase();
            let searching = !query.is_empty();
            let (icon, title) = if searching {
                ("🔍", trf("Searching for “{query}”", &[("query", &self.search.trim())]))
            } else {
                match self.view {
                    View::MyDay => ("☀", tr("My Day").to_string()),
                    View::Important => ("★", tr("Important").to_string()),
                    View::Planned => ("📅", tr("Planned").to_string()),
                    View::Week => ("📆", tr("Week").to_string()),
                    View::All => (ALL_ICON, tr("All").to_string()),
                    View::Completed => ("✔", tr("Completed").to_string()),
                    View::List(id) => (self.list_icon(id), self.store.list_name(id).to_string()),
                }
            };

            ui.add_space(10.0);
            self.update_banner(ui);
            self.apps_banner(ui);
            self.export_nag(ui, now);
            let touch = is_touch(ui);
            ui.horizontal(|ui| {
                let menu = egui::Button::new(RichText::new("☰").size(if touch { 26.0 } else { 20.0 })).frame(false);
                let menu = if touch { menu.min_size(Vec2::splat(44.0)) } else { menu };
                if narrow && ui.add(menu).tip(tr("Lists")).clicked() {
                    self.show_nav = true;
                }
                let size = if narrow { 20.0 } else { 24.0 };
                // With very big text on a phone there's no room for 📄 and 📌: the list's menu
                // has both.
                let roomy = !narrow || ui.max_rect().width() >= 290.0;
                // Long list names are shortened (…) so the buttons beside them always fit
                // without running into each other.
                let buttons = match (narrow, touch) {
                    (true, _) if !roomy => 56.0,
                    (true, true) => 170.0,
                    (true, false) => 140.0,
                    (false, _) => 280.0,
                };
                let title_w = (ui.available_width() - buttons).max(60.0);
                let label = egui::Label::new(RichText::new(format!("{icon}  {title}")).size(size).strong()).truncate();
                let galley_w = {
                    let text = egui::WidgetText::from(RichText::new(format!("{icon}  {title}")).size(size).strong());
                    text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body).size().x
                };
                if galley_w <= title_w {
                    ui.label(RichText::new(format!("{icon}  {title}")).size(size).strong());
                } else {
                    ui.add_sized(Vec2::new(title_w, size * 1.4), label);
                }
                if !searching && roomy && self.view != View::Completed {
                    // Phones: just the icon (the header is narrow); wider screens: say what it does.
                    let show = if narrow {
                        egui::Button::new(RichText::new("📄").size(20.0)).min_size(Vec2::splat(if touch { 44.0 } else { 32.0 }))
                    } else {
                        egui::Button::new(tr("📄  Show list"))
                    };
                    if ui.add(show).on_hover_text(tr("Show list: to read, print or share")).clicked() {
                        self.show_list = Some(self.view);
                    }
                }
                // 📌 Pin: the list as a card on the sticky notes wall (and from there, if you
                // like, on the desktop).
                if let (View::List(list), false, true) = (self.view, searching, notes::AVAILABLE && roomy) {
                    let pinned = self.list_card_showing(list);
                    let pin = egui::Button::new(RichText::new("📌").size(if narrow { 20.0 } else { 16.0 }))
                        .selected(pinned)
                        .min_size(Vec2::splat(if touch { 44.0 } else if narrow { 32.0 } else { 0.0 }));
                    let tip = if pinned { tr("Unpin this list") } else { tr("Pin this list to your sticky notes") };
                    if ui.add(pin).tip(tip).clicked() {
                        self.toggle_pin(list);
                    }
                }
                // Planned is always grouped by date, so sorting doesn't apply there.
                // A shopping list is sorted by aisle.
                let shopping = matches!(self.view, View::List(l) if self.store.is_shopping(l));
                if (matches!(self.view, View::Planned | View::Week) || shopping) && !searching {
                    return;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut sort = self.store.settings.sort;
                    if narrow {
                        // Phones: a square ↕ button like the others in this row, so the 📌 pin
                        // and 📄 beside it keep their room (a "Sort ▼" box covered the pin).
                        let b = egui::Button::new(RichText::new("↕").size(20.0)).min_size(Vec2::splat(if touch { 44.0 } else { 32.0 }));
                        let r = ui.add(b).tip(&trf("Sort: {order}", &[("order", &sort.label())]));
                        let popup = Id::new("sort_popup");
                        if r.clicked() {
                            ui.memory_mut(|m| m.toggle_popup(popup));
                        }
                        egui::popup::popup_above_or_below_widget(ui, popup, &r, egui::AboveOrBelow::Below, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                            ui.set_min_width(180.0);
                            ui.label(RichText::new(tr("Sort")).weak());
                            for m in SortMode::ALL {
                                ui.selectable_value(&mut sort, m, m.label());
                            }
                        });
                    } else {
                        egui::ComboBox::from_id_salt("sort")
                            .width(160.0)
                            .selected_text(trf("Sort: {order}", &[("order", &sort.label())]))
                            .show_ui(ui, |ui| {
                                for m in SortMode::ALL {
                                    ui.selectable_value(&mut sort, m, m.label());
                                }
                            });
                    }
                    if sort != self.store.settings.sort {
                        self.store.settings.sort = sort;
                        self.dirty = true;
                    }
                });
            });
            if self.view == View::MyDay && !searching {
                ui.label(RichText::new(i18n::date_long(today)).weak());
            }
            if self.view == View::Week && !searching {
                week::bar(ui, &self.store, &mut self.week, today);
            }
            if let (View::List(list), false) = (self.view, searching) {
                if self.store.is_chores(list) {
                    self.chores_bar(ui, list, now);
                }
            }
            ui.add_space(8.0);

            if !searching && self.view != View::Completed {
                let min = field_height(ui);
                // An Add button appears once there's text, so a task can be saved without
                // the keyboard's Enter key (e.g. after the on-screen keyboard was hidden).
                let has_text = !self.new_task.trim().is_empty();
                let shopping = match self.view {
                    View::List(l) if self.store.is_shopping(l) => Some(l),
                    _ => None,
                };
                let (r, add_clicked) = ui
                    .horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let add = has_text
                            && ui.add(egui::Button::new(RichText::new(tr("Add")).size(if touch { 17.0 } else { 15.0 })).min_size(Vec2::new(min.y * 1.6, min.y))).clicked();
                        // Windows: the emoji panel, for the new task's title.
                        if platform::HAS_EMOJI_PICKER
                            && ui.add(egui::Button::new(RichText::new("😀").size(16.0)).frame(false).min_size(Vec2::new(28.0, min.y))).on_hover_text(tr("Emoji  (Win + .)")).clicked()
                        {
                            crate::textmenu::request_emoji_picker(ui.ctx(), Id::new("add_task_field"));
                        }
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.new_task)
                                // A fixed id: the Add button appearing must not make it a new field.
                                .id(Id::new("add_task_field"))
                                .hint_text(if self.view == View::Week {
                                    let day = i18n::date_short(self.week.new_day(today), false);
                                    std::borrow::Cow::from(trf("+  Add a task for {day}", &[("day", &day)]))
                                } else if shopping.is_some() {
                                    tr("+  Add an item").into()
                                } else if platform::IS_MOBILE_OR_WEB || narrow || touch {
                                    tr("+  Add a task").into()
                                } else {
                                    tr("+  Add a task   (Enter to save, Ctrl+N)").into()
                                })
                                .font(FontId::proportional(if touch { 17.0 } else { 15.0 }))
                                .min_size(min)
                                .vertical_align(Align::Center)
                                .desired_width(ui.available_width()),
                        );
                        crate::textmenu::text_menu(&r, &mut self.new_task);
                        (r, add)
                    }).inner)
                    .inner;
                if self.focus_add {
                    r.request_focus();
                    self.focus_add = false;
                }
                if add_clicked || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                    if let Some(id) = self.store.add_task(&self.new_task, self.view, now) {
                        if self.view == View::Week {
                            let (day, list) = (self.week.new_day(today), self.week.list);
                            if let Some(t) = self.store.task_mut(id) {
                                t.due = Some(day);
                                t.list_id = list.unwrap_or(t.list_id);
                            }
                        }
                        // A chores list showing one day: the new chore is for that day.
                        if matches!(self.view, View::List(list) if self.store.is_chores(list)) {
                            let due = self.store.settings.chore_day.due_for_new(today);
                            if let Some(t) = self.store.task_mut(id) {
                                t.due = due;
                            }
                        }
                        self.new_task.clear();
                        if let Some((prev, _)) = self.last_added.filter(|_| shopping.is_some()) {
                            self.expanded.remove(&prev);
                            self.last_added = None;
                        }
                        // Its "Add a subtask" box opens right under it (the previous new
                        // task's box closes if nothing was added to it).
                        if let Some((prev, _)) = self.last_added.take() {
                            if self.store.task(prev).is_some_and(|t| t.steps.is_empty()) {
                                self.expanded.remove(&prev);
                            }
                        }
                        if shopping.is_none() && self.view != View::Week {
                            self.expanded.insert(id);
                            self.last_added = Some((id, self.view));
                        }
                        self.dirty = true;
                    }
                    r.request_focus();
                }
                if let Some(list) = shopping {
                    if shopping_ui::suggestions(ui, &self.store, list, &self.new_task, &mut actions) {
                        self.new_task.clear();
                        r.request_focus();
                    }
                }
                ui.add_space(8.0);
            }

            self.pull_to_refresh(ui);

            let store = &self.store;
            let view = self.view;
            // Chores lists: just one person's chores (and those for anyone).
            let chores_for = match view {
                View::List(list) if store.is_chores(list) => self.chores_filter.clone(),
                _ => None,
            };
            // ...and just one day's.
            let chore_day = match view {
                View::List(list) if store.is_chores(list) => store.settings.chore_day,
                _ => ChoreDay::Any,
            };
            let mut show_all_days = false;
            // Repeating chores wait until they're close, unless a certain day was asked for.
            if self.show_upcoming.is_some_and(|l| view != View::List(l)) {
                self.show_upcoming = None;
            }
            let wait = chore_day.is_any();
            let all_shown = self.show_upcoming.is_some();
            let mut show_upcoming = None;
            let is_for = |name: Option<&str>| match (&chores_for, name) {
                (None, _) => true,
                (Some(_), None) => true,
                (Some(f), Some(n)) => f.eq_ignore_ascii_case(n.trim()),
            };
            // Anyone's, or one of the people it's for.
            let is_for_task = |t: &Task| match &chores_for {
                None => true,
                Some(f) => t.assignees().is_empty() || t.is_for(f),
            };
            // ...or a subtask of it that's theirs.
            let has_part = |t: &Task| {
                chores_for
                    .as_deref()
                    .is_some_and(|f| t.steps.iter().any(|s| !s.done && s.is_for(f)))
            };
            let selected = self.selected;
            let sort = store.settings.sort;
            let show_list = searching || !matches!(view, View::List(_));
            // Sticky notes matching the search, shown under the tasks.
            let note_hits: Vec<NoteHit> = if searching && notes::AVAILABLE {
                let shared = notes_ui::lock(&self.notes);
                let mut hits: Vec<NoteHit> = shared
                    .notes
                    .notes
                    .iter()
                    .filter(|n| n.matches_query(&query))
                    .map(|n| NoteHit {
                        title: n.title().to_string(),
                        snippet: n.snippet(&query, 90),
                        color: Color32::from_rgb(n.color[0], n.color[1], n.color[2]),
                        archived: n.archived,
                        section: n.section.clone(),
                    })
                    .collect();
                hits.sort_by_key(|h| h.archived);
                hits
            } else {
                Vec::new()
            };
            let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                let expanded = &self.expanded;
                let step_inputs = &mut self.step_inputs;
                // Chores lists: who's in it, and you, for the subtasks' 👤.
                let people = match view {
                    View::List(list) if store.is_chores(list) => Some(store.people(list)),
                    _ => None,
                };
                let me = store.settings.my_name.trim();
                let mut row = |ui: &mut egui::Ui, t: &Task, actions: &mut Vec<Action>, order: Option<&[Uuid]>| {
                    let open = expanded.contains(&t.id);
                    let r = task_row(ui, store, t, view, show_list, selected == Some(t.id), today, open, actions, order);
                    if open {
                        let chores = people.as_deref().map(|p| (p, me));
                        subtask_rows(ui, t, step_inputs.entry(t.id).or_default(), chores, actions);
                    }
                    r
                };

                if searching {
                    let mut found: Vec<&Task> =
                        store.tasks.iter().filter(|t| t.matches_query(&query)).collect();
                    sort_tasks(&mut found, sort);
                    found.sort_by_key(|t| t.done);
                    if found.is_empty() && note_hits.is_empty() {
                        empty_state(ui, "🔍", tr("No tasks or sticky notes match."));
                        return;
                    }
                    if !note_hits.is_empty() {
                        section_header(ui, tr("Tasks"), found.len());
                        if found.is_empty() {
                            ui.label(RichText::new(tr("No matching tasks.")).weak());
                        }
                    }
                    for t in found {
                        row(ui, t, &mut actions, None);
                    }
                    if !note_hits.is_empty() {
                        ui.add_space(8.0);
                        section_header(ui, tr("📝 Sticky notes"), note_hits.len());
                        for hit in &note_hits {
                            if note_hit_row(ui, hit).clicked() {
                                open_notes = true;
                            }
                        }
                    }
                    return;
                }

                if view == View::Completed {
                    let mut done: Vec<&Task> = store.tasks.iter().filter(|t| t.done).collect();
                    done.sort_by_key(|t| std::cmp::Reverse(t.completed_at));
                    if done.is_empty() {
                        empty_state(ui, "✔", tr("Completed tasks will show up here."));
                    }
                    for t in done {
                        row(ui, t, &mut actions, None);
                    }
                    return;
                }

                if view == View::Week {
                    let mut row = |ui: &mut egui::Ui, t: &Task, actions: &mut Vec<Action>| row(ui, t, actions, None);
                    if week::page(ui, store, &mut self.week, selected, today, &mut actions, &mut row) {
                        self.focus_add = true;
                    }
                    return;
                }

                if let View::List(list) = view {
                    if store.is_shopping(list) {
                        shopping_ui::items(ui, store, list, selected, &mut actions);
                        return;
                    }
                }

                let mut open: Vec<&Task> = store
                    .tasks
                    .iter()
                    .filter(|t| !t.done && store.view_contains(view, t, today) && (is_for_task(t) || has_part(t)))
                    .collect();
                let on_all_days = open.len();
                open.retain(|t| chore_day.shows(t, today));
                let other_days = on_all_days - open.len();
                // The one whose details are open stays, so it doesn't vanish while it's changed.
                let upcoming = open.iter().filter(|t| wait && store.is_upcoming(view, t, today)).count();
                if !all_shown {
                    open.retain(|t| !wait || selected == Some(t.id) || !store.is_upcoming(view, t, today));
                }
                let mut done: Vec<&Task> = store
                    .tasks
                    .iter()
                    .filter(|t| {
                        let by = t.done_by_all();
                        let who = if by.is_empty() { t.assignees() } else { by };
                        t.done && store.view_contains(view, t, today) && (who.is_empty() || who.iter().any(|w| is_for(Some(w))))
                    })
                    .collect();

                if open.is_empty() && other_days > 0 {
                    empty_state(ui, "✔", tr("No chores to do for this day."));
                } else if open.is_empty() && upcoming > 0 {
                    empty_state(ui, "✔", tr("No chores to do right now."));
                } else if open.is_empty() && done.is_empty() {
                    let (icon, msg) = match view {
                        View::MyDay if touch => ("☀", tr("Focus on your day. Add a task, or long-press any task and choose “Add to My Day”.")),
                        View::MyDay => ("☀", tr("Focus on your day. Add a task, or right-click any task and choose “Add to My Day”.")),
                        View::Important => ("★", tr("Star tasks to see them here.")),
                        View::Planned => ("📅", tr("Tasks with due dates or reminders show up here.")),
                        _ => ("✔", tr("Nothing here yet. Add a task above.")),
                    };
                    empty_state(ui, icon, msg);
                }

                if view == View::Planned {
                    for bucket in PlannedBucket::ALL {
                        let mut group: Vec<&Task> = open
                            .iter()
                            .copied()
                            .filter(|t| {
                                t.planned_date().map(|d| PlannedBucket::of(d, today)) == Some(bucket)
                            })
                            .collect();
                        if group.is_empty() {
                            continue;
                        }
                        group.sort_by_key(|t| (t.planned_date(), !t.important));
                        section_header(ui, bucket.label(), group.len());
                        for t in group {
                            row(ui, t, &mut actions, None);
                        }
                    }
                } else {
                    sort_tasks(&mut open, sort);
                    // "My order": drag a task (desktop) or use Move up / down in its menu. Drag
                    // it onto a list in the sidebar to move it to that list.
                    let ids: Vec<Uuid> = open.iter().map(|t| t.id).collect();
                    let drag_id = Id::new(("task_drag", view));
                    let mut rects: Vec<(Uuid, Rect)> = Vec::new();
                    for t in open {
                        let r = row(ui, t, &mut actions, Some(&ids));
                        if r.drag_started() && !touch {
                            ui.ctx().data_mut(|d| d.insert_temp(drag_id, t.id));
                        }
                        rects.push((t.id, r.rect));
                    }
                    let dragged: Option<Uuid> = ui.ctx().data(|d| d.get_temp(drag_id));
                    if let Some(dragged) = dragged {
                        let (pointer, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
                        match pointer {
                            // Over the task list (elsewhere, e.g. over a list in the sidebar,
                            // it can be dropped there instead).
                            Some(pos) if ids.contains(&dragged) && ui.clip_rect().contains(pos) => {
                                let others: Vec<&(Uuid, Rect)> = rects.iter().filter(|(id, _)| *id != dragged).collect();
                                let to = others.iter().filter(|(_, r)| r.center().y < pos.y).count();
                                let y = match others.get(to) {
                                    Some((_, r)) => r.top() - 1.0,
                                    None => others.last().map_or(pos.y, |(_, r)| r.bottom() + 1.0),
                                };
                                ui.painter().hline(ui.min_rect().x_range(), y, Stroke::new(2.0_f32, accent()));
                                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                                notes_ui::edge_scroll(ui, pos);
                                if released {
                                    actions.push(Action::MoveTask(ids.clone(), dragged, to));
                                    ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id));
                                }
                            }
                            _ if released => ui.ctx().data_mut(|d| d.remove::<Uuid>(drag_id)),
                            _ => {}
                        }
                    }
                }

                // Nothing goes missing: how many the chosen day leaves out.
                if other_days > 0 {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(plural(other_days, "{n} more chore not shown", "{n} more chores not shown")).weak());
                        if ui.button(tr("Show all")).clicked() {
                            show_all_days = true;
                        }
                    });
                }

                if upcoming > 0 {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(plural(upcoming, "{n} repeating chore isn't due soon", "{n} repeating chores aren't due soon")).weak());
                        if ui.button(if all_shown { tr("Hide") } else { tr("Show") }).clicked() {
                            show_upcoming = Some(!all_shown);
                        }
                    });
                }

                if !done.is_empty() {
                    done.sort_by_key(|t| std::cmp::Reverse(t.completed_at));
                    ui.add_space(6.0);
                    egui::CollapsingHeader::new(
                        RichText::new(format!("{}  {}", tr("Completed"), done.len())).strong(),
                    )
                    .id_salt(("completed", view))
                    .default_open(false)
                    .show(ui, |ui| {
                        for t in done {
                            row(ui, t, &mut actions, None);
                        }
                    });
                }
            });
            self.list_scroll_y = scroll.state.offset.y;
            self.list_rect = Some(scroll.inner_rect);
            if let (Some(on), View::List(list)) = (show_upcoming, view) {
                self.show_upcoming = on.then_some(list);
            }
            if show_all_days {
                if let View::List(list) = view {
                    self.show_upcoming = Some(list);
                }
                self.store.settings.chore_day = ChoreDay::Any;
                self.dirty = true;
            }
        });
        for a in actions {
            self.apply(a, now);
        }
        // A sticky note in the search results: the Sticky notes page, searching for the same.
        if open_notes {
            notes_ui::set_search(ctx, self.search.trim());
            self.search.clear();
            self.selected = None;
            self.show_nav = false;
            self.notes_page = true;
        }
    }

    /// Android: keeps the app clear of the status bar, navigation bar, notch and on-screen
    /// keyboard by reserving that space with empty panels around the edges.
    fn apply_safe_insets(&mut self, ctx: &egui::Context) {
        // For testing on a computer: RUSTDO_KEYBOARD=320 acts as if a keyboard that tall
        // came up whenever a text field is selected.
        let pretend = platform::pretend_keyboard();
        if let Some(height) = pretend {
            self.insets = [0.0, 0.0, 0.0, if self.keyboard_shown { height } else { 0.0 }];
        } else if !cfg!(target_os = "android") {
            return;
        } else if self.insets_checked.is_none_or(|t| t.elapsed() >= StdDuration::from_millis(250)) {
            let fresh = platform::safe_insets(ctx.pixels_per_point());
            // Take a new reading only once the next one agrees. While the keyboard slides
            // in or out, Android can report two different answers in turn, and following
            // each made the page jump up and down (most visibly at "+ New list", low on
            // the lists page). The very first reading is taken straight away.
            let first = self.insets == [0.0; 4];
            if fresh == self.insets {
                self.insets_pending = None;
            } else if first || self.insets_pending == Some(fresh) {
                self.insets = fresh;
                self.insets_pending = None;
                ctx.request_repaint();
            } else {
                self.insets_pending = Some(fresh);
                ctx.request_repaint_after(StdDuration::from_millis(260));
            }
            self.insets_checked = Some(Instant::now());
        }
        // Where the on-screen keyboard starts (screen y), for fields to scroll above it. Only
        // a tall bottom inset is the keyboard (the navigation bar is always there).
        let screen = ctx.screen_rect();
        let keyboard_top = (self.insets[3] > screen.height() * 0.2).then(|| screen.bottom() - self.insets[3]);
        ctx.data_mut(|d| {
            d.insert_temp(Id::new(KEYBOARD_TOP_ID), keyboard_top);
            if keyboard_top.is_none() {
                d.remove::<KeyboardFocus>(Id::new(KEYBOARD_FOCUS_ID));
                d.remove::<f32>(Id::new(KEYBOARD_SHIFT_ID));
            }
        });
        if let Some(top) = keyboard_top.filter(|_| pretend.is_some()) {
            let area = Rect::from_min_max(Pos2::new(screen.left(), top), screen.max);
            ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, Id::new("pretend_keyboard"))).rect_filled(area, 0.0, Color32::from_rgb(70, 60, 110));
        }
        // The keyboard slides in and out over a few frames: keep measuring meanwhile.
        if self.keyboard_shown || self.insets[3] > 0.0 {
            ctx.request_repaint_after(StdDuration::from_millis(300));
        }
        let [left, top, right, bottom] = self.insets;
        let frame = egui::Frame::default().fill(ctx.style().visuals.panel_fill);
        if top > 0.5 {
            egui::TopBottomPanel::top("safe_top")
                .exact_height(top)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, |_| {});
        }
        if bottom > 0.5 {
            egui::TopBottomPanel::bottom("safe_bottom")
                .exact_height(bottom)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, |_| {});
        }
        if left > 0.5 {
            egui::SidePanel::left("safe_left")
                .exact_width(left)
                .resizable(false)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, |_| {});
        }
        if right > 0.5 {
            egui::SidePanel::right("safe_right")
                .exact_width(right)
                .resizable(false)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, |_| {});
        }
    }

    /// Pull-to-refresh: dragging the task list down with a finger while it's scrolled to
    /// the top shows a hint, and letting go past the threshold refreshes.
    fn pull_to_refresh(&mut self, ui: &mut egui::Ui) {
        const THRESHOLD: f32 = 80.0;
        let (touching, down, delta, origin) = ui.input(|i| {
            (i.any_touches(), i.pointer.primary_down(), i.pointer.delta(), i.pointer.press_origin())
        });
        // A task being moved by its ≡ handle isn't a pull (dragging it down would refresh).
        let moving_task = ui.ctx().data(|d| d.get_temp::<Uuid>(Id::new(("task_drag", self.view)))).is_some();
        if moving_task {
            self.pull_active = false;
            self.pull = 0.0;
            return;
        }
        if !self.pull_active {
            let starts_in_list = origin.zip(self.list_rect).is_some_and(|(p, r)| r.contains(p));
            if touching && down && starts_in_list && self.list_scroll_y <= 0.5 && delta.y > 0.0 {
                self.pull_active = true;
                self.pull = 0.0;
            }
        }
        if !self.pull_active {
            return;
        }
        if down {
            self.pull = (self.pull + delta.y).max(0.0);
            ui.ctx().request_repaint();
        } else {
            if self.pull >= THRESHOLD {
                self.refresh_requested = true;
            }
            self.pull_active = false;
            self.pull = 0.0;
            return;
        }
        // The hint grows with the pull (with resistance), pushing the list down.
        let height = (self.pull * 0.5).min(56.0);
        if height < 2.0 {
            return;
        }
        let ready = self.pull >= THRESHOLD;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let progress = (self.pull / THRESHOLD).min(1.0);
        let color = if ready { accent() } else { ui.visuals().weak_text_color() };
        let center = rect.center();
        // A ring that fills as you pull, plus a label.
        let r = 9.0;
        let c = Pos2::new(center.x - 70.0, center.y);
        ui.painter().circle_stroke(c, r, Stroke::new(1.5_f32, ui.visuals().weak_text_color().gamma_multiply(0.4)));
        let steps = (progress * 32.0).ceil() as usize;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|k| {
                let a = -std::f32::consts::FRAC_PI_2 + (k as f32 / 32.0) * std::f32::consts::TAU;
                Pos2::new(c.x + r * a.cos(), c.y + r * a.sin())
            })
            .collect();
        if pts.len() > 1 {
            ui.painter().add(egui::Shape::line(pts, Stroke::new(2.0_f32, color)));
        }
        ui.painter().text(
            Pos2::new(c.x + 18.0, center.y),
            Align2::LEFT_CENTER,
            if ready { tr("Release to refresh") } else { tr("Pull to refresh") },
            FontId::proportional(13.0),
            color,
        );
    }

    /// Web: reload the page (which also picks up a newly published version).
    /// Desktop/Android: re-read the data file (e.g. after it synced) and check for updates.
    fn refresh(&mut self) {
        if self.dirty {
            self.persist();
        }
        #[cfg(target_arch = "wasm32")]
        {
            platform::reload_page();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let loaded = self.storage.load();
            match loaded.warning {
                Some(w) => self.notify(w),
                None => {
                    let settings = self.store.settings.clone();
                    self.store = loaded.store;
                    self.store.settings = settings;
                    if self.selected.is_some_and(|id| self.store.task(id).is_none()) {
                        self.selected = None;
                    }
                    if self.update_rx.is_none() && !platform::self_update::from_play() && !store_package::is_packaged() {
                        // Reports "up to date" or offers the update.
                        self.update_manual = true;
                        self.update_available = None;
                    } else {
                        self.notify(tr("Refreshed."));
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ details

    /// Task details: a right side panel on wide screens, the whole screen on phones.
    fn detail_panel(&mut self, ctx: &egui::Context, id: Uuid, now: NaiveDateTime, narrow: bool) {
        let side = self.side_frame(ctx);
        let today = now.date();
        let clock_24h = self.store.settings.clock_24h;
        let lists: Vec<(Uuid, String)> =
            self.store.lists.iter().map(|l| (l.id, l.name.clone())).collect();
        let mut toggle_done = false;
        let mut delete = false;
        let mut close = false;
        let mut changed = false;
        let new_step = &mut self.new_step;
        // Chores: who's in the list, and when this chore was last done.
        let (chores, people, last_done) = match self.store.task(id) {
            Some(t) if self.store.is_chores(t.list_id) => (
                true,
                self.store.people(t.list_id),
                self.store.last_done(t).map(|(at, who)| (at, (!who.is_empty()).then(|| names_text(&who)))),
            ),
            _ => (false, Vec::new(), None),
        };
        let my_name = self.store.settings.my_name.trim().to_string();
        let mut ask_name = false;
        // Something to buy has its own, shorter details.
        let aisle = self.store.task(id).and_then(|t| {
            let l = self.store.lists.iter().find(|l| l.id == t.list_id && l.is_shopping())?;
            Some(l.aisle_of(&t.title))
        });
        let mut new_aisle = None;
        let Some(task) = self.store.tasks.iter_mut().find(|t| t.id == id) else {
            return;
        };

        let body = |ui: &mut egui::Ui| {
                if let Some(aisle) = aisle {
                    let done = shopping_ui::details(ui, task, aisle, &lists, narrow);
                    (changed, close, toggle_done, delete, new_aisle) = (done.changed, done.close, done.toggle_done, done.delete, done.aisle);
                    return;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if narrow {
                        if back_button(ui, tr("Back")).clicked() {
                            close = true;
                        }
                        return;
                    }
                    ui.label(RichText::new(tr("Details")).weak());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("✖").tip(tr("Close (Esc)")).clicked() {
                            close = true;
                        }
                    });
                });
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    // Title + steps
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            if check_button(ui, task.done, 22.0).clicked() {
                                toggle_done = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if star_button(ui, task.important).clicked() {
                                    task.important = !task.important;
                                    changed = true;
                                }
                                let r = ui.add(
                                    egui::TextEdit::singleline(&mut task.title)
                                        .font(FontId::proportional(18.0))
                                        .frame(false)
                                        .desired_width(ui.available_width()),
                                );
                                changed |= r.changed() | crate::textmenu::text_menu(&r, &mut task.title);
                            });
                        });
                        ui.add_space(4.0);
                        let mut remove = None;
                        let drag_key = Id::new(("step_drag_details", id));
                        let mut rows: Vec<(Uuid, Rect)> = Vec::new();
                        let touch = is_touch(ui);
                        let mut who_actions: Vec<Action> = Vec::new();
                        let turns = task.take_turns;
                        for (i, step) in task.steps.iter_mut().enumerate() {
                            let row = ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                if check_button(ui, step.done, 16.0).clicked() {
                                    step.set_done(!step.done, chores.then_some(my_name.as_str()), now);
                                    changed = true;
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if small_btn(ui, "✖").tip(tr("Delete subtask")).clicked() {
                                        remove = Some(i);
                                    }
                                    let (handle, _) = ui.allocate_exact_size(Vec2::new(if touch { 36.0 } else { 20.0 }, 20.0), Sense::hover());
                                    step_handle(ui, handle, drag_key, step.id, true);
                                    // Chores: who does this part.
                                    if chores {
                                        let weak = ui.visuals().weak_text_color();
                                        let (label, color) = step_who_label(step, &my_name, turns.then_some(people.as_slice()), weak).unwrap_or_else(|| ("👤".into(), weak));
                                        let tip = tr("Who does this part");
                                        ui.menu_button(RichText::new(label).color(color).small(), |ui| {
                                            step_who_menu(ui, id, step, turns, &people, &my_name, &mut who_actions)
                                        })
                                        .response
                                        .on_hover_text(tip);
                                    }
                                    let r = ui.add(
                                        egui::TextEdit::singleline(&mut step.title)
                                            .frame(false)
                                            .desired_width(ui.available_width()),
                                    );
                                    changed |= r.changed() | crate::textmenu::text_menu(&r, &mut step.title);
                                });
                            });
                            rows.push((step.id, row.response.rect));
                        }
                        for a in who_actions {
                            match a {
                                Action::StepWho(_, step, who) => {
                                    if let Some(s) = task.steps.iter_mut().find(|s| s.id == step) {
                                        s.set_assignees(&who.into_iter().collect::<Vec<_>>());
                                        changed = true;
                                    }
                                }
                                Action::StepWhoToggle(_, step, who) => {
                                    if let Some(s) = task.steps.iter_mut().find(|s| s.id == step) {
                                        s.toggle_assignee(&who);
                                        changed = true;
                                    }
                                }
                                Action::StepTurns(_, step, on) => {
                                    if let Some(s) = task.steps.iter_mut().find(|s| s.id == step) {
                                        s.stays = !on;
                                        changed = true;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if let Some((step, to)) = step_drop(ui, drag_key, &rows) {
                            changed |= task.move_step(step, to);
                        }
                        if let Some(i) = remove {
                            task.steps.remove(i);
                            changed = true;
                        }
                        // New subtask: a visible field, a clickable "+", and an Add button once
                        // there's text (so nobody has to know that Enter saves). Laid out from
                        // the right so the field takes exactly the room left: a fixed guess for
                        // the button's width made the row overflow, and the details panel then
                        // widened itself a little more every frame.
                        ui.horizontal(|ui| {
                            let field_id = Id::new(("new_step", id));
                            let touch = is_touch(ui);
                            let plus = egui::Button::new(RichText::new("+").color(accent()).strong().size(if touch { 22.0 } else { 18.0 }))
                                .frame(false)
                                .min_size(Vec2::splat(if touch { 40.0 } else { 24.0 }));
                            let plus = ui.add(plus).tip(tr("Add a subtask"));
                            let has_text = !new_step.trim().is_empty();
                            let mut add = false;
                            let mut enter = false;
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                add = has_text && ui.button(tr("Add")).clicked();
                                let r = ui.add(
                                    egui::TextEdit::singleline(new_step)
                                        .id(field_id)
                                        .hint_text(if task.steps.is_empty() { tr("Add a subtask") } else { tr("Add another subtask") })
                                        .min_size(field_height(ui))
                                        .vertical_align(Align::Center)
                                        .desired_width(ui.available_width()),
                                );
                                crate::textmenu::text_menu(&r, new_step);
                                enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                            });
                            if (plus.clicked() || add || enter) && !new_step.trim().is_empty() {
                                task.steps.push(Step::new(new_step.trim()));
                                new_step.clear();
                                changed = true;
                            }
                            // Keep typing the next one straight away.
                            if plus.clicked() || add || enter {
                                ui.memory_mut(|m| m.request_focus(field_id));
                            }
                        });
                    });

                    // My Day
                    card(ui, |ui| {
                        let in_day = task.in_my_day(today);
                        let (text, color) = if in_day && is_touch(ui) {
                            (tr("☀   Added to My Day  (tap to remove)"), accent())
                        } else if in_day {
                            (tr("☀   Added to My Day  (click to remove)"), accent())
                        } else {
                            (tr("☀   Add to My Day"), ui.visuals().text_color())
                        };
                        if ui.add(egui::Button::new(RichText::new(text).color(color)).frame(false)).clicked() {
                            task.my_day = if in_day { None } else { Some(today) };
                            changed = true;
                        }
                    });

                    // Reminder, due date, repeat
                    card(ui, |ui| {
                        ui.label(RichText::new(tr("🔔   Remind me")).strong());
                        match task.reminder {
                            Some(r) => {
                                ui.horizontal(|ui| {
                                    let mut date = r.date();
                                    let mut h = r.hour();
                                    let mut m = r.minute();
                                    ui.add(egui_extras::DatePickerButton::new(&mut date).id_salt("reminder_date"));
                                    // Hours as the user reads them: 0-23, or 1-12 plus an AM/PM switch.
                                    let (mut h12, mut pm) = to_12h(h);
                                    if clock_24h {
                                        ui.add(egui::DragValue::new(&mut h).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as u32)));
                                    } else {
                                        ui.add(egui::DragValue::new(&mut h12).range(1..=12));
                                    }
                                    ui.label(":");
                                    ui.add(egui::DragValue::new(&mut m).range(0..=59).speed(0.5).custom_formatter(|v, _| format!("{:02}", v as u32)));
                                    if !clock_24h {
                                        if ui.button(if pm { "PM" } else { "AM" }).on_hover_text(tr("Switch AM / PM")).clicked() {
                                            pm = !pm;
                                        }
                                        h = from_12h(h12, pm);
                                    }
                                    let new_r = date.and_hms_opt(h, m, 0).unwrap_or(r);
                                    if new_r != r {
                                        task.reminder = Some(new_r);
                                        task.reminder_fired = new_r <= now;
                                        changed = true;
                                    }
                                    if small_btn(ui, "✖").tip(tr("Remove reminder")).clicked() {
                                        task.reminder = None;
                                        task.reminder_fired = false;
                                        changed = true;
                                    }
                                });
                                if let Some(r) = task.reminder {
                                    ui.label(RichText::new(trf("{date} at {time}", &[("date", &relative_date(r.date(), today)), ("time", &format_time(r, clock_24h))])).weak().small());
                                }
                            }
                            None => {
                                ui.horizontal_wrapped(|ui| {
                                    for (label, when) in reminder_presets(now, clock_24h) {
                                        if ui.button(label).clicked() {
                                            task.reminder = Some(when);
                                            task.reminder_fired = false;
                                            changed = true;
                                            // Android: the first reminder asks for permission to notify.
                                            ui.ctx().data_mut(|d| d.insert_temp(Id::new("reminder_set"), true));
                                        }
                                    }
                                });
                            }
                        }
                        ui.separator();

                        ui.label(RichText::new(tr("📅   Due date")).strong());
                        match task.due {
                            Some(due) => {
                                ui.horizontal(|ui| {
                                    let mut date = due;
                                    ui.add(egui_extras::DatePickerButton::new(&mut date).id_salt("due_date"));
                                    if date != due {
                                        task.due = Some(date);
                                        changed = true;
                                    }
                                    let color = if task.is_overdue(today) { danger() } else { ui.visuals().weak_text_color() };
                                    ui.label(RichText::new(relative_date(date, today)).color(color));
                                    if small_btn(ui, "✖").tip(tr("Remove due date")).clicked() {
                                        task.due = None;
                                        changed = true;
                                    }
                                });
                            }
                            None => {
                                ui.horizontal_wrapped(|ui| {
                                    let presets = [
                                        (tr("Today"), today),
                                        (tr("Tomorrow"), today + Duration::days(1)),
                                        (tr("Next week"), next_monday(today)),
                                    ];
                                    for (label, date) in presets {
                                        if ui.button(label).clicked() {
                                            task.due = Some(date);
                                            changed = true;
                                        }
                                    }
                                });
                            }
                        }
                        ui.separator();

                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tr("🔁   Repeat")).strong());
                            let mut choice = (task.recurrence, task.repeat_every.max(1));
                            // The usual choices, plus "every 2 weeks"; any other interval is
                            // set with "Every [N]" below.
                            let mut options: Vec<(Recurrence, u32)> = Recurrence::ALL.iter().map(|r| (*r, 1)).collect();
                            options.insert(4, (Recurrence::Weekly, 2));
                            egui::ComboBox::from_id_salt("repeat")
                                .selected_text(task.repeat_label())
                                .show_ui(ui, |ui| {
                                    for (r, every) in options {
                                        ui.selectable_value(&mut choice, (r, every), r.label_every(every));
                                    }
                                });
                            if choice != (task.recurrence, task.repeat_every.max(1)) {
                                task.recurrence = choice.0;
                                task.repeat_every = if choice.0.has_interval() { choice.1 } else { 1 };
                                if choice.0 != Recurrence::Weekly {
                                    task.repeat_days = 0;
                                }
                                // A repeating task needs a date to repeat from.
                                if choice.0 != Recurrence::Never && task.planned_date().is_none() {
                                    task.due = Some(today);
                                }
                                changed = true;
                            }
                        });
                        // Any interval: every 14 days, every 3 months, …
                        if task.recurrence.has_interval() {
                            ui.horizontal(|ui| {
                                ui.add_space(28.0);
                                ui.label(tr("Every"));
                                let mut n = task.repeat_every.max(1);
                                if ui.add(egui::DragValue::new(&mut n).range(1..=365).speed(0.1)).changed() {
                                    task.repeat_every = n;
                                    changed = true;
                                }
                                let one = n == 1;
                                ui.label(match task.recurrence {
                                    Recurrence::Daily => if one { tr("day") } else { tr("days") },
                                    Recurrence::Weekly => if one { tr("week") } else { tr("weeks") },
                                    Recurrence::Monthly => if one { tr("month") } else { tr("months") },
                                    _ => if one { tr("year") } else { tr("years") },
                                });
                            });
                        }
                        // Weekly: on which days (laundry on Mondays and Thursdays). None picked:
                        // the same day each week, as before.
                        if task.recurrence == Recurrence::Weekly {
                            ui.horizontal(|ui| {
                                ui.add_space(28.0);
                                ui.label(tr("On these days"));
                            });
                            if let Some(day) = weekday_buttons(ui, task.repeat_days) {
                                task.repeat_days ^= 1 << day;
                                // Due next on the first chosen day from today.
                                if task.repeat_days != 0 {
                                    let on_today = task.repeat_days & (1 << today.weekday().num_days_from_monday()) != 0;
                                    let next = if on_today { Some(today) } else { Recurrence::next_on_days(today, 1, task.repeat_days) };
                                    task.due = next.or(task.due);
                                }
                                changed = true;
                            }
                        }
                        // Chores and the like: next time counts from when it was done.
                        if task.recurrence != Recurrence::Never {
                            ui.horizontal(|ui| {
                                ui.add_space(24.0);
                                changed |= ui
                                    .checkbox(&mut task.repeat_from_done, tr("Count from when it's done"))
                                    .on_hover_text(tr("Done late? The next time is due that long after you did it, not after the old due date."))
                                    .changed();
                            });
                            // Chores: when it shows up in the list again.
                            if chores {
                                ui.horizontal(|ui| {
                                    ui.add_space(28.0);
                                    ui.label(tr("Show in the list"));
                                    let name = |c: Option<u32>| if c.is_none() { tr("Like the others").to_string() } else { show_before_label(c) };
                                    let mut choice = task.show_before;
                                    egui::ComboBox::from_id_salt("show_before")
                                        .selected_text(name(choice))
                                        .height(480.0)
                                        .show_ui(ui, |ui| {
                                            for c in [None, Some(ALWAYS_SHOWN)].into_iter().chain(SHOW_BEFORE.map(Some)) {
                                                ui.selectable_value(&mut choice, c, name(c));
                                            }
                                        })
                                        .response
                                        .on_hover_text(tr("How long before it's due this chore shows up, for everyone in the list"));
                                    if choice != task.show_before {
                                        task.show_before = choice;
                                        changed = true;
                                    }
                                });
                            }
                        }
                    });

                    // Chores: who does it, and taking turns.
                    if chores {
                        card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(tr("👤   Who")).strong());
                                let anyone = tr("Anyone");
                                let who = task.assignees();
                                let shown = if who.is_empty() { anyone.to_string() } else { names_text(&who) };
                                // Several people can share a chore: each pick adds or takes
                                // off one, and the list stays open.
                                let mut anyone_picked = false;
                                let mut toggle: Option<String> = None;
                                let mut someone_else = false;
                                egui::ComboBox::from_id_salt("chore_who")
                                    .selected_text(shown)
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                    .show_ui(ui, |ui| {
                                        if ui.selectable_label(who.is_empty(), anyone).clicked() {
                                            anyone_picked = true;
                                        }
                                        for p in &people {
                                            let me = p.eq_ignore_ascii_case(&my_name);
                                            let label = if me { trf("{name} (you)", &[("name", p)]) } else { p.clone() };
                                            let on = task.is_for(p);
                                            if ui.selectable_label(on, format!("{}  {label}", if on { "✔" } else { "    " })).clicked() {
                                                toggle = Some(p.clone());
                                            }
                                        }
                                        if ui.selectable_label(false, tr("Someone else…")).clicked() {
                                            someone_else = true;
                                        }
                                    });
                                if anyone_picked {
                                    task.set_assignees::<&str>(&[]);
                                    changed = true;
                                }
                                if let Some(p) = toggle {
                                    task.toggle_assignee(&p);
                                    changed = true;
                                }
                                let typing_id = Id::new(("chore_who_new", task.id));
                                if someone_else {
                                    ui.ctx().data_mut(|d| d.insert_temp(typing_id, String::new()));
                                }
                                if let Some(mut text) = ui.ctx().data(|d| d.get_temp::<String>(typing_id)) {
                                    let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text(tr("Name")).desired_width(140.0));
                                    keep_above_keyboard(&r);
                                    if someone_else {
                                        r.request_focus();
                                    }
                                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                                    if enter || ui.button(tr("Add")).clicked() {
                                        let name = text.trim();
                                        if !name.is_empty() && !task.is_for(name) {
                                            task.toggle_assignee(name);
                                            changed = true;
                                        }
                                        ui.ctx().data_mut(|d| d.remove_temp::<String>(typing_id));
                                    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                                        ui.ctx().data_mut(|d| d.remove_temp::<String>(typing_id));
                                    } else {
                                        ui.ctx().data_mut(|d| d.insert_temp(typing_id, text));
                                    }
                                }
                            });
                            let tip = if people.len() >= 2 {
                                trf("When it's done, the next time goes to the next person: {people}.", &[("people", &people.join(" → "))])
                            } else {
                                tr("When it's done, the next time goes to the next person. Give a chore to each of you once, so RustDo knows who's taking turns.").to_string()
                            };
                            changed |= ui.checkbox(&mut task.take_turns, tr("🔄  Take turns")).on_hover_text(tip).changed();
                            if task.take_turns && task.recurrence == Recurrence::Never {
                                ui.label(RichText::new(tr("Turns change when it repeats: choose how often under Repeat.")).weak().small());
                            }
                            if my_name.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(tr("Your name isn't set, so chores you tick off don't say who did them.")).weak().small());
                                    if ui.small_button(tr("Set your name…")).clicked() {
                                        ask_name = true;
                                    }
                                });
                            }
                            let is_me = |n: &str| !my_name.is_empty() && n.eq_ignore_ascii_case(&my_name);
                            let done_by = task.done_by_all();
                            match (&last_done, task.done && !done_by.is_empty()) {
                                (_, true) => {
                                    let by: Vec<&str> = done_by.iter().map(|b| if is_me(b) { tr("you") } else { b }).collect();
                                    ui.label(RichText::new(trf("Done by {name}", &[("name", &names_text(&by))])).weak());
                                }
                                (Some((at, who)), false) => {
                                    let when = ago(at.date(), today);
                                    let text = match who {
                                        Some(w) if is_me(w) => trf("Last done {when} by {name}", &[("when", &when), ("name", &tr("you"))]),
                                        Some(w) => trf("Last done {when} by {name}", &[("when", &when), ("name", w)]),
                                        None => trf("Last done {when}", &[("when", &when)]),
                                    };
                                    ui.label(RichText::new(text).weak());
                                }
                                _ => {}
                            }
                        });
                    }

                    // List
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tr("☰   List")).strong());
                            let current = lists
                                .iter()
                                .find(|(lid, _)| *lid == task.list_id)
                                .map(|(_, n)| n.clone())
                                .unwrap_or_default();
                            let mut list_id = task.list_id;
                            egui::ComboBox::from_id_salt("move_list")
                                .selected_text(current)
                                .show_ui(ui, |ui| {
                                    for (lid, name) in &lists {
                                        ui.selectable_value(&mut list_id, *lid, name);
                                    }
                                });
                            if list_id != task.list_id {
                                task.list_id = list_id;
                                changed = true;
                            }
                        });
                    });

                    // Notes
                    card(ui, |ui| {
                        let r = ui.add(
                            egui::TextEdit::multiline(&mut task.notes)
                                .hint_text(tr("Add note"))
                                .desired_rows(6)
                                .frame(false)
                                .desired_width(f32::INFINITY),
                        );
                        changed |= r.changed() | crate::textmenu::text_menu(&r, &mut task.notes);
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let created = if task.created.date() == today {
                            tr("Created today").to_string()
                        } else {
                            trf("Created {date}", &[("date", &relative_date(task.created.date(), today))])
                        };
                        let info = match task.completed_at {
                            Some(c) => trf("Completed {date}", &[("date", &relative_date(c.date(), today))]),
                            None => created,
                        };
                        ui.label(RichText::new(info).weak().small());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new(RichText::new(tr("🗑 Delete")).color(danger())))
                                .on_hover_text(tr("Delete task (Del)"))
                                .clicked()
                            {
                                delete = true;
                            }
                        });
                    });
                });
        };
        if narrow {
            egui::CentralPanel::default().show(ctx, body);
        } else {
            egui::SidePanel::right("details")
                .frame(side)
                .resizable(true)
                .default_width(350.0)
                .width_range(290.0..=560.0)
                .show(ctx, body);
        }

        if changed {
            self.dirty = true;
        }
        if toggle_done {
            self.apply(Action::ToggleDone(id), now);
        }
        if let Some(aisle) = new_aisle {
            self.apply(Action::MoveAisle(id, aisle), now);
        }
        if ask_name {
            self.name_prompt = Some((String::new(), None));
        }
        if close {
            self.selected = None;
        }
        if delete {
            self.delete_task(id);
        }
    }

    // ------------------------------------------------------------------ overlays

    /// Reminders that came due while RustDo is open: one box in the corner (bottom centre on
    /// phones) listing them all, which collapses to its header. A new reminder opens it again.
    fn alert_windows(&mut self, ctx: &egui::Context, now: NaiveDateTime) {
        let store = &self.store;
        self.alerts.retain(|id| store.task(*id).is_some_and(|t| !t.done));
        let count = self.alerts.len();
        let grew = count > self.alerts_shown;
        self.alerts_shown = count;
        if count == 0 {
            return;
        }
        let mut acted = Vec::new();
        let narrow = ctx.screen_rect().width() < NARROW_WIDTH;
        let (align, x) = if narrow { (Align2::CENTER_BOTTOM, 0.0) } else { (Align2::RIGHT_BOTTOM, -16.0) };
        // Never taller than ~60% of the window; more reminders scroll.
        let max_list_h = (ctx.screen_rect().height() * 0.6).max(150.0);
        egui::Window::new(tr("Reminders"))
            .id(Id::new("alerts"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            // Above the Android navigation bar.
            .anchor(align, Vec2::new(x, -16.0 - self.insets[3]))
            .show(ctx, |ui| {
                ui.set_width(dialog_width(ui, 300.0));
                if grew {
                    self.alerts_open = true;
                }
                let open = self.alerts_open;
                ui.horizontal(|ui| {
                    let size = Vec2::splat(ui.spacing().icon_width);
                    let (_, icon) = ui.allocate_exact_size(size, Sense::click());
                    icon.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, tr("Reminders")));
                    egui::collapsing_header::paint_default_icon(ui, if open { 1.0 } else { 0.0 }, &icon);
                    let title = if count == 1 { "🔔 Reminder".to_string() } else { format!("🔔 {count} reminders") };
                    let label = ui.add(egui::Label::new(RichText::new(title).strong().size(16.0)).sense(Sense::click()));
                    if (icon | label).on_hover_text(if open { tr("Collapse") } else { tr("Expand") }).clicked() {
                        self.alerts_open = !open;
                    }
                    if count > 1 {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if small_btn(ui, tr("Dismiss all")).clicked() {
                                for id in &self.alerts {
                                    acted.push((*id, AlertAction::Dismiss));
                                }
                            }
                        });
                    }
                });
                if open {
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(max_list_h).show(ui, |ui| {
                        for (i, id) in self.alerts.iter().enumerate() {
                            let Some(t) = self.store.task(*id) else { continue };
                            if i > 0 {
                                ui.separator();
                            }
                            ui.label(RichText::new(&t.title).strong());
                            if let Some(due) = t.due {
                                ui.label(RichText::new(trf("Due {date}", &[("date", &relative_date(due, now.date()))])).weak().small());
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui.button(tr("✔ Complete")).clicked() {
                                    acted.push((*id, AlertAction::Complete));
                                }
                                if ui.button(tr("Open")).clicked() {
                                    acted.push((*id, AlertAction::Open));
                                }
                                if ui.button(tr("Dismiss")).clicked() {
                                    acted.push((*id, AlertAction::Dismiss));
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(tr("Snooze:")).weak());
                                for (label, mins) in [(tr("10 min"), 10), (tr("1 hour"), 60), (tr("Tomorrow"), 24 * 60)] {
                                    if small_btn(ui, label).clicked() {
                                        acted.push((*id, AlertAction::Snooze(mins)));
                                    }
                                }
                            });
                        }
                    });
                }
            });
        for (id, action) in acted {
            self.alerts.retain(|a| *a != id);
            match action {
                AlertAction::Open => {
                    self.selected = Some(id);
                    self.search.clear();
                }
                AlertAction::Complete => self.apply(Action::ToggleDone(id), now),
                AlertAction::Snooze(mins) => {
                    if let Some(t) = self.store.task_mut(id) {
                        t.reminder = Some(now + Duration::minutes(mins));
                        t.reminder_fired = false;
                        self.dirty = true;
                    }
                }
                AlertAction::Dismiss => {}
            }
        }
    }

    /// "Your name in chores lists": asked when a list becomes a chores list (and from a
    /// chore's details), so chores can say who did them and whose turn it is.
    fn name_dialog(&mut self, ctx: &egui::Context) {
        let Some((mut name, list)) = self.name_prompt.take() else { return };
        let mut save = false;
        let mut cancel = false;
        dialog_window(ctx, tr("Your name in chores lists"), self.insets).show(ctx, |ui| {
            ui.set_max_width(dialog_width(ui, 380.0));
            ui.add(
                egui::Label::new(tr("Chores show who does them and who ticked them off. Use the name the others in this list know you by; each device asks once."))
                    .wrap(),
            );
            ui.add_space(6.0);
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text(tr("Your name")).desired_width(f32::INFINITY));
            keep_above_keyboard(&r);
            if !r.has_focus() && ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            save = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!name.trim().is_empty(), egui::Button::new(tr("Save"))).clicked() {
                    save = true;
                }
                let skip = if list.is_some() { tr("Not now") } else { tr("Cancel") };
                if ui.button(skip).clicked() {
                    cancel = true;
                }
            });
        });
        if save && !name.trim().is_empty() {
            self.store.settings.my_name = name.trim().to_string();
            self.dirty = true;
        }
        if save || cancel {
            if let Some(list) = list {
                self.set_chores(list, true);
            }
            return;
        }
        self.name_prompt = Some((name, list));
    }

    /// Above a chores list: whose chores to show and for which day, and who did how many this week.
    fn chores_bar(&mut self, ui: &mut egui::Ui, list: Uuid, now: NaiveDateTime) {
        let me = self.store.settings.my_name.trim().to_string();
        let people = self.store.people(list);
        // A name from another chores list: show everyone's here.
        if self.chores_filter.as_deref().is_some_and(|f| !people.iter().any(|p| p.eq_ignore_ascii_case(f))) {
            self.chores_filter = None;
        }
        // Monday 00:00 of this week.
        let monday = now.date() - Duration::days(now.date().weekday().num_days_from_monday() as i64);
        let tally = self.store.tally(list, monday.and_hms_opt(0, 0, 0).unwrap_or(now));
        let today = now.date();
        let mut day = self.store.settings.chore_day;
        let mut ahead = self.store.settings.chores_ahead;
        let mut pick: Option<Option<String>> = None;
        let mut who_does_what = false;
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(self.chores_filter.is_none(), tr("Everyone")).clicked() {
                pick = Some(None);
            }
            for p in &people {
                let mine = p.eq_ignore_ascii_case(&me);
                let label = if mine { tr("Mine").to_string() } else { p.clone() };
                let on = self.chores_filter.as_deref().is_some_and(|f| f.eq_ignore_ascii_case(p));
                let tip = if mine { tr("Your chores, and those for anyone").to_string() } else { trf("{name}'s chores, and those for anyone", &[("name", p)]) };
                if ui.selectable_label(on, label).on_hover_text(tip).clicked() {
                    pick = Some(Some(p.clone()));
                }
            }
            if me.is_empty() && ui.small_button(tr("👤 Set your name…")).clicked() {
                self.name_prompt = Some((String::new(), None));
            }
            // Which day, and when repeating chores show up: in one small menu, as this bar is
            // above the list on a phone too. Lit up while it leaves chores out.
            let text = if day.is_any() { "📅 ⏷".to_string() } else { format!("📅 {}", day.label(today)) };
            let mut text = RichText::new(text);
            if !day.is_any() || ahead.is_some() {
                text = text.color(accent()).strong();
            }
            ui.menu_button(text, |ui| {
                ui.set_max_width(300.0_f32.min(ui.ctx().screen_rect().width() - 40.0));
                ui.label(RichText::new(tr("📅 Which day")).strong()).on_hover_text(tr("Show just one day's chores (only on this device)"));
                ui.horizontal_wrapped(|ui| {
                    for choice in ChoreDay::choices(today) {
                        ui.selectable_value(&mut day, choice, choice.label(today));
                    }
                });
                ui.separator();
                ui.label(RichText::new(tr("🔁 Show repeating chores")).strong())
                    .on_hover_text(tr("Hides repeating chores until they're close to due (only on this device). A chore's details can say otherwise."));
                ui.horizontal_wrapped(|ui| {
                    for choice in std::iter::once(None).chain(SHOW_BEFORE.map(Some)) {
                        ui.selectable_value(&mut ahead, choice, show_before_label(choice));
                    }
                });
                ui.separator();
                if ui.button(tr("⚖  Who does what, and who's away")).clicked() {
                    who_does_what = true;
                    ui.close_menu();
                }
            })
            .response
            .on_hover_text(tr("Which chores to show"));
        });
        if let Some(p) = pick {
            self.chores_filter = p;
        }
        if ahead != self.store.settings.chores_ahead {
            self.store.settings.chores_ahead = ahead;
            self.show_upcoming = None;
            self.dirty = true;
        }
        if day != self.store.settings.chore_day {
            self.store.settings.chore_day = day;
            self.dirty = true;
        }
        // This week's count, and who's away: a tap shows more, and sets it.
        let mut parts: Vec<String> = Vec::new();
        if !tally.is_empty() && self.store.settings.show_done_count {
            let counts: Vec<String> = tally
                .iter()
                .map(|(name, n)| {
                    let name = if name.eq_ignore_ascii_case(&me) { tr("You").to_string() } else { name.clone() };
                    format!("{name} {n}")
                })
                .collect();
            parts.push(trf("✔ Done this week: {tally}", &[("tally", &counts.join("  ·  "))]));
        }
        let away: Vec<String> = people
            .iter()
            .filter_map(|p| self.store.away_until(p, today).map(|d| trf("{name} until {date}", &[("name", p), ("date", &i18n::date_short(d, false))])))
            .collect();
        if !away.is_empty() {
            parts.push(trf("Away: {names}", &[("names", &away.join(", "))]));
        }
        if !parts.is_empty() {
            let text = RichText::new(parts.join("\n")).weak();
            if ui.add(egui::Label::new(text).wrap().sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr("Who does what, and who's away")).clicked() {
                who_does_what = true;
            }
        }
        if who_does_what {
            self.fair_dialog = Some(fair::Dialog::new(list, &me, today));
        }
    }

    /// Turns a list into a chores list (or back).
    fn set_chores(&mut self, list: Uuid, on: bool) {
        if let Some(l) = self.store.lists.iter_mut().find(|l| l.id == list) {
            if l.chores != on {
                l.chores = on;
                l.shopping = false;
                self.dirty = true;
                self.notify(if on { tr("Chores list: give each chore to someone in its details.") } else { tr("It's an ordinary list again.") });
            }
        }
        self.chores_filter = None;
    }

    /// Turns a list into a shopping list (or back).
    fn set_shopping(&mut self, list: Uuid, on: bool) {
        if let Some(l) = self.store.lists.iter_mut().find(|l| l.id == list) {
            l.shopping = on;
            if on {
                l.chores = false;
            }
            self.dirty = true;
            self.notify(if on { tr("Shopping list: type how much with it, like “Milk 2”.") } else { tr("It's an ordinary list again.") });
        }
        self.chores_filter = None;
    }

    fn save_template(&mut self, list: Uuid) {
        let name = self.store.list_name(list).to_string();
        match self.store.save_template(list) {
            Ok(replaced) => {
                self.dirty = true;
                self.notify(if replaced {
                    trf("Template “{name}” updated.", &[("name", &name)])
                } else {
                    trf("“{name}” saved as a template. Use it with 📋 next to + New list.", &[("name", &name)])
                });
            }
            Err(e) => self.notify(e),
        }
    }

    /// New list from a template: your own (which can be deleted), then the ready-made ones.
    fn templates_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut deleting) = self.templates_dialog else { return };
        let own = self.store.settings.templates.clone().unwrap_or_default();
        let mut chosen = None;
        let mut delete = None;
        let mut close = false;
        dialog_window(ctx, tr("New list from a template"), self.insets).show(ctx, |ui| {
            let width = dialog_width(ui, 380.0);
            ui.set_width(width);
            let row = |ui: &mut egui::Ui, t: &Template, mine: bool, deleting: &mut Option<Uuid>, delete: &mut Option<Uuid>, chosen: &mut Option<Template>| {
                let size = Vec2::new(ui.available_width(), field_height(ui).y.max(26.0));
                ui.allocate_ui_with_layout(size, egui::Layout::right_to_left(Align::Center), |ui| {
                    if *deleting == Some(t.id) {
                        if ui.button(tr("Cancel")).clicked() {
                            *deleting = None;
                        }
                        if ui.add(egui::Button::new(RichText::new(tr("Delete")).color(Color32::WHITE)).fill(DANGER_FILL)).clicked() {
                            *delete = Some(t.id);
                        }
                    } else {
                        if mine {
                            let b = ui.button("🗑").on_hover_text(tr("Delete template"));
                            b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr("Delete template")));
                            if b.clicked() {
                                *deleting = Some(t.id);
                            }
                        }
                        if ui.button(tr("Use")).clicked() {
                            *chosen = Some(t.clone());
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(format!("{}  ({})", t.name, t.tasks.len())).truncate());
                    });
                });
            };
            egui::ScrollArea::vertical().max_height((ui.ctx().screen_rect().height() * 0.55).max(160.0)).show(ui, |ui| {
                ui.label(RichText::new(tr("Your templates")).strong());
                if own.is_empty() {
                    let how = if is_touch(ui) {
                        tr("None yet. Long-press a list and choose Save as template.")
                    } else {
                        tr("None yet. Right-click a list and choose Save as template.")
                    };
                    ui.add(egui::Label::new(RichText::new(how).weak()).wrap());
                }
                for t in &own {
                    row(ui, t, true, &mut deleting, &mut delete, &mut chosen);
                }
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Ready-made")).strong());
                for t in &crate::templates::ready_made() {
                    row(ui, t, false, &mut deleting, &mut delete, &mut chosen);
                }
            });
            ui.add_space(8.0);
            close = ui.button(tr("Close")).clicked();
        });
        if let Some(id) = delete {
            self.store.delete_template(id);
            self.dirty = true;
            deleting = None;
        }
        self.templates_dialog = (!close && chosen.is_none()).then_some(deleting);
        if let Some(t) = chosen {
            let id = self.store.list_from_template(&t, Local::now().naive_local());
            self.list_created(id);
            self.view = View::List(id);
            self.notes_page = false;
            self.search.clear();
            self.show_nav = false;
            self.dirty = true;
        }
    }

    fn delete_list_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.confirm_delete_list else { return };
        let name = self.store.list_name(id).to_string();
        let count = self.store.tasks.iter().filter(|t| t.list_id == id).count();
        let mut confirm = false;
        let mut cancel = false;
        dialog_window(ctx, tr("Delete list?"), self.insets)
            .show(ctx, |ui| {
                ui.set_max_width(dialog_width(ui, 380.0));
                ui.label(if count == 1 {
                    trf("“{name}” and its 1 task will be permanently deleted.", &[("name", &name)])
                } else {
                    trf("“{name}” and its {count} tasks will be permanently deleted.", &[("name", &name), ("count", &count)])
                });
                if self.store.shares.iter().any(|s| s.list_id == id) {
                    ui.label(RichText::new(tr("It's shared: this only removes it from this device. Everyone else keeps it.")).weak().small());
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(tr("Delete list")).color(Color32::WHITE)).fill(DANGER_FILL)).clicked() {
                        confirm = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            if self.store.delete_list(id) {
                if self.view == View::List(id) {
                    self.view = View::List(self.store.default_list);
                    self.notes_page = false;
                }
                if self.selected.is_some_and(|s| self.store.task(s).is_none()) {
                    self.selected = None;
                }
                self.dirty = true;
            }
            self.confirm_delete_list = None;
        } else if cancel {
            self.confirm_delete_list = None;
        }
    }

    fn toast_area(&mut self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else { return };
        if toast.at.elapsed() > StdDuration::from_secs(7) {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(StdDuration::from_millis(500));
        let mut undo = false;
        let mut close = false;
        egui::Area::new(Id::new("toast"))
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -24.0 - self.insets[3]))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width((ctx.screen_rect().width() - 80.0).clamp(200.0, 620.0));
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(&toast.text).wrap());
                        if toast.undo.is_some() && ui.button(tr("Undo")).clicked() {
                            undo = true;
                        }
                        if small_btn(ui, "✖").tip(tr("Close")).clicked() {
                            close = true;
                        }
                    });
                });
            });
        if undo {
            match self.toast.take().and_then(|t| t.undo) {
                Some(UndoOp::Deleted(idx, task)) => {
                    let id = task.id;
                    self.store.keep_count(&task, true, Local::now().date_naive());
                    self.store.restore_task(idx, *task);
                    if !is_touch_ctx(ctx) {
                        self.selected = Some(id);
                    }
                    self.dirty = true;
                }
                Some(UndoOp::Completed { id, next }) => {
                    // The next repeat goes again, and the task repeats as before.
                    if let Some((_, next_task)) = next.and_then(|n| self.store.remove_task(n)) {
                        if let Some(t) = self.store.task_mut(id) {
                            t.recurrence = next_task.recurrence;
                            t.repeat_every = next_task.repeat_every;
                        }
                    }
                    self.store.set_done(id, false, Local::now().naive_local());
                    self.dirty = true;
                }
                Some(UndoOp::Cleared(c)) => {
                    self.store.undo_clear(c);
                    self.dirty = true;
                }
                Some(UndoOp::Archived(id)) => notes_ui::lock(&self.notes).archive(id, false),
                Some(UndoOp::MovedList(id, list, position)) => {
                    if let Some(t) = self.store.task_mut(id) {
                        t.list_id = list;
                        t.position = position;
                    }
                    self.dirty = true;
                }
                None => {}
            }
        } else if close {
            self.toast = None;
        }
    }
}

impl eframe::App for TodoApp {
    /// Clear behind the panels, so see-through sticky note windows really are.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// Don't lose the last second of typing in a sticky note.
    #[cfg(not(target_arch = "wasm32"))]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        notes_ui::lock(&self.notes).save_if_due(true);
    }

    /// Android: keep the font atlas small enough for 16-bit texture coordinates.
    /// Touch: scrolling keeps going after a flick (see `hold_back_pointer_gone`).
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if cfg!(target_os = "android") {
            raw_input.max_texture_side = capped_texture_side(raw_input.max_texture_side);
        }
        if hold_back_pointer_gone(&mut raw_input.events, &mut self.held_pointer_gone) {
            ctx.request_repaint();
        }
        if cfg!(target_os = "android") {
            self.ime.before_frame(ctx, raw_input);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Local::now().naive_local();
        let today = now.date();

        if ctx.cumulative_pass_nr() == 0 {
            log::info!(target: "rustdo", "first frame");
        }
        self.link_tick(ctx);
        notes_ui::lock(&self.notes).move_to_wall_once(self.store.settings.notes_wall);
        // First what was done elsewhere (pinned list cards, the Android widget, reminders
        // already shown as notifications), so it isn't shown or done twice.
        self.pinned_tick(ctx, now);
        // Android: a reminder was just set; ask to notify if RustDo may not yet.
        #[cfg(target_os = "android")]
        if !self.nudges_asked && nudge::worth_looking(&self.store) {
            self.nudges_asked = true;
            if !platform::android_notifications_allowed() {
                platform::android_ask_notifications(false);
            }
        }
        if ctx.data_mut(|d| d.remove_temp::<bool>(Id::new("reminder_set"))).is_some() {
            #[cfg(target_os = "android")]
            if self.store.settings.notifications && !platform::android_notifications_allowed() {
                platform::android_ask_notifications(false);
            }
        }
        let fired = self.store.fire_due_reminders(now);
        if !fired.is_empty() {
            for id in fired {
                // Linux and web: a system notification now. (Windows already got a
                // scheduled one; Android shows the in-app popup.)
                if self.store.settings.notifications {
                    if let Some(t) = self.store.task(id) {
                        notify::show_now(&t.title, &notify::body_text(t.due, today));
                    }
                }
                if !self.alerts.contains(&id) {
                    self.alerts.push(id);
                }
            }
            self.dirty = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
        // Wake up periodically so reminders fire and "today" rolls over at midnight.
        ctx.request_repaint_after(StdDuration::from_secs(5));

        self.maybe_check_updates(ctx, now);
        self.focused = ctx.input(|i| i.focused);
        self.morning_tick(now);
        self.live_tick(ctx);
        self.sync_tick(ctx);
        self.account_tick(ctx);
        self.poll_updates(ctx);
        self.handle_dropped_files(ctx);
        #[cfg(target_arch = "wasm32")]
        {
            let picked = self.web_import.borrow_mut().take();
            if let Some((name, bytes)) = picked {
                self.load_import(&name, &bytes);
            }
        }

        // Phones: back (Android's back button or gesture arrives as Escape) steps back one
        // screen at a time. Taken here so no other part of the app also acts on it.
        if ctx.screen_rect().width() < NARROW_WIDTH && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.phone_back(ctx);
        }
        self.shortcuts(ctx);
        if self.selected.is_some_and(|id| self.store.task(id).is_none()) {
            self.selected = None;
        }

        // The first touch anywhere switches to the finger-friendly layout.
        if !self.touch_mode && ctx.input(|i| i.any_touches()) {
            self.touch_mode = true;
            apply_style(ctx, true);
        }

        apply_text_scale(ctx, self.store.settings.crisp_text, self.store.settings.text_scale, &mut self.applied_zoom);
        if cfg!(target_arch = "wasm32") {
            let read = self.store.settings.read_aloud;
            if ctx.options(|o| o.screen_reader) != read {
                ctx.options_mut(|o| o.screen_reader = read);
            }
        }
        // Must come before the other panels so it sits at the very edges.
        self.apply_safe_insets(ctx);

        // Wide screens: lists | tasks | details side by side.
        // Phones: one screen at a time (lists, or tasks, or one task's details).
        // Web: a picture picked in the browser.
        let picked = self.bg_web_pick.borrow_mut().take();
        if let Some((target, bytes)) = picked {
            self.add_picture(target, &bytes);
        }
        // A sticky note asked for a picture (web and Android; the desktop picks it there).
        if let Some(note) = notes_ui::take_picture_request(ctx) {
            self.pick_picture(ctx, PicFor::Note(note));
        }
        for id in std::mem::take(&mut self.bg_forget) {
            notes_ui::forget_picture(ctx, &id);
        }
        self.scan_pictures();
        #[cfg(target_os = "android")]
        self.photo_picker_dialog(ctx);
        #[cfg(target_os = "android")]
        self.picked_file_tick(ctx);
        let showing = self.paint_background(ctx);
        self.apply_background_style(ctx, showing);
        self.background_dialog(ctx);

        let narrow = ctx.screen_rect().width() < NARROW_WIDTH;
        if let Some(view) = self.show_list {
            self.show_list_page(ctx, view, today);
        } else if narrow {
            if self.show_settings {
                self.settings_page(ctx);
            } else if self.show_nav {
                self.sidebar(ctx, today, true);
            } else if self.notes_page && self.search.trim().is_empty() {
                self.notes_panel(ctx);
            } else if let Some(id) = self.selected {
                self.detail_panel(ctx, id, now, true);
            } else {
                self.main_panel(ctx, now, true);
            }
        } else {
            self.show_nav = false;
            self.sidebar(ctx, today, false);
            // Settings take the right-hand pane while open (instead of a task's details).
            if self.show_settings {
                self.settings_pane(ctx);
            }
            // A search from the sidebar shows its results, also over the Sticky notes page.
            if self.notes_page && self.search.trim().is_empty() {
                self.notes_panel(ctx);
            } else {
                if let (Some(id), false) = (self.selected, self.show_settings) {
                    self.detail_panel(ctx, id, now, false);
                }
                self.main_panel(ctx, now, false);
            }
        }

        // Android needs to be told to show the on-screen keyboard for text fields.
        // Android hides the keyboard by itself (its hide key, the back gesture, switching
        // apps) without telling the app, while the text field stays selected. So besides
        // following the selected field, ask for the keyboard again whenever a selected field
        // is tapped and when RustDo comes back to the front.
        let wants_keyboard = ctx.wants_keyboard_input();
        let (tapped, focused) = ctx.input(|i| (i.pointer.any_released(), i.viewport().focused));
        let came_back = focused == Some(true) && self.window_focused == Some(false);
        self.window_focused = focused.or(self.window_focused);
        if came_back {
            // Back from another window: catch up with the other devices straight away.
            self.sync_soon = true;
            self.account_soon = true;
        }
        if cfg!(target_os = "android") {
            // A real text field for the keyboard (suggestions, autocorrect): see keyboard.rs.
            self.ime.after_frame(ctx, wants_keyboard && (tapped || came_back));
            self.keyboard_shown = wants_keyboard;
        } else if wants_keyboard != self.keyboard_shown || (wants_keyboard && (tapped || came_back)) {
            platform::show_keyboard(wants_keyboard);
            self.keyboard_shown = wants_keyboard;
        }

        self.companion_tick(ctx);
        self.close_hint_check(ctx);
        // While the companion runs, it shows the notes (they stay up after this window closes).
        if !(self.store.settings.companion && self.companion_running) {
            // Shown here: the window takes the focus itself.
            let _ = notes_ui::lock(&self.notes).take_created();
            notes_ui::show_windows(ctx, &self.notes);
        } else if notes::SUPPORTED {
            // A note put on the desktop here opens in the companion: save it now and have it
            // come to the front.
            let mut s = notes_ui::lock(&self.notes);
            if let Some(id) = s.take_created() {
                s.save_if_due(true);
                companion::request_focus_note(id);
            }
        }
        if notes::AVAILABLE && notes_ui::lock(&self.notes).take_backup_pending() {
            self.backup_pending = true;
        }
        self.alert_windows(ctx, now);
        self.delete_list_dialog(ctx);
        self.templates_dialog(ctx);
        if let Some(mut d) = self.fair_dialog.take() {
            let out = d.show(ctx, &mut self.store, now.date(), self.insets);
            self.dirty |= out.changed;
            if let Some(text) = out.say {
                self.notify(text);
            }
            self.fair_dialog = (!out.close).then_some(d);
        }
        self.name_dialog(ctx);
        self.share_dialog(ctx);
        self.note_share_dialog(ctx);
        self.import_dialog(ctx, now);
        self.restore_dialog(ctx);
        self.whats_new_dialog(ctx);
        self.get_apps_dialog(ctx);
        self.install_permission_dialog(ctx);
        self.keep_help_dialog(ctx);
        self.ms_notes_help_dialog(ctx);
        self.hub_guide_dialog(ctx);
        self.help_dialog(ctx);
        self.account_dialog(ctx);
        self.ms_import_dialog(ctx);
        self.toast_area(ctx);

        if self.dirty {
            self.persist();
        }
        if std::mem::take(&mut self.refresh_requested) {
            self.refresh();
        }
        self.maybe_auto_backup(today);
        self.maybe_start_helper();
    }
}

// ---------------------------------------------------------------------- widgets

const TOUCH_ID: &str = "rustdo_touch_mode";

/// Whether the finger-friendly layout is on (readable from any drawing function).
/// Monday to Sunday as seven equal buttons across the width there is (on two lines when the
/// text is too big for that, so none runs off a phone's screen). Returns the one pressed.
fn weekday_buttons(ui: &mut egui::Ui, chosen: u8) -> Option<u8> {
    const GAP: f32 = 4.0;
    let names: Vec<String> = (0..7).map(crate::i18n::weekday_short).collect();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let widest = names
        .iter()
        .map(|n| ui.painter().layout_no_wrap(n.clone(), font.clone(), Color32::WHITE).size().x)
        .fold(0.0, f32::max);
    let room = ui.available_width();
    let cell = |columns: f32| ((room - GAP * (columns - 1.0)) / columns).floor();
    let columns = if cell(7.0) >= widest + 4.0 { 7 } else { 4 };
    let size = Vec2::new(cell(columns as f32).min(widest + 24.0), ui.spacing().interact_size.y);
    let mut pressed = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        ui.spacing_mut().button_padding.x = 0.0;
        for row in (0..7u8).collect::<Vec<_>>().chunks(columns) {
            ui.horizontal(|ui| {
                for &day in row {
                    let button = egui::Button::new(names[day as usize].as_str()).selected(chosen & (1 << day) != 0).min_size(size);
                    if ui.add(button).on_hover_text(tr("Repeat on this day")).clicked() {
                        pressed = Some(day);
                    }
                }
            });
        }
    });
    pressed
}

fn is_touch_ctx(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new(TOUCH_ID))).unwrap_or(false)
}

pub(crate) fn is_touch(ui: &egui::Ui) -> bool {
    ui.ctx().data(|d| d.get_temp::<bool>(Id::new(TOUCH_ID))).unwrap_or(false)
}

/// Text sizes and spacing. Touch mode follows the ~48dp tap-target guideline: bigger
/// text, taller buttons and fields, more room between things.
fn apply_style(ctx: &egui::Context, touch: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new(TOUCH_ID), touch));
    ctx.all_styles_mut(|s| {
        let (body, small, heading) = if touch { (16.0, 13.0, 24.0) } else { (14.0, 11.5, 22.0) };
        s.text_styles.insert(TextStyle::Body, FontId::proportional(body));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(body));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(small));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(heading));
        if touch {
            s.spacing.item_spacing = Vec2::new(10.0, 10.0);
            s.spacing.button_padding = Vec2::new(14.0, 10.0);
            s.spacing.interact_size = Vec2::new(48.0, 44.0);
            s.spacing.icon_width = 22.0;
            s.spacing.icon_width_inner = 12.0;
            s.spacing.icon_spacing = 8.0;
            s.spacing.combo_width = 120.0;
            s.spacing.scroll.bar_width = 6.0;
        } else {
            let default = egui::style::Spacing::default();
            s.spacing = default;
            s.spacing.item_spacing = Vec2::new(8.0, 6.0);
            s.spacing.button_padding = Vec2::new(8.0, 4.0);
        }
    });
}

/// Widest font atlas whose texture coordinates are still exact in 16-bit floats.
///
/// egui makes the font atlas as wide as the GPU allows (often 8192 or 16384 px) and its
/// GLES shaders use `mediump` texture coordinates. Most phone GPUs quietly compute those at
/// full precision, but some (e.g. the PowerVR GPU in the Pixel 10 series) really use 16-bit
/// floats: on a 16384 px atlas a coordinate is then only accurate to ~8 texels, so every
/// letter is sampled a few pixels to the side, cut off on one edge and showing a sliver of
/// its neighbour. At 2048 px the error stays under half a texel, inside the 1 px padding
/// egui leaves between glyphs.
const MAX_ATLAS_SIDE: usize = 2048;

fn capped_texture_side(side: Option<usize>) -> Option<usize> {
    Some(side.map_or(MAX_ATLAS_SIDE, |s| s.min(MAX_ATLAS_SIDE)))
}

/// The part of an image (as UV coordinates) that fills `area` without stretching:
/// cropped to the area's shape, centred, like CSS `background-size: cover`.
/// Web: a picture picked in the browser, waiting to be stored.
type WebPick = std::rc::Rc<std::cell::RefCell<Option<(PicFor, Vec<u8>)>>>;

/// The sections of Settings, shown one at a time as tabs.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum SettingsTab {
    #[default]
    Appearance,
    Reminders,
    Sync,
    Backups,
    About,
}

impl SettingsTab {
    const ALL: [SettingsTab; 5] = [Self::Appearance, Self::Reminders, Self::Sync, Self::Backups, Self::About];

    fn label(self) -> &'static str {
        match self {
            Self::Appearance => tr("Appearance"),
            Self::Reminders => tr("Reminders"),
            Self::Sync => tr("Sync & sharing"),
            Self::Backups => tr("Backups"),
            Self::About => tr("About"),
        }
    }
}

/// What a picked picture is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PicFor {
    /// The app-wide background.
    App,
    /// One list's background.
    List(Uuid),
    /// A sticky note.
    Note(Uuid),
}

pub(crate) fn cover_uv(image: Vec2, area: Vec2) -> Rect {
    if image.x <= 0.0 || image.y <= 0.0 || area.x <= 0.0 || area.y <= 0.0 {
        return Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    }
    let (ia, aa) = (image.x / image.y, area.x / area.y);
    if ia > aa {
        // Image is wider: crop the sides.
        let w = aa / ia;
        Rect::from_min_max(Pos2::new((1.0 - w) / 2.0, 0.0), Pos2::new((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ia / aa;
        Rect::from_min_max(Pos2::new(0.0, (1.0 - h) / 2.0), Pos2::new(1.0, (1.0 + h) / 2.0))
    }
}

/// "💬 Join the RustDo Discord!" across the bottom of the sidebar (every build).
fn discord_button(ui: &mut egui::Ui) {
    let button = egui::Button::new(RichText::new(tr("💬 Join the RustDo Discord!")).color(Color32::WHITE))
        .fill(DISCORD_BLUE)
        .wrap()
        .min_size(Vec2::new(ui.available_width(), 30.0));
    if ui.add(button).on_hover_text(tr("Chat, ideas and help: opens in your browser")).on_hover_cursor(CursorIcon::PointingHand).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(update::DISCORD));
    }
}

/// Below the Discord: GitHub Issues, for bug reports and feature requests.
fn issues_button(ui: &mut egui::Ui) {
    let button = egui::Button::new(RichText::new(tr("🐞 Report a bug or idea")).color(Color32::WHITE))
        .fill(Color32::from_rgb(0x24, 0x29, 0x2F))
        .wrap()
        .min_size(Vec2::new(ui.available_width(), 30.0));
    let tip = tr("On GitHub Issues: opens in your browser (a free GitHub account is needed to post)");
    if ui.add(button).on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://github.com/{}/issues/new/choose", update::REPO)));
    }
}

/// Where the on-screen keyboard starts, when it's up (Android).
const KEYBOARD_TOP_ID: &str = "rustdo_keyboard_top";

/// The selected field and where its cursor is (`KeyboardFocus`), to act only on a change.
const KEYBOARD_FOCUS_ID: &str = "rustdo_keyboard_focus";
/// How far dialogs move up so their selected field isn't covered.
const KEYBOARD_SHIFT_ID: &str = "rustdo_keyboard_shift";
/// In a sticky note (see `page_above_keyboard`): what should show, once there is something.
const KEYBOARD_TARGET_ID: &str = "rustdo_keyboard_target";
/// Space between the text being typed and the keyboard.
const KEYBOARD_GAP: f32 = 12.0;
/// The same in a dialog, so the buttons under its last field can be reached too.
const KEYBOARD_DIALOG_GAP: f32 = 84.0;

#[derive(Clone, Copy, PartialEq)]
struct KeyboardFocus {
    field: Id,
    keyboard_top: f32,
    /// The cursor's height within the field.
    line: i32,
    /// Until when (seconds) to keep moving it into view: the layout takes a few frames.
    until: f64,
}

fn keyboard_top(ctx: &egui::Context) -> Option<f32> {
    ctx.data(|d| d.get_temp::<Option<f32>>(Id::new(KEYBOARD_TOP_ID))).flatten()
}

/// The selected text field moves into view when the on-screen keyboard would cover it, so
/// what's being typed can be seen: pages scroll, dialogs move up. In a long text, it's the
/// cursor's line that counts. Only when the keyboard opens, another field is selected or
/// the cursor changes lines; in between, the page scrolls freely. `text_menu` calls it, so
/// only fields without that menu have to.
pub fn keep_above_keyboard(r: &egui::Response) {
    // Not `r.has_focus()`: that's false whenever the window itself isn't reported focused.
    if !r.ctx.memory(|m| m.has_focus(r.id)) {
        return;
    }
    let ctx = &r.ctx;
    let Some(top) = keyboard_top(ctx) else { return };
    let cursor = ctx.output(|o| o.ime).map(|i| i.cursor_rect).filter(|c| r.rect.expand(4.0).intersects(*c));
    let target = cursor.filter(|_| r.rect.height() > 80.0).unwrap_or(r.rect);
    let now = ctx.input(|i| i.time);
    let id = Id::new(KEYBOARD_FOCUS_ID);
    let line = cursor.map_or(0, |c| (c.top() - r.rect.top()).round() as i32);
    let until = match ctx.data(|d| d.get_temp::<KeyboardFocus>(id)) {
        Some(f) if f.field == r.id && f.keyboard_top == top && f.line == line => f.until,
        _ => {
            let until = now + 0.8;
            ctx.data_mut(|d| d.insert_temp(id, KeyboardFocus { field: r.id, keyboard_top: top, line, until }));
            until
        }
    };
    // (As long as the field itself still fits above the keyboard.)
    let gap = if r.layer_id.order == egui::Order::Middle { KEYBOARD_DIALOG_GAP.min((top - target.height()) * 0.5).max(KEYBOARD_GAP) } else { KEYBOARD_GAP };
    let covered = target.bottom() + gap - top;
    if now > until {
        return;
    }
    ctx.request_repaint();
    if covered <= 0.0 {
        return;
    }
    match r.layer_id.order {
        egui::Order::Background => {
            let inner = Id::new(KEYBOARD_TARGET_ID);
            if ctx.data(|d| d.get_temp::<Option<Rect>>(inner)).is_some() {
                ctx.data_mut(|d| d.insert_temp(inner, Some(target)));
                return;
            }
            let mut line = r.clone();
            line.rect = target;
            line.scroll_to_me_animation(Some(Align::Center), egui::style::ScrollAnimation::none());
        }
        // A dialog (see `dialog_window`).
        egui::Order::Middle => ctx.data_mut(|d| *d.get_temp_mut_or(Id::new(KEYBOARD_SHIFT_ID), 0.0_f32) += covered),
        // A menu: `menu_keyboard_room`.
        _ => {}
    }
}

/// Around a scroll area within a page that scrolls too (a sticky note on the wall): it's the
/// page that has to move for the keyboard, not the text in the note (egui keeps the cursor
/// in view there), and egui gives a scroll request to the inner one only.
pub fn page_above_keyboard<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let inner = Id::new(KEYBOARD_TARGET_ID);
    ui.ctx().data_mut(|d| d.insert_temp(inner, None::<Rect>));
    let result = add(ui);
    if let Some(target) = ui.ctx().data_mut(|d| d.remove_temp::<Option<Rect>>(inner)).flatten() {
        ui.scroll_to_rect_animation(target, Some(Align::Center), egui::style::ScrollAnimation::none());
    }
    result
}

/// Right after a text field in a menu: while it's selected, empty space as tall as the
/// keyboard. Menus stay within the screen, so that moves the menu up, above the keyboard.
pub fn menu_keyboard_room(ui: &mut egui::Ui, r: &egui::Response) {
    if let Some(top) = keyboard_top(ui.ctx()).filter(|_| r.ctx.memory(|m| m.has_focus(r.id))) {
        ui.add_space(ui.ctx().screen_rect().bottom() - top + KEYBOARD_GAP);
    }
}

/// A copy button that says "✔ Copied" for a moment after it's pressed (so it's clear it
/// worked: on a phone nothing else shows it).
/// A QR code for `text` (a link), dark on white with the margin scanners need. Each module
/// is a whole number of pixels, so phone cameras read it reliably at any scale.
fn qr_code(ui: &mut egui::Ui, text: &str, side: f32) {
    let Ok(code) = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M) else { return };
    let width = code.width();
    let colors = code.to_colors();
    const QUIET: usize = 4;
    let n = width + 2 * QUIET;
    let ppp = ui.ctx().pixels_per_point();
    // Whole device pixels per module.
    let px = ((side * ppp) / n as f32).floor().max(1.0);
    let cell = px / ppp;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(cell * n as f32), Sense::hover());
    let origin = Pos2::new((rect.min.x * ppp).round() / ppp, (rect.min.y * ppp).round() / ppp);
    let painter = ui.painter();
    painter.rect_filled(Rect::from_min_size(origin, rect.size()), 0.0, Color32::WHITE);
    for (i, c) in colors.iter().enumerate() {
        if *c == qrcode::Color::Dark {
            let (x, y) = (i % width + QUIET, i / width + QUIET);
            let min = origin + Vec2::new(x as f32 * cell, y as f32 * cell);
            painter.rect_filled(Rect::from_min_size(min, Vec2::splat(cell)), 0.0, Color32::BLACK);
        }
    }
}

fn copy_button(ui: &mut egui::Ui, label: &str, text: impl FnOnce() -> String) {
    let id = Id::new(("copied", label));
    let now = ui.input(|i| i.time);
    let recent = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|t| now - t < 2.0);
    let shown = if recent { tr("✔ Copied") } else { label };
    if ui.button(shown).clicked() {
        platform::copy_text(ui.ctx(), text());
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_repaint_after(StdDuration::from_millis(2100));
    }
}

/// A one-line text field with a "📋 Paste" button beside it, and Paste when it's
/// right-clicked (egui text boxes have no menu of their own, and phones have no Ctrl+V).
/// The pasted text replaces what's in the field.
fn field_with_paste(ui: &mut egui::Ui, value: &mut String, hint: &str, target: &'static str) -> egui::Response {
    if let Some(text) = platform::take_paste(ui.ctx(), target) {
        *value = text.trim().to_string();
    }
    // Right-click (or long-press) the field: Cut, Copy, Paste, like other apps' text boxes.
    if !platform::CAN_PASTE {
        let r = ui.add(egui::TextEdit::singleline(value).hint_text(hint).min_size(field_height(ui)).desired_width(f32::INFINITY));
        crate::textmenu::text_menu(&r, value);
        return r;
    }
    ui.horizontal(|ui| {
        let button_w = if is_touch(ui) { 96.0 } else { 80.0 };
        let r = ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .min_size(field_height(ui))
                .vertical_align(Align::Center)
                .desired_width((ui.available_width() - button_w - ui.spacing().item_spacing.x).max(80.0)),
        );
        crate::textmenu::text_menu(&r, value);
        if ui.add(egui::Button::new(tr("📋 Paste")).min_size(Vec2::new(button_w, field_height(ui).y))).clicked() {
            platform::request_paste(ui.ctx(), target);
        }
        r
    })
    .inner
}

/// Phones: "‹ Back" as a clear, thumb-sized button. The chevron is drawn (the built-in
/// fonts have no good arrow), in a rounded pill so it reads as something to tap.
pub(crate) fn back_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let touch = is_touch(ui);
    let height = if touch { 48.0 } else { 36.0 };
    let font = egui::FontId::proportional(if touch { 19.0 } else { 16.0 });
    let text_color = ui.visuals().strong_text_color();
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    let chevron_w = height * 0.32;
    let pad = height * 0.32;
    let width = if label.is_empty() { pad * 2.0 + chevron_w } else { pad + chevron_w + pad * 0.6 + galley.size().x + pad };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let pill = rect.shrink2(Vec2::new(0.0, height * 0.1));
        let fill = if response.is_pointer_button_down_on() {
            ui.visuals().widgets.active.weak_bg_fill
        } else if response.hovered() {
            ui.visuals().widgets.hovered.weak_bg_fill
        } else {
            ui.visuals().widgets.inactive.weak_bg_fill
        };
        ui.painter().rect_filled(pill, egui::CornerRadius::same((pill.height() / 2.0) as u8), fill);
        // The chevron: two strokes meeting at a point, in the accent colour.
        let cx = if label.is_empty() { pill.center().x - chevron_w * 0.1 } else { pill.left() + pad + chevron_w * 0.35 };
        let cy = pill.center().y;
        let half = chevron_w * 0.75;
        let stroke = Stroke::new(if touch { 3.0_f32 } else { 2.5 }, accent());
        ui.painter().line_segment([Pos2::new(cx + half * 0.6, cy - half), Pos2::new(cx - half * 0.4, cy)], stroke);
        ui.painter().line_segment([Pos2::new(cx - half * 0.4, cy), Pos2::new(cx + half * 0.6, cy + half)], stroke);
        let text_pos = Pos2::new(pill.left() + pad + chevron_w + pad * 0.6, cy - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, text_color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A dialog that fits the screen. Wide screens: centred. Phones: near the top (below the
/// status bar), so the on-screen keyboard doesn't cover its text fields. Long content
/// (import summaries, pasted backups) scrolls inside the dialog's own ScrollArea.
pub(crate) fn dialog_window<'a>(ctx: &egui::Context, title: impl Into<String>, insets: [f32; 4]) -> egui::Window<'a> {
    // A window is never narrower than its title (it doesn't wrap): on a phone a long one
    // would push the dialog off both sides of the screen, so it gets a smaller font.
    let title: String = title.into();
    let heading = ctx.style().text_styles.get(&egui::TextStyle::Heading).cloned().unwrap_or_else(|| FontId::proportional(20.0));
    let wide = ctx.fonts(|f| f.layout_no_wrap(title.clone(), heading.clone(), Color32::WHITE).size().x);
    // Room for the window's margins, the close button and a gap to the screen edges.
    let room = ctx.screen_rect().width() - 84.0;
    let size = if wide > room { (heading.size * room / wide).max(11.0) } else { heading.size };
    let window = egui::Window::new(RichText::new(title).size(size)).collapsible(false).resizable(false);
    // The on-screen keyboard is up (Android): move the dialog to the top, into the space
    // above it. Only its position changes: making it scroll here (0.4.11) wrapped its
    // contents in a new scroll area, which egui treats as new widgets, so the selected
    // field lost focus, the keyboard closed, the dialog moved back and the keyboard opened
    // again, over and over. The bottom inset is also the navigation bar, which is always
    // there: only a tall one is the keyboard.
    if insets[3] > ctx.screen_rect().height() * 0.2 {
        // A tall one moves up further, past the top, until its selected field shows.
        let shift = ctx.data(|d| d.get_temp::<f32>(Id::new(KEYBOARD_SHIFT_ID))).unwrap_or(0.0);
        return window.constrain(shift <= 0.0).anchor(Align2::CENTER_TOP, Vec2::new(0.0, insets[1] + 16.0 - shift));
    }
    if ctx.screen_rect().width() < NARROW_WIDTH {
        window.anchor(Align2::CENTER_TOP, Vec2::new(0.0, insets[1] + 16.0))
    } else {
        window.anchor(Align2::CENTER_CENTER, Vec2::ZERO)
    }
}

/// A dialog's content width: what it would like, or less on a narrow screen (leaving
/// room for the window's own margins and a gap to the screen edges).
pub(crate) fn dialog_width(ui: &egui::Ui, preferred: f32) -> f32 {
    preferred.min(ui.ctx().screen_rect().width() - 48.0).max(160.0)
}

/// Android: draw at a whole-number scale. egui places every glyph on the pixel grid, so
/// at a fractional density (2.625x on many Pixels) letters land up to half a pixel
/// apart and text looks uneven and fuzzy. Rounding the scale (2.625x -> 3x) keeps every
/// glyph sharp and evenly spaced, at the cost of the UI being slightly larger or smaller.
/// Also Settings › Text size (`scale`, 1.0 to 2.0) on every platform. Set only when what
/// it should be changes, so zooming with Ctrl +/− on desktop stays as the user left it.
fn apply_text_scale(ctx: &egui::Context, crisp: bool, scale: f32, applied: &mut Option<f32>) {
    let scale = scale.clamp(1.0, 2.0);
    // Android, and the web app on phones and tablets (fractional screen scales squeeze
    // the letters there). Desktop browsers keep their own zoom.
    let base = if cfg!(target_os = "android") || platform::web_touch_screen() {
        let Some(native) = ctx.native_pixels_per_point().filter(|p| *p > 0.0) else {
            return;
        };
        if crisp { native.round().max(1.0) / native } else { 1.0 }
    } else {
        1.0
    };
    let zoom = base * scale;
    if applied.is_none_or(|a| (a - zoom).abs() > 0.001) {
        ctx.set_zoom_factor(zoom);
        *applied = Some(zoom);
    }
}

/// egui's look, with text that meets WCAG AA contrast: normal text well above 4.5:1, and
/// faint text (dates, hints, details), which egui fades towards `weak_bg_fill`, still
/// above it. `showing`: a background picture is behind the panels.
fn readable_visuals(dark: bool, showing: bool) -> egui::Visuals {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let w = &mut v.widgets.noninteractive;
    if dark {
        w.fg_stroke.color = Color32::from_gray(190);
        w.weak_bg_fill = Color32::from_gray(100); // faint text: #919191
    } else {
        w.fg_stroke.color = Color32::from_gray(50);
        w.weak_bg_fill = Color32::from_gray(174); // faint text: #707070
        v.hyperlink_color = Color32::from_rgb(0x0A, 0x5F, 0xC2);
    }
    if showing {
        let p = v.panel_fill;
        v.panel_fill = Color32::TRANSPARENT;
        v.faint_bg_color = Color32::from_rgba_unmultiplied(p.r(), p.g(), p.b(), 220);
        // Text stays readable over any picture: normal text gets full contrast, and faint
        // text stays clearly lighter (dark theme) or darker (light theme) than the picture.
        let w = &mut v.widgets.noninteractive;
        if dark {
            w.fg_stroke.color = Color32::from_gray(235);
            w.weak_bg_fill = Color32::from_gray(150);
        } else {
            w.fg_stroke.color = Color32::from_gray(15);
            w.weak_bg_fill = Color32::from_gray(110);
        }
    }
    v
}

fn apply_theme(ctx: &egui::Context, theme: ThemeChoice) {
    ctx.set_theme(match theme {
        ThemeChoice::System => egui::ThemePreference::System,
        ThemeChoice::Light => egui::ThemePreference::Light,
        ThemeChoice::Dark => egui::ThemePreference::Dark,
    });
}

fn next_monday(today: NaiveDate) -> NaiveDate {
    today + Duration::days(7 - today.weekday().num_days_from_monday() as i64)
}

fn reminder_presets(now: NaiveDateTime, clock_24h: bool) -> Vec<(String, NaiveDateTime)> {
    let today = now.date();
    let nine = |d: NaiveDate| d.and_hms_opt(9, 0, 0).unwrap();
    let mut out = Vec::new();
    // "Later today": three hours from now, rounded up to the hour.
    let later = (now + Duration::hours(3)).with_minute(0).and_then(|t| t.with_second(0));
    if let Some(later) = later.filter(|l| l.date() == today) {
        out.push((tr("Later today").to_string(), later));
    }
    let tomorrow = nine(today + Duration::days(1));
    out.push((trf("Tomorrow {time}", &[("time", &format_time(tomorrow, clock_24h))]), tomorrow));
    out.push((tr("Next week").to_string(), nine(next_monday(today))));
    out
}

fn nav_row(ui: &mut egui::Ui, selected: bool, icon: &str, name: &str, count: usize) -> egui::Response {
    let touch = is_touch(ui);
    let (height, font, gap) = if touch { (48.0, 17.0, 40.0) } else { (30.0, 14.0, 34.0) };
    // Desktop rows can also be dragged (to reorder lists); on touch, dragging scrolls.
    let sense = if touch { Sense::click() } else { Sense::click_and_drag() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), sense);
    let vis = ui.visuals();
    if selected {
        ui.painter().rect_filled(rect, 6.0, vis.selection.bg_fill.gamma_multiply(0.45));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, vis.widgets.hovered.weak_bg_fill);
    }
    let color = if selected { vis.strong_text_color() } else { vis.text_color() };
    let icon_color = if selected { accent() } else { vis.weak_text_color() };
    let p = ui.painter();
    p.text(rect.left_center() + Vec2::new(12.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(font), icon_color);
    p.text(rect.left_center() + Vec2::new(gap, 0.0), Align2::LEFT_CENTER, name, FontId::proportional(font), color);
    if count > 0 {
        p.text(rect.right_center() - Vec2::new(12.0, 0.0), Align2::RIGHT_CENTER, count.to_string(), FontId::proportional(font - 2.0), vis.weak_text_color());
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub(crate) fn paint_check(painter: &egui::Painter, center: Pos2, radius: f32, done: bool, hovered: bool, vis: &egui::Visuals) {
    let check = |color: Color32| {
        let s = radius / 9.0;
        let a = center + Vec2::new(-4.0, 0.0) * s;
        let b = center + Vec2::new(-1.0, 3.5) * s;
        let c = center + Vec2::new(4.5, -3.5) * s;
        let stroke = Stroke::new(1.8 * s.max(0.8), color);
        painter.line_segment([a, b], stroke);
        painter.line_segment([b, c], stroke);
    };
    if done {
        painter.circle_filled(center, radius, ACCENT_FILL);
        check(Color32::WHITE);
    } else {
        let color = if hovered { accent() } else { vis.weak_text_color() };
        painter.circle_stroke(center, radius, Stroke::new(1.5_f32, color));
        if hovered {
            check(accent().gamma_multiply(0.7));
        }
    }
}

pub(crate) fn check_button(ui: &mut egui::Ui, done: bool, size: f32) -> egui::Response {
    // In touch mode the tap area grows to 44pt; the circle grows a little.
    let (hit, radius) = if is_touch(ui) { (size.max(44.0), size * 0.5) } else { (size, size * 0.42) };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(hit), Sense::click());
    paint_check(ui.painter(), rect.center(), radius, done, resp.hovered(), ui.visuals());
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if done { tr("Mark as not completed") } else { tr("Mark as completed") })
}

fn paint_star(ui: &egui::Ui, center: Pos2, important: bool, hovered: bool) {
    let (glyph, color) = if important {
        ("★", star())
    } else if hovered {
        ("★", star().gamma_multiply(0.5))
    } else {
        ("☆", ui.visuals().weak_text_color())
    };
    let size = if is_touch(ui) { 24.0 } else { 18.0 };
    ui.painter().text(center, Align2::CENTER_CENTER, glyph, FontId::proportional(size), color);
}

fn star_button(ui: &mut egui::Ui, important: bool) -> egui::Response {
    let hit = if is_touch(ui) { 44.0 } else { 24.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(hit), Sense::click());
    paint_star(ui, rect.center(), important, resp.hovered());
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if important { tr("Remove importance") } else { tr("Mark as important") })
}

/// A compact button with a mouse; a full-size, finger-friendly one in touch mode.
/// Icon-only buttons (✖, ⚙, ☰…): `.tip("Close")` shows the tooltip and is also the name
/// screen readers say, instead of the symbol's name.
pub(crate) trait Tip {
    fn tip(self, text: &str) -> Self;
}

impl Tip for egui::Response {
    fn tip(self, text: &str) -> Self {
        let enabled = self.enabled();
        let label = text.to_string();
        self.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &label));
        self.on_hover_text(text)
    }
}

pub(crate) fn small_btn(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    if is_touch(ui) {
        ui.button(text)
    } else {
        ui.small_button(text)
    }
}

/// Minimum height for text boxes: comfortable to tap in touch mode.
pub(crate) fn field_height(ui: &egui::Ui) -> Vec2 {
    Vec2::new(0.0, if is_touch(ui) { 44.0 } else { 0.0 })
}

pub(crate) fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    ui.add_space(6.0);
}

/// A sticky note found by the sidebar's search.
struct NoteHit {
    title: String,
    snippet: Option<String>,
    color: Color32,
    archived: bool,
    section: Option<String>,
}

/// One found sticky note: its colour, title and the matching line; click to open it.
fn note_hit_row(ui: &mut egui::Ui, hit: &NoteHit) -> egui::Response {
    let inner = egui::Frame::new().inner_margin(egui::Margin::symmetric(6, 5)).corner_radius(6).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, hit.color);
            ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0_f32, ui.visuals().weak_text_color().gamma_multiply(0.5)), egui::StrokeKind::Inside);
            ui.add(egui::Label::new(RichText::new(&hit.title).strong()).truncate().selectable(false));
            if let Some(section) = &hit.section {
                ui.add(egui::Label::new(RichText::new(section).weak().small()).selectable(false));
            }
            if hit.archived {
                ui.add(egui::Label::new(RichText::new(tr("🗄 Archived")).weak().small()).selectable(false));
            }
        });
        if let Some(snippet) = &hit.snippet {
            ui.add(egui::Label::new(RichText::new(snippet).weak()).wrap().selectable(false));
        }
    });
    let r = ui.interact(inner.response.rect, ui.id().with(("note_hit", &hit.title, inner.response.rect.min.y as i32)), Sense::click());
    if r.hovered() {
        ui.painter().rect_filled(inner.response.rect, 6.0, ui.visuals().widgets.hovered.weak_bg_fill.gamma_multiply(0.35));
    }
    r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr("Open on the Sticky notes page"))
}

pub(crate) fn section_header(ui: &mut egui::Ui, title: &str, count: usize) {
    ui.add_space(6.0);
    ui.label(RichText::new(format!("{title}   {count}")).strong().color(accent()));
}

pub(crate) fn empty_state(ui: &mut egui::Ui, icon: &str, msg: &str) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(icon).size(48.0).color(accent().gamma_multiply(0.6)));
        ui.add_space(8.0);
        ui.label(RichText::new(msg).weak());
    });
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Swipe {
    Right,
    Left,
}

/// Touch: a row swiped right (tick it off) or left (delete). Only a clearly sideways move
/// counts, and not one starting on one of the row's own buttons.
pub(crate) fn swipe(ui: &egui::Ui, rect: Rect, id: Uuid, on_controls: impl Fn(Pos2) -> bool) -> Option<Swipe> {
    if !is_touch(ui) {
        return None;
    }
    let swipe_id = Id::new(("task_swipe", id));
    let (down, origin, pos) = ui.input(|i| (i.pointer.primary_down(), i.pointer.press_origin(), i.pointer.interact_pos()));
    let started_here = origin.is_some_and(|o| rect.contains(o) && !on_controls(o));
    let threshold = (rect.width() * 0.35).max(90.0);
    if down && started_here {
        if let (Some(o), Some(p)) = (origin, pos) {
            let d = p - o;
            if d.x.abs() > 24.0 && d.x.abs() > d.y.abs() * 1.5 {
                ui.ctx().data_mut(|m| m.insert_temp(swipe_id, d.x));
            }
        }
    }
    let dx: f32 = ui.ctx().data(|m| m.get_temp(swipe_id))?;
    if down {
        // What the swipe will do, growing from the side it moves away from.
        let w = dx.abs().min(rect.width());
        let ready = dx.abs() >= threshold;
        let (strip, color, icon) = if dx > 0.0 {
            (Rect::from_min_size(rect.min, Vec2::new(w, rect.height())), Color32::from_rgb(0x2E, 0x9E, 0x5B), "✔")
        } else {
            (Rect::from_min_max(Pos2::new(rect.right() - w, rect.top()), rect.max), danger(), "🗑")
        };
        let color = if ready { color } else { color.gamma_multiply(0.6) };
        ui.painter().rect_filled(strip, 6.0, color);
        if w > 40.0 {
            ui.painter().text(strip.center(), Align2::CENTER_CENTER, icon, FontId::proportional(22.0), Color32::WHITE);
        }
        ui.ctx().request_repaint();
        return None;
    }
    ui.ctx().data_mut(|m| m.remove::<f32>(swipe_id));
    if dx >= threshold {
        Some(Swipe::Right)
    } else if dx <= -threshold {
        Some(Swipe::Left)
    } else {
        None
    }
}

/// Chores lists' icon: 🧹 where the device's own emojis draw it (egui's font doesn't have it).
fn chores_icon() -> &'static str {
    if crate::emoji::active() { "🧹" } else { "✔" }
}

#[allow(clippy::too_many_arguments)]
fn task_row(
    ui: &mut egui::Ui,
    store: &Store,
    t: &Task,
    view: View,
    show_list: bool,
    selected: bool,
    today: NaiveDate,
    expanded: bool,
    actions: &mut Vec<Action>,
    order: Option<&[Uuid]>,
) -> egui::Response {
    let vis = ui.visuals().clone();
    let weak = vis.weak_text_color();

    // Second line: list, My Day, steps, due date, reminder, repeat, note.
    let mut meta: Vec<(String, Color32)> = Vec::new();
    if show_list {
        meta.push((store.list_name(t.list_id).to_string(), weak));
    }
    // Chores: who does it (yours in blue), who did it, and when it was last done.
    let chores = store.is_chores(t.list_id);
    // Last in the line (after the due date, which matters more on a narrow screen).
    let mut last_done: Option<String> = None;
    if chores {
        let me = store.settings.my_name.trim();
        // You, as "you".
        let name_of = |n: &str| if !me.is_empty() && n.eq_ignore_ascii_case(me) { tr("you").to_string() } else { n.to_string() };
        if t.done {
            let by: Vec<String> = t.done_by_all().into_iter().map(name_of).collect();
            if !by.is_empty() {
                let by: Vec<&str> = by.iter().map(String::as_str).collect();
                meta.push((trf("✔ {name}", &[("name", &names_text(&by))]), weak));
            }
        } else {
            let who = t.assignees();
            if !who.is_empty() {
                let mine = !me.is_empty() && t.is_for(me);
                let turns = if t.take_turns { "  🔄" } else { "" };
                let away = store.lists.iter().find(|l| l.id == t.list_id).is_some_and(|l| who.iter().any(|w| l.is_away(w, today.max(t.due.unwrap_or(today)))));
                let away = if away { format!("  ({})", tr("away")) } else { String::new() };
                meta.push((format!("👤 {}{away}{turns}", names_text(&who)), if mine { accent() } else { weak }));
            } else if t.take_turns {
                meta.push(("🔄".into(), weak));
            }
            if let Some((at, by)) = store.last_done(t) {
                let when = ago(at.date(), today);
                let by: Vec<String> = by.into_iter().map(name_of).collect();
                last_done = Some(if by.is_empty() {
                    trf("Done {when}", &[("when", &when)])
                } else {
                    let by: Vec<&str> = by.iter().map(String::as_str).collect();
                    trf("Done {when} by {name}", &[("when", &when), ("name", &names_text(&by))])
                });
            }
        }
    }
    if view != View::MyDay && t.in_my_day(today) {
        meta.push((tr("☀ My Day").into(), weak));
    }
    if !t.steps.is_empty() {
        let n = t.steps.iter().filter(|s| s.done).count();
        meta.push((trf("{n} of {total} subtasks", &[("n", &n), ("total", &t.steps.len())]), weak));
    }
    // (The week view has it under its day.)
    if let Some(due) = t.due.filter(|_| view != View::Week || t.is_overdue(today)) {
        let color = if t.is_overdue(today) {
            danger()
        } else if due == today && !t.done {
            accent()
        } else {
            weak
        };
        let prefix = if t.is_overdue(today) { tr("Overdue, ") } else { "" };
        meta.push((format!("📅 {prefix}{}", relative_date(due, today)), color));
    }
    if let Some(r) = t.reminder {
        if !t.done && !t.reminder_fired {
            meta.push((format!("🔔 {}", format_time(r, store.settings.clock_24h)), weak));
        }
    }
    if t.recurrence != Recurrence::Never {
        let label = if (t.repeat_every > 1 && t.recurrence.has_interval()) || !t.repeat_weekdays().is_empty() { format!("🔁 {}", t.repeat_label()) } else { "🔁".into() };
        meta.push((label, weak));
    }
    if !t.notes.trim().is_empty() {
        meta.push((tr("📝 Note").into(), weak));
    }
    if let Some(text) = last_done {
        meta.push((text, weak));
    }

    // Touch mode: taller rows, bigger text, and 48pt tap areas for the circle and star.
    let touch = is_touch(ui);
    let (h_one, h_two, title_size, meta_size, hit, radius, inset, text_gap) = if touch {
        (56.0, 66.0, 17.0, 13.5, 48.0, 12.0, 28.0, 56.0)
    } else {
        (42.0, 52.0, 14.5, 11.5, 24.0, 9.5, 22.0, 44.0)
    };
    let height = if meta.is_empty() { h_one } else { h_two };
    // Desktop: open tasks can be dragged to arrange them ("My order"); on touch, dragging
    // scrolls, and the task's menu has Move up / down instead.
    let drags = order.is_some() || (view == View::Week && !t.done);
    let sense = if drags && !touch { Sense::click_and_drag() } else { Sense::click() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), sense);
    let bg = if selected {
        vis.selection.bg_fill.gamma_multiply(0.35)
    } else if resp.hovered() {
        vis.widgets.hovered.weak_bg_fill
    } else {
        vis.faint_bg_color
    };
    ui.painter().rect_filled(rect, 6.0, bg);
    // Chores that are overdue stand out: a red edge and a faint red wash.
    if chores && !t.done && t.is_overdue(today) {
        ui.painter().rect_filled(rect, 6.0, danger().gamma_multiply(0.10));
        let edge = Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + 4.0, rect.bottom()));
        ui.painter().rect_filled(edge, egui::CornerRadius { nw: 6, sw: 6, ne: 0, se: 0 }, danger());
    }

    // Interactive sub-areas registered after the row so they take priority over it.
    let check_rect = Rect::from_center_size(Pos2::new(rect.left() + inset, rect.center().y), Vec2::splat(hit));
    let check = ui.interact(check_rect, Id::new(("check", t.id)), Sense::click());
    let star_rect = Rect::from_center_size(Pos2::new(rect.right() - inset, rect.center().y), Vec2::splat(hit));
    let star = ui.interact(star_rect, Id::new(("star", t.id)), Sense::click());
    // Subtasks: a ▸ / ▾ toggle beside the star shows them under the task.
    let expand = (!t.steps.is_empty()).then(|| {
        let r = Rect::from_center_size(Pos2::new(star_rect.left() - hit / 2.0 - 2.0, rect.center().y), Vec2::splat(hit));
        let resp = ui.interact(r, Id::new(("expand", t.id)), Sense::click());
        // The icon fills the rect it's given: draw it small inside the larger tap area.
        let mut icon = resp.clone();
        icon.rect = Rect::from_center_size(r.center(), Vec2::splat(if touch { 16.0 } else { 12.0 }));
        egui::collapsing_header::paint_default_icon(ui, if expanded { 1.0 } else { 0.0 }, &icon);
        resp
    });

    paint_check(ui.painter(), check_rect.center(), radius, t.done, check.hovered(), &vis);
    paint_star(ui, star_rect.center(), t.important, star.hovered());
    // What screen readers say for the row and its parts (they're drawn by RustDo, not egui).
    let spoken: String = std::iter::once(t.label()).chain(meta.iter().map(|(m, _)| m.clone())).collect::<Vec<_>>().join(", ");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &spoken));
    check.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, t.done, trf("Done: {title}", &[("title", &t.title)])));
    star.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, t.important, tr("Important")));
    if let Some(e) = &expand {
        e.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, expanded, tr("Subtasks")));
    }

    let text_left = rect.left() + text_gap;
    // Touch: a ≡ handle to drag the task up or down (dragging anywhere else on the row
    // scrolls the list, as usual on a phone). Moving a task switches to "My order".
    let handle = (touch && drags).then(|| {
        let left = expand.as_ref().map_or(star_rect.left(), |e| e.rect.left());
        let r = Rect::from_center_size(Pos2::new(left - hit * 0.4 - 2.0, rect.center().y), Vec2::new(hit * 0.8, hit));
        let resp = ui.interact(r, Id::new(("task_handle", t.id)), Sense::drag());
        let color = if resp.dragged() { accent() } else { weak };
        for dy in [-5.0, 0.0, 5.0] {
            let y = r.center().y + dy;
            ui.painter().hline((r.center().x - 8.0)..=(r.center().x + 8.0), y, Stroke::new(2.0_f32, color));
        }
        if resp.drag_started() {
            ui.ctx().data_mut(|d| d.insert_temp(Id::new(("task_drag", view)), t.id));
        }
        resp
    });
    let right_edge = handle
        .as_ref()
        .map(|h| h.rect.left())
        .or_else(|| expand.as_ref().map(|e| e.rect.left()))
        .unwrap_or(star_rect.left());
    let text_width = (right_edge - 8.0 - text_left).max(10.0);

    let mut title_job = LayoutJob::single_section(
        t.label(),
        TextFormat {
            font_id: FontId::proportional(title_size),
            color: if t.done { weak } else { vis.text_color() },
            strikethrough: if t.done { Stroke::new(1.0_f32, weak) } else { Stroke::NONE },
            ..Default::default()
        },
    );
    title_job.wrap = TextWrapping::truncate_at_width(text_width);
    let title = ui.fonts(|f| f.layout_job(title_job));

    if meta.is_empty() {
        let pos = Pos2::new(text_left, rect.center().y - title.size().y / 2.0);
        ui.painter().galley(pos, title, vis.text_color());
    } else {
        let mut job = LayoutJob::default();
        for (i, (text, color)) in meta.into_iter().enumerate() {
            if i > 0 {
                job.append("  ·  ", 0.0, TextFormat { font_id: FontId::proportional(meta_size), color: weak, ..Default::default() });
            }
            job.append(&text, 0.0, TextFormat { font_id: FontId::proportional(meta_size), color, ..Default::default() });
        }
        job.wrap = TextWrapping::truncate_at_width(text_width);
        let meta_galley = ui.fonts(|f| f.layout_job(job));
        let total = title.size().y + 3.0 + meta_galley.size().y;
        let top = rect.center().y - total / 2.0;
        let title_h = title.size().y;
        ui.painter().galley(Pos2::new(text_left, top), title, vis.text_color());
        ui.painter().galley(Pos2::new(text_left, top + title_h + 3.0), meta_galley, weak);
    }

    // Touch: swipe the row right to tick it off, left to delete (both with Undo).
    let on_controls = |p: Pos2| {
        check_rect.contains(p) || star_rect.contains(p) || handle.as_ref().is_some_and(|h| h.rect.contains(p)) || expand.as_ref().is_some_and(|e| e.rect.contains(p))
    };
    match swipe(ui, rect, t.id, on_controls) {
        Some(Swipe::Right) if !t.done => actions.push(Action::SwipeDone(t.id)),
        Some(Swipe::Left) => actions.push(Action::Delete(t.id)),
        _ => {}
    }

    let expand_clicked = expand.is_some_and(|e| {
        e.on_hover_text(if expanded { tr("Hide subtasks") } else { tr("Show subtasks") }).on_hover_cursor(CursorIcon::PointingHand).clicked()
    });
    if expand_clicked {
        actions.push(Action::ToggleExpand(t.id));
    } else if check.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.push(Action::ToggleDone(t.id));
    } else if star.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.push(Action::ToggleImportant(t.id));
    } else if resp.clicked() {
        actions.push(Action::Select(t.id));
    }

    resp.context_menu(|ui| {
        let my_day = if t.in_my_day(today) { tr("☀  Remove from My Day") } else { tr("☀  Add to My Day") };
        if ui.button(my_day).clicked() {
            actions.push(Action::ToggleMyDay(t.id));
            ui.close_menu();
        }
        if view == View::Week {
            week::move_menu(ui, t, today, actions);
        }
        let imp = if t.important { tr("☆  Remove importance") } else { tr("★  Mark as important") };
        if ui.button(imp).clicked() {
            actions.push(Action::ToggleImportant(t.id));
            ui.close_menu();
        }
        if ui.button(tr("+  Add a subtask")).clicked() {
            actions.push(Action::ToggleExpand(t.id));
            ui.ctx().data_mut(|d| d.insert_temp(Id::new(("focus_subtask", t.id)), true));
            ui.close_menu();
        }
        let done = if t.done { tr("○  Mark as not completed") } else { tr("✔  Mark as completed") };
        if ui.button(done).clicked() {
            actions.push(Action::ToggleDone(t.id));
            ui.close_menu();
        }
        // Chores: who does it, without opening the details. Ticking several people makes it a
        // shared chore; the menu stays open while you pick.
        if store.is_chores(t.list_id) && !t.done {
            ui.menu_button(tr("👤  Who"), |ui| who_menu(ui, t, &store.people(t.list_id), store.settings.my_name.trim(), actions));
        }
        if let Some(ids) = order {
            if let Some(i) = ids.iter().position(|x| *x == t.id) {
                ui.separator();
                for (show, label, to) in [
                    (i > 0, tr("⬆  Move up"), i.saturating_sub(1)),
                    (i + 1 < ids.len(), tr("⬇  Move down"), i + 1),
                    (i > 1, tr("⬆  Move to top"), 0),
                ] {
                    if show && ui.button(label).on_hover_text(tr("Switches the list to “My order”")).clicked() {
                        actions.push(Action::MoveTask(ids.to_vec(), t.id, to));
                        ui.close_menu();
                    }
                }
            }
        }
        // Move to another list (on a computer you can also drag the task onto a list).
        if store.lists.len() > 1 {
            ui.menu_button(tr("➡  Move to list"), |ui| {
                for l in store.lists.iter().filter(|l| l.id != t.list_id) {
                    if ui.button(&l.name).clicked() {
                        actions.push(Action::MoveToList(t.id, l.id));
                        ui.close_menu();
                    }
                }
            });
        }
        if notes::AVAILABLE && ui.button(tr("📝  Turn into a sticky note")).on_hover_text(tr("Subtasks become a checklist")).clicked() {
            actions.push(Action::ToNote(t.id));
            ui.close_menu();
        }
        ui.separator();
        if ui.button(RichText::new(tr("🗑  Delete task")).color(danger())).clicked() {
            actions.push(Action::Delete(t.id));
            ui.close_menu();
        }
    });
    resp
}

/// Version, system, paths and the end of each log: what's needed to look into a problem.
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
fn diagnostic_report() -> String {
    let mut out = format!("RustDo diagnostic info\n{}\n", diagnostics::system_summary());
    for role in ["rustdo", "companion"] {
        let Some(path) = diagnostics::log_path(role) else { continue };
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        let tail = &lines[lines.len().saturating_sub(60)..];
        out.push_str(&format!("\n--- {} (last {} lines) ---\n{}\n", path.display(), tail.len(), tail.join("\n")));
    }
    out
}

/// Android: version, device and RustDo's recent log lines. Android lets an app read its
/// own log entries, which also covers the previous run (e.g. one that got stuck).
#[cfg(target_os = "android")]
fn android_diagnostic_report() -> String {
    let prop = |name: &str| {
        std::process::Command::new("getprop")
            .arg(name)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let mut out = format!(
        "RustDo diagnostic info\nversion {} · Android {} (API {}) · {} {}\n",
        update::CURRENT_VERSION,
        prop("ro.build.version.release"),
        prop("ro.build.version.sdk"),
        prop("ro.product.manufacturer"),
        prop("ro.product.model"),
    );
    match std::process::Command::new("logcat").args(["-d", "-v", "time", "-t", "500"]).output() {
        Ok(o) => {
            out.push_str("\n--- log (last 500 lines) ---\n");
            out.push_str(&String::from_utf8_lossy(&o.stdout));
        }
        Err(e) => out.push_str(&format!("\n(couldn't read the log: {e})\n")),
    }
    out
}

/// Flick scrolling on touch screens. When a finger lifts, egui-winit (Android) and eframe's
/// web backend send the release and `PointerGone` in the same frame; `PointerGone` clears
/// the pointer's movement history, so the release velocity comes out as zero and scroll
/// areas stop dead instead of gliding on. Here the `PointerGone` that follows a release is
/// held back to the next frame (dropped if a new press comes first). Returns whether one
/// was held back (the caller asks for that next frame).
fn hold_back_pointer_gone(events: &mut Vec<egui::Event>, held: &mut bool) -> bool {
    let pressed = events.iter().any(|e| matches!(e, egui::Event::PointerButton { pressed: true, .. }));
    if std::mem::take(held) && !pressed {
        events.insert(0, egui::Event::PointerGone);
    }
    let Some(release) = events.iter().position(|e| matches!(e, egui::Event::PointerButton { pressed: false, .. })) else {
        return false;
    };
    let Some(gone) = events.iter().skip(release + 1).position(|e| matches!(e, egui::Event::PointerGone)) else {
        return false;
    };
    // Only when nothing presses again after the release in this frame.
    if events.iter().skip(release + 1).any(|e| matches!(e, egui::Event::PointerButton { pressed: true, .. })) {
        return false;
    }
    events.remove(release + 1 + gone);
    *held = true;
    true
}

/// A task's subtasks under its row in the list: tick them off, or add more.
/// A chore subtask's 👤 Who menu: anyone, or one of the people in the list.
/// "Alex", "Alex & Sam", "Alex, Sam & Jo".
pub(crate) fn names_text(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => trf("{names} & {last}", &[("names", &rest.join(", ")), ("last", last)]),
    }
}

/// A chore's "👤 Who" menu (from its row): anyone, a tick for each person, or a new name.
fn who_menu(ui: &mut egui::Ui, t: &Task, people: &[String], me: &str, actions: &mut Vec<Action>) {
    if ui.selectable_label(t.assignees().is_empty(), tr("Anyone")).clicked() {
        actions.push(Action::WhoAnyone(t.id));
        ui.close_menu();
    }
    for p in people {
        let on = t.is_for(p);
        let name = if !me.is_empty() && p.eq_ignore_ascii_case(me) { trf("{name} (you)", &[("name", p)]) } else { p.clone() };
        if ui.selectable_label(on, format!("{}  {name}", if on { "✔" } else { "    " })).clicked() {
            actions.push(Action::WhoToggle(t.id, p.clone()));
        }
    }
    ui.separator();
    let id = Id::new(("who_menu_new", t.id));
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text(tr("Someone else…")).desired_width(140.0));
    menu_keyboard_room(ui, &r);
    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !text.trim().is_empty() {
        if !t.is_for(&text) {
            actions.push(Action::WhoToggle(t.id, text.trim().to_string()));
        }
        ui.ctx().data_mut(|d| d.remove_temp::<String>(id));
    } else {
        ui.ctx().data_mut(|d| d.insert_temp(id, text));
    }
}

fn step_who_menu(ui: &mut egui::Ui, task: Uuid, step: &Step, turns: bool, people: &[String], me: &str, actions: &mut Vec<Action>) {
    // The chore takes turns: this part can move on with it, or stay with its person.
    let who = step.assignees();
    if turns && !who.is_empty() {
        let mut on = !step.stays;
        let next = crate::model::next_people_for(people, &who);
        let tip = match (&next, on) {
            (Some(n), true) => trf("Next time: {name}", &[("name", &names_text(&n.iter().map(String::as_str).collect::<Vec<_>>()))]),
            _ => tr("Stays with the same person each time").to_string(),
        };
        if ui.checkbox(&mut on, tr("🔄  Take turns")).on_hover_text(tip).changed() {
            actions.push(Action::StepTurns(task, step.id, on));
        }
        ui.separator();
    }
    if ui.selectable_label(who.is_empty(), tr("Anyone")).clicked() {
        actions.push(Action::StepWho(task, step.id, None));
        ui.close_menu();
    }
    // A tick for each person: several can share a part. The menu stays open while you pick.
    for p in people {
        let label = if !me.is_empty() && p.eq_ignore_ascii_case(me) { trf("{name} (you)", &[("name", p)]) } else { p.clone() };
        let on = step.is_for(p);
        if ui.selectable_label(on, format!("{}  {label}", if on { "✔" } else { "    " })).clicked() {
            actions.push(Action::StepWhoToggle(task, step.id, p.clone()));
        }
    }
    // A new name, typed here.
    let key = Id::new(("step_who_new", step.id));
    let mut text: String = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
    let field = ui.horizontal(|ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text(tr("Someone else…")).desired_width(120.0));
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if (enter || ui.add_enabled(!text.trim().is_empty(), egui::Button::new(tr("Add"))).clicked()) && !text.trim().is_empty() {
            if !step.is_for(&text) {
                actions.push(Action::StepWhoToggle(task, step.id, text.trim().to_string()));
            }
            text.clear();
        }
        r
    });
    menu_keyboard_room(ui, &field.inner);
    ui.ctx().data_mut(|d| d.insert_temp(key, text));
}

/// A chore subtask's label: who ticked it off, or who does it (yours in blue). When the chore
/// takes turns (`turns`: everyone in the list), also who's next: "👤 Sam 🔄 Jo".
fn step_who_label(step: &Step, me: &str, turns: Option<&[String]>, weak: Color32) -> Option<(String, Color32)> {
    let is_me = |n: &str| !me.is_empty() && n.eq_ignore_ascii_case(me);
    if step.done {
        let by: Vec<&str> = step.done_by_all().into_iter().map(|b| if is_me(b) { tr("you") } else { b }).collect();
        if by.is_empty() {
            return None;
        }
        Some((format!("✔ {}", names_text(&by)), weak))
    } else {
        let who = step.assignees();
        if who.is_empty() {
            return None;
        }
        let next = turns.filter(|_| !step.stays).and_then(|people| crate::model::next_people_for(people, &who));
        let label = match next {
            Some(n) => format!("👤 {} 🔄 {}", names_text(&who), names_text(&n.iter().map(String::as_str).collect::<Vec<_>>())),
            None => format!("👤 {}", names_text(&who)),
        };
        Some((label, if who.iter().any(|w| is_me(w)) { accent() } else { weak }))
    }
}

fn subtask_rows(ui: &mut egui::Ui, t: &Task, input: &mut String, chores: Option<(&[String], &str)>, actions: &mut Vec<Action>) {
    let vis = ui.visuals().clone();
    let weak = vis.weak_text_color();
    let touch = is_touch(ui);
    let (indent, line_h, radius, size) = if touch { (56.0, 44.0, 9.0, 15.5) } else { (44.0, 28.0, 7.0, 13.5) };
    // One subtask at a time can be edited right here: (subtask, text so far).
    let edit_key = Id::new("step_edit");
    let before: Option<(Uuid, String)> = ui.ctx().data(|d| d.get_temp(edit_key));
    let mut editing = before.clone();
    let drag_key = Id::new(("step_drag", t.id));
    let mut rows: Vec<(Uuid, Rect)> = Vec::new();
    let last = t.steps.len().saturating_sub(1);
    for (i, step) in t.steps.iter().enumerate() {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), line_h), Sense::click());
        let center = Pos2::new(rect.left() + indent, rect.center().y);
        // Registered after the row, so they take its clicks: tick it off, or drag it.
        let check = ui.interact(Rect::from_center_size(center, Vec2::splat(line_h)), Id::new(("step_check", step.id)), Sense::click());
        check.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, step.done, &step.title));
        let handle_rect = Rect::from_center_size(Pos2::new(rect.right() - if touch { 22.0 } else { 14.0 }, rect.center().y), Vec2::new(if touch { 40.0 } else { 24.0 }, line_h));
        step_handle(ui, handle_rect, drag_key, step.id, touch || resp.hovered());
        paint_check(ui.painter(), center, radius, step.done, check.hovered(), &vis);
        if check
            .on_hover_text(if step.done { tr("Mark as not done") } else { tr("Mark as done") })
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            actions.push(Action::ToggleStep(t.id, step.id));
        }
        let left = center.x + radius + 10.0;
        // Chores: who does it (or did it), just before the drag handle.
        let mut text_right = handle_rect.left() - 4.0;
        if let Some((people, me)) = chores {
            if let Some((label, color)) = step_who_label(step, me, t.take_turns.then_some(people), weak) {
                let galley = ui.fonts(|f| f.layout_no_wrap(label, FontId::proportional(size - 1.5), color));
                let w = galley.size().x;
                let at = Pos2::new(text_right - w - 4.0, rect.center().y - galley.size().y / 2.0);
                ui.painter().galley(at, galley, color);
                text_right = at.x - 8.0;
            }
        }
        let field_id = Id::new(("step_field", step.id));
        if let Some((_, text)) = editing.as_mut().filter(|(id, _)| *id == step.id) {
            let text_rect = Rect::from_min_max(Pos2::new(left - 4.0, rect.top() + 2.0), Pos2::new(text_right, rect.bottom() - 2.0));
            let r = ui.put(
                text_rect,
                egui::TextEdit::singleline(text).id(field_id).font(FontId::proportional(size)).vertical_align(Align::Center).desired_width(text_rect.width()),
            );
            crate::textmenu::text_menu(&r, text);
            // Just opened: the cursor goes in (egui only focuses a box that's on screen).
            let opened = ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new("step_edit_open"))).unwrap_or(false);
            if opened {
                r.request_focus();
            } else if !r.has_focus() {
                // Enter or a click elsewhere keeps the change; Esc (or Back) drops it, and
                // an emptied subtask keeps its old name. (Also when the box was hidden
                // while open, e.g. the subtasks were folded away.)
                let keep = !ui.input(|i| i.key_pressed(Key::Escape));
                if keep && !text.trim().is_empty() && text.trim() != step.title {
                    actions.push(Action::RenameStep(t.id, step.id, text.trim().to_string()));
                }
                editing = None;
            }
        } else {
            let mut job = LayoutJob::single_section(
                step.title.clone(),
                TextFormat {
                    font_id: FontId::proportional(size),
                    color: if step.done { weak } else { vis.text_color() },
                    strikethrough: if step.done { Stroke::new(1.0_f32, weak) } else { Stroke::NONE },
                    ..Default::default()
                },
            );
            job.wrap = TextWrapping::truncate_at_width((text_right - 4.0 - left).max(10.0));
            let galley = ui.fonts(|f| f.layout_job(job));
            ui.painter().galley(Pos2::new(left, rect.center().y - galley.size().y / 2.0), galley, vis.text_color());
            let tip = if touch { tr("Tap to edit") } else { tr("Click to edit") };
            let resp = resp.on_hover_text(tip).on_hover_cursor(CursorIcon::Text);
            let mut start_edit = resp.clicked();
            resp.context_menu(|ui| {
                if ui.button(tr("✏  Edit")).clicked() {
                    start_edit = true;
                    ui.close_menu();
                }
                if let Some((people, me)) = chores {
                    ui.menu_button(tr("👤  Who"), |ui| step_who_menu(ui, t.id, step, t.take_turns, people, me, actions));
                }
                if i > 0 && ui.button(tr("⬆  Move up")).clicked() {
                    actions.push(Action::MoveStep(t.id, step.id, i - 1));
                    ui.close_menu();
                }
                if i < last && ui.button(tr("⬇  Move down")).clicked() {
                    actions.push(Action::MoveStep(t.id, step.id, i + 1));
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(RichText::new(tr("🗑  Delete subtask")).color(danger())).clicked() {
                    actions.push(Action::DeleteStep(t.id, step.id));
                    ui.close_menu();
                }
            });
            if start_edit {
                editing = Some((step.id, step.title.clone()));
                ui.ctx().data_mut(|d| d.insert_temp(Id::new("step_edit_open"), true));
                ui.ctx().request_repaint();
            }
        }
        rows.push((step.id, rect));
    }
    if let Some((step, to)) = step_drop(ui, drag_key, &rows) {
        actions.push(Action::MoveStep(t.id, step, to));
    }
    if editing != before {
        ui.ctx().data_mut(|d| match &editing {
            Some(e) => d.insert_temp(edit_key, e.clone()),
            None => d.remove::<(Uuid, String)>(edit_key),
        });
    }
    // "Add a subtask" under them, laid out from the right like the details panel's.
    let field_id = Id::new(("list_subtask", t.id));
    let focus_flag = Id::new(("focus_subtask", t.id));
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(focus_flag)).unwrap_or(false) {
        ui.memory_mut(|m| m.request_focus(field_id));
    }
    ui.horizontal(|ui| {
        ui.add_space(indent - radius - 4.0);
        let has_text = !input.trim().is_empty();
        let mut add = false;
        let mut enter = false;
        let mut lost = false;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // ✖ folds the box (and the subtasks) away.
            let tip = if t.steps.is_empty() { tr("Done adding subtasks") } else { tr("Hide subtasks") };
            if small_btn(ui, "✖").tip(tip).clicked() {
                actions.push(Action::ToggleExpand(t.id));
            }
            add = has_text && ui.small_button(tr("Add")).clicked();
            let r = ui.add(
                egui::TextEdit::singleline(input)
                    .id(field_id)
                    .hint_text(tr("+ Add a subtask (Enter after each)"))
                    .min_size(field_height(ui))
                    .vertical_align(Align::Center)
                    .desired_width(ui.available_width()),
            );
            crate::textmenu::text_menu(&r, input);
            enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            lost = r.lost_focus();
        });
        if (add || enter) && !input.trim().is_empty() {
            actions.push(Action::AddStep(t.id, std::mem::take(input)));
            ui.memory_mut(|m| m.request_focus(field_id));
        } else if lost && t.steps.is_empty() && input.trim().is_empty() {
            // Opened from "Add a subtask" in the menu but left empty: fold it away again.
            actions.push(Action::ToggleExpand(t.id));
        }
    });
    ui.add_space(4.0);
}

/// A ≡ handle to drag a subtask up or down; `key` remembers which one is being dragged.
fn step_handle(ui: &mut egui::Ui, rect: Rect, key: Id, step: Uuid, show: bool) -> egui::Response {
    let resp = ui.interact(rect, Id::new(("step_handle", step)), Sense::drag());
    let dragging = ui.ctx().data(|d| d.get_temp::<Uuid>(key)) == Some(step);
    if show || resp.hovered() || dragging {
        let color = if dragging || resp.hovered() { accent() } else { ui.visuals().weak_text_color() };
        let c = rect.center();
        for dy in [-4.0, 0.0, 4.0] {
            ui.painter().hline((c.x - 6.0)..=(c.x + 6.0), c.y + dy, Stroke::new(1.5_f32, color));
        }
    }
    if resp.drag_started() {
        ui.ctx().data_mut(|d| d.insert_temp(key, step));
    }
    resp.on_hover_cursor(CursorIcon::Grab).on_hover_text(tr("Drag to reorder"))
}

/// While a subtask is dragged by its handle: a line where it will go, and on release the
/// subtask and its new place among `rows`.
fn step_drop(ui: &egui::Ui, key: Id, rows: &[(Uuid, Rect)]) -> Option<(Uuid, usize)> {
    let dragged = ui.ctx().data(|d| d.get_temp::<Uuid>(key))?;
    let (pointer, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.primary_down()));
    if released {
        ui.ctx().data_mut(|d| d.remove::<Uuid>(key));
    }
    let pos = pointer?;
    if !rows.iter().any(|(id, _)| *id == dragged) {
        return None;
    }
    let others: Vec<&(Uuid, Rect)> = rows.iter().filter(|(id, _)| *id != dragged).collect();
    let to = others.iter().filter(|(_, r)| r.center().y < pos.y).count();
    let y = match others.get(to) {
        Some((_, r)) => r.top(),
        None => others.last().map_or(pos.y, |(_, r)| r.bottom()),
    };
    ui.painter().hline(rows[0].1.x_range(), y, Stroke::new(2.5_f32, accent()));
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    released.then_some((dragged, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Screen readers get a name for every part of a task row (drawn by RustDo itself).
    #[test]
    fn task_rows_have_names_for_screen_readers() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut store = Store::new();
        let now = Local::now().naive_local();
        let list = store.default_list;
        let id = store.add_task("Water the plants", View::List(list), now).unwrap();
        store.task_mut(id).unwrap().steps = vec![Step::new("Fern")];
        let t = store.task(id).unwrap().clone();
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))), ..Default::default() };
        let out = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut actions = Vec::new();
                task_row(ui, &store, &t, View::List(list), false, false, now.date(), true, &mut actions, None);
                subtask_rows(ui, &t, &mut String::new(), None, &mut actions);
                let _ = small_btn(ui, "✖").tip("Close");
            });
        });
        let update = out.platform_output.accesskit_update.expect("accesskit update");
        let labels: Vec<(egui::accesskit::Role, String, Option<egui::accesskit::Toggled>)> = update
            .nodes
            .iter()
            .filter_map(|(_, n)| n.label().map(|l| (n.role(), l.to_string(), n.toggled())))
            .collect();
        let has = |role: egui::accesskit::Role, label: &str| labels.iter().any(|(r, l, _)| *r == role && l == label);
        assert!(labels.iter().any(|(r, l, _)| *r == egui::accesskit::Role::Button && l.starts_with("Water the plants")), "{labels:?}");
        assert!(has(egui::accesskit::Role::CheckBox, "Done: Water the plants"), "{labels:?}");
        assert!(has(egui::accesskit::Role::CheckBox, "Important"), "{labels:?}");
        assert!(has(egui::accesskit::Role::CheckBox, "Fern"), "{labels:?}");
        assert!(has(egui::accesskit::Role::Button, "Close"), "the ✖ is read as Close: {labels:?}");
    }

    /// Subtasks in the list: click one's text, type, and Enter renames it; Esc drops the
    /// change; an emptied one keeps its name.
    #[test]
    fn subtasks_edit_in_the_list() {
        let ctx = egui::Context::default();
        let mut t = Task::new("Trip", Uuid::new_v4(), Local::now().naive_local());
        t.steps = vec![Step::new("Tickets"), Step::new("Hotel")];
        let mut input = String::new();
        let mut frame = |events: Vec<egui::Event>| {
            let mut actions = Vec::new();
            let raw = egui::RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| subtask_rows(ui, &t, &mut input, None, &mut actions));
            });
            actions
        };
        // Second subtask's text (rows are 28 high on a desktop, from the panel's margin).
        let at = Pos2::new(120.0, 8.0 + 28.0 + 14.0);
        let click = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        let renamed = |actions: &[Action]| {
            actions.iter().find_map(|a| match a {
                Action::RenameStep(_, step, title) => Some((*step, title.clone())),
                _ => None,
            })
        };
        frame(vec![]);
        assert!(frame(vec![egui::Event::PointerMoved(at), click(true), click(false)]).is_empty(), "no tick-off from the text");
        frame(vec![]);
        frame(vec![egui::Event::Text(" (booked)".into())]);
        let actions = frame(vec![key(Key::Enter)]);
        assert_eq!(renamed(&actions), Some((t.steps[1].id, "Hotel (booked)".into())));

        // Esc drops the change.
        frame(vec![egui::Event::PointerMoved(at), click(true), click(false)]);
        frame(vec![]);
        frame(vec![egui::Event::Text("!".into())]);
        assert_eq!(renamed(&frame(vec![key(Key::Escape)])), None);

        // Emptied: keeps its name.
        frame(vec![egui::Event::PointerMoved(at), click(true), click(false)]);
        frame(vec![]);
        for _ in 0..6 {
            frame(vec![key(Key::Backspace)]);
        }
        assert_eq!(renamed(&frame(vec![key(Key::Enter)])), None);
    }

    /// A flick on a scroll area at 60 frames a second, with the release and PointerGone in
    /// the same frame as the backends send them. Returns how far it scrolled after the
    /// finger lifted.
    fn glide_after_flick(fix: bool) -> f32 {
        let ctx = egui::Context::default();
        let mut held = false;
        let mut offset = 0.0;
        let mut at_release = 0.0;
        let frames: Vec<Vec<egui::Event>> = {
            let button = |pressed, y: f32| egui::Event::PointerButton {
                pos: Pos2::new(100.0, y),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            // A few frames first: the scroll area has to exist before the finger lands.
            let mut f = vec![vec![], vec![], vec![egui::Event::PointerMoved(Pos2::new(100.0, 500.0)), button(true, 500.0)]];
            for i in 1..=10 {
                f.push(vec![egui::Event::PointerMoved(Pos2::new(100.0, 500.0 - 30.0 * i as f32))]);
            }
            f.push(vec![button(false, 200.0), egui::Event::PointerGone]);
            f.extend((0..30).map(|_| vec![]));
            f
        };
        for (n, mut events) in frames.into_iter().enumerate() {
            if fix {
                hold_back_pointer_gone(&mut events, &mut held);
            }
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 600.0))),
                time: Some(n as f64 / 60.0),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let out = egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                        for i in 0..200 {
                            ui.add(egui::Label::new(format!("Row {i}")).selectable(false));
                        }
                    });
                    offset = out.state.offset.y;
                });
            });
            if n == 13 {
                at_release = offset;
            }
        }
        offset - at_release
    }

    #[test]
    fn a_flick_keeps_scrolling_after_the_finger_lifts() {
        let without = glide_after_flick(false);
        let with = glide_after_flick(true);
        assert!(without < 1.0, "egui alone stops dead: {without}");
        assert!(with > 50.0, "with the fix it glides on: {with}");
    }

    #[test]
    fn a_lifted_finger_keeps_its_velocity_for_one_frame() {
        let button = |pressed| egui::Event::PointerButton {
            pos: Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let release = || button(false);
        let press = || button(true);
        let is_gone = |e: &egui::Event| matches!(e, egui::Event::PointerGone);
        let mut held = false;

        // The release frame: PointerGone is held back.
        let mut frame = vec![release(), egui::Event::PointerGone];
        assert!(hold_back_pointer_gone(&mut frame, &mut held));
        assert!(!frame.iter().any(is_gone) && held);
        // Next frame: it arrives, first.
        let mut frame = vec![];
        assert!(!hold_back_pointer_gone(&mut frame, &mut held));
        assert!(is_gone(&frame[0]) && !held);

        // A new touch before then: the held-back one is dropped.
        let mut frame = vec![release(), egui::Event::PointerGone];
        hold_back_pointer_gone(&mut frame, &mut held);
        let mut frame = vec![press()];
        hold_back_pointer_gone(&mut frame, &mut held);
        assert!(!frame.iter().any(is_gone) && !held);

        // A mouse leaving the window (no release): untouched.
        let mut frame = vec![egui::Event::PointerGone];
        assert!(!hold_back_pointer_gone(&mut frame, &mut held));
        assert!(is_gone(&frame[0]));
    }

    /// Rounds to the nearest 16-bit float (11 significant bits), as a `mediump` GPU does.
    fn to_f16(x: f32) -> f32 {
        if x == 0.0 {
            return 0.0;
        }
        let step = 2f32.powi(x.abs().log2().floor() as i32 - 10);
        (x / step).round() * step
    }

    /// Worst error, in texels, of a texture coordinate across an atlas of this width
    /// (sampled at every glyph-edge-like position, including ones between texels).
    fn worst_texel_error(width: usize) -> f32 {
        (0..width * 4)
            .map(|i| {
                let u = i as f32 / 4.0 / width as f32;
                (to_f16(u) - u).abs() * width as f32
            })
            .fold(0.0, f32::max)
    }

    #[test]
    fn atlas_is_capped_for_16_bit_texture_coordinates() {
        assert_eq!(capped_texture_side(Some(16384)), Some(MAX_ATLAS_SIDE));
        assert_eq!(capped_texture_side(Some(1024)), Some(1024));
        assert_eq!(capped_texture_side(None), Some(MAX_ATLAS_SIDE));
        // The bug: on a 16384 px atlas letters were sampled several texels off.
        assert!(worst_texel_error(16384) >= 4.0);
        // The fix: within half a texel, i.e. inside the 1 px padding between glyphs.
        assert!(worst_texel_error(MAX_ATLAS_SIDE) <= 0.5);
    }
}

/// WCAG AA contrast for RustDo's colours, in both themes.
#[cfg(test)]
mod contrast {
    use super::*;

    fn luminance(c: Color32) -> f64 {
        let f = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    /// A (premultiplied) colour drawn over an opaque one.
    fn over(fg: Color32, bg: Color32) -> Color32 {
        let a = fg.a() as f32 / 255.0;
        let m = |f: u8, b: u8| (f as f32 + b as f32 * (1.0 - a)).round().min(255.0) as u8;
        Color32::from_rgb(m(fg.r(), bg.r()), m(fg.g(), bg.g()), m(fg.b(), bg.b()))
    }

    fn ratio(a: Color32, b: Color32) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn colours_meet_wcag_aa() {
        for dark in [true, false] {
            DARK_THEME.store(dark, std::sync::atomic::Ordering::Relaxed);
            let v = readable_visuals(dark, false);
            let panel = v.panel_fill;
            let row = over(v.faint_bg_color, panel);
            let w = &v.widgets;
            let mut checks: Vec<(&str, Color32, Color32, f64)> = Vec::new();
            for (place, bg) in [("panel", panel), ("task row", row), ("text box", v.extreme_bg_color)] {
                checks.push(("text", v.text_color(), bg, 4.5));
                checks.push(("faint text", v.weak_text_color(), bg, 4.5));
                checks.push(("accent", accent(), bg, 4.5));
                checks.push(("danger", danger(), bg, 4.5));
                checks.push(("star", star(), bg, 3.0));
                checks.push(("green", success(), bg, 4.5));
                checks.push(("filled button edge", ACCENT_FILL, bg, 3.0));
                checks.push(("red button edge", DANGER_FILL, bg, 3.0));
                let _ = place;
            }
            checks.push(("link", v.hyperlink_color, panel, 4.5));
            checks.push(("button text", w.inactive.text_color(), w.inactive.weak_bg_fill, 4.5));
            checks.push(("white on filled button", Color32::WHITE, ACCENT_FILL, 4.5));
            checks.push(("white on red button", Color32::WHITE, DANGER_FILL, 4.5));
            for (what, fg, bg, need) in checks {
                let r = ratio(fg, bg);
                assert!(r >= need, "{} theme: {what} {fg:?} on {bg:?} is {r:.2}:1, needs {need}:1", if dark { "dark" } else { "light" });
            }
        }
    }
}
