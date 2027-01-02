//! RustDo: one codebase for the desktop app, the web app (PWA) and the Android app.

pub mod account;
pub mod app;
pub mod backgrounds;
pub mod changelog;
pub mod companion;
pub mod emoji;
pub mod fair;
pub mod help;
pub mod diagnostics;
pub mod e2e;
pub mod i18n;
pub mod import;
pub mod keep;
pub mod keyboard;
pub mod live;
pub mod nudge;
pub mod model;
pub mod msnotes;
pub mod mstodo;
pub mod notes;
pub mod notes_ui;
pub mod notify;
#[cfg(target_os = "android")]
pub mod photos;
pub mod pinned;
pub mod shopping;
mod shopping_ui;
pub mod showlist;
pub mod sqlite_file;
pub mod platform;
pub mod storage;
pub mod store_package;
pub mod sync;
pub mod update;
mod week;
pub mod templates;
pub mod textmenu;

pub use app::TodoApp;

// ---------------------------------------------------------------- Web entry point

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn web_start() {
    use wasm_bindgen::JsCast;
    i18n::set(i18n::Language::Automatic);
    let document = web_sys::window().and_then(|w| w.document()).expect("no document");
    let canvas = document
        .get_element_by_id("rustdo_canvas")
        .expect("missing #rustdo_canvas")
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .expect("#rustdo_canvas is not a canvas");

    wasm_bindgen_futures::spawn_local(async move {
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(TodoApp::new(cc)))),
            )
            .await;
        if let Some(loading) = document.get_element_by_id("loading") {
            match result {
                Ok(()) => loading.remove(),
                Err(e) => loading.set_inner_html(&format!("RustDo couldn't start: {e:?}")),
            }
        }
    });
}

// ---------------------------------------------------------------- Android entry point

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    log::info!(target: "rustdo", "android_main: native code started");
    platform::android_init(app.clone());
    i18n::set(i18n::Language::Automatic);

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native("RustDo", options, Box::new(|cc| Ok(Box::new(TodoApp::new(cc))))) {
        log::error!("RustDo failed to start: {e}");
    }
}
