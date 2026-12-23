//! Logs, crash reports and start-up safety nets (Windows and Linux).
//!
//! A desktop RustDo has no console, so anything that goes wrong before (or instead of) the
//! window appearing used to vanish without a trace. This module:
//! * writes a small log: `%LOCALAPPDATA%\RustDo\logs\rustdo.log` on Windows
//!   (`~/.local/share/RustDo/logs/` on Linux), one file per process kind ("rustdo",
//!   "companion"), rotated at 1 MB;
//! * records a start-up line (version, OS, exe, data folder) and every warning or error
//!   that RustDo or its libraries report;
//! * on a crash (panic), logs the message and a backtrace and, on Windows, shows a message
//!   box that says where the log is;
//! * starts the window with OpenGL and, on Windows, falls back to Direct3D (wgpu) if
//!   OpenGL isn't available (virtual machines, Remote Desktop, missing graphics drivers),
//!   remembering the choice for next time.

use crate::i18n::{tr, trf};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// `…\RustDo\logs` in the local (not roaming, not synced) app data folder.
pub fn log_dir() -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    {
        // data_local_dir() is …\RustDo\data on Windows (logs go beside it, in
        // …\RustDo\logs) and ~/.local/share/rustdo on Linux (logs go inside it).
        let dirs = directories::ProjectDirs::from("", "", "RustDo")?;
        let data = dirs.data_local_dir();
        let base = if data.file_name().is_some_and(|n| n == "data") { data.parent()? } else { data };
        Some(base.join("logs"))
    }
    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
    None
}

pub fn log_path(role: &str) -> Option<PathBuf> {
    Some(log_dir()?.join(format!("{role}.log")))
}

struct FileLogger {
    file: Mutex<File>,
}

impl log::Log for FileLogger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        // Our own messages from Info up; libraries only when something's wrong.
        // eframe and egui_wgpu at Info too: which renderer and graphics adapter were used.
        let t = m.target();
        let ours = t.starts_with("rustdo") || t.starts_with("eframe") || t.starts_with("egui_wgpu");
        m.level() <= if ours { log::Level::Info } else { log::Level::Warn }
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format!(
            "{} {:<5} [{}] {}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            record.level(),
            record.target(),
            record.args()
        );
        if let Ok(mut f) = self.file.lock() {
            let _ = f.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {
        if let Ok(mut f) = self.file.lock() {
            let _ = f.flush();
        }
    }
}

/// Starts logging for this process and installs the crash handler. Call first thing in
/// `main`. Never fails: without a writable log folder, RustDo simply runs without a log.
pub fn init(role: &'static str) {
    let path = log_path(role);
    if let Some(path) = &path {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // Keep it small: one previous file.
        if std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_LOG_BYTES) {
            let _ = std::fs::rename(path, path.with_extension("old.log"));
        }
        if let Ok(file) = OpenOptions::new().create(true).append(true).open(path) {
            if log::set_boxed_logger(Box::new(FileLogger { file: Mutex::new(file) })).is_ok() {
                log::set_max_level(log::LevelFilter::Info);
            }
        }
    }
    install_panic_hook(role, path.clone());
    log::info!(target: "rustdo", "---- RustDo {} ({role}) starting ----", crate::update::CURRENT_VERSION);
    log::info!(target: "rustdo", "{}", system_summary());
}

fn install_panic_hook(role: &'static str, path: Option<PathBuf>) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        log::error!(target: "rustdo", "CRASH: {info}\n{backtrace}");
        log::logger().flush();
        default_hook(info);
        // The background companion has no window: don't pop up boxes from it.
        if role != "companion" {
            let where_ = path.as_ref().map_or(tr("RustDo's logs folder").to_string(), |p| p.display().to_string());
            show_error(
                tr("RustDo ran into a problem"),
                &trf(
                    "RustDo has to close because of an unexpected error:\n\n{info}\n\nYour tasks are saved. The details are in:\n{path}\n\nPlease send that file with your report.",
                    &[("info", &info), ("path", &where_)],
                ),
            );
        }
    }));
}

/// Version, operating system and paths: the first thing to know about a problem report.
pub fn system_summary() -> String {
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
    format!(
        "version {} · {} · {} · exe {} · data {}",
        crate::update::CURRENT_VERSION,
        os_description(),
        std::env::consts::ARCH,
        exe,
        crate::storage::data_path().display()
    )
}

/// "Windows 10.0.19045" / the Linux distribution name.
pub fn os_description() -> String {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(out) = std::process::Command::new("cmd").args(["/c", "ver"]).creation_flags(CREATE_NO_WINDOW).output() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                return text;
            }
        }
        "Windows (version unknown)".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|t| {
                t.lines()
                    .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
            })
            .unwrap_or_else(|| "Linux".to_string())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        std::env::consts::OS.to_string()
    }
}

/// A message box (Windows); elsewhere the message goes to the log and stderr.
pub fn show_error(title: &str, text: &str) {
    log::error!(target: "rustdo", "{title}: {text}");
    #[cfg(windows)]
    {
        use windows::core::HSTRING;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        unsafe {
            MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_OK | MB_ICONERROR);
        }
    }
    #[cfg(not(windows))]
    eprintln!("{title}: {text}");
}

// ---------------------------------------------------------------- starting the window

/// Remembers which way of drawing worked, when it isn't the usual one (Windows).
#[cfg(windows)]
fn renderer_file() -> Option<PathBuf> {
    Some(log_dir()?.parent()?.join("renderer.txt"))
}

/// The ways RustDo can draw its window on Windows, tried in this order.
#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Debug)]
enum Renderer {
    /// wgpu with the graphics card: Direct3D 12, Vulkan or OpenGL 3.3+ (and Windows'
    /// software renderer as its last choice).
    Gpu,
    /// OpenGL through glow (e.g. a graphics driver without Direct3D 12, or Mesa's
    /// opengl32.dll next to rustdo.exe).
    OpenGl,
    /// Direct3D 12 on WARP, Windows' own software renderer: needs no graphics driver at all
    /// (virtual machines, Remote Desktop). Slower, but always there on Windows 10 and 11.
    Software,
}

#[cfg(windows)]
impl Renderer {
    const ALL: [Renderer; 3] = [Renderer::Gpu, Renderer::OpenGl, Renderer::Software];

    fn key(self) -> &'static str {
        match self {
            Renderer::Gpu => "gpu",
            Renderer::OpenGl => "opengl",
            Renderer::Software => "software",
        }
    }

    /// `RUSTDO_RENDERER` or renderer.txt (older versions wrote "wgpu" there).
    fn parse(s: &str) -> Option<Renderer> {
        match s.trim().to_ascii_lowercase().as_str() {
            "gpu" | "wgpu" | "direct3d" | "d3d" | "dx12" => Some(Renderer::Gpu),
            "opengl" | "glow" | "gl" => Some(Renderer::OpenGl),
            "software" | "warp" | "cpu" => Some(Renderer::Software),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Renderer::Gpu => "the graphics card (wgpu: Direct3D 12, Vulkan or OpenGL)",
            Renderer::OpenGl => "OpenGL (glow)",
            Renderer::Software => "Windows' software renderer (Direct3D 12 WARP)",
        }
    }

    fn apply(self, opts: &mut eframe::NativeOptions) {
        use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};
        use eframe::wgpu;
        match self {
            // Set explicitly: with both renderers built in, eframe's default is wgpu.
            Renderer::OpenGl => opts.renderer = eframe::Renderer::Glow,
            Renderer::Gpu => opts.renderer = eframe::Renderer::Wgpu,
            Renderer::Software => {
                opts.renderer = eframe::Renderer::Wgpu;
                opts.wgpu_options.wgpu_setup = WgpuSetup::CreateNew(WgpuSetupCreateNew {
                    instance_descriptor: wgpu::InstanceDescriptor { backends: wgpu::Backends::DX12, ..Default::default() },
                    power_preference: wgpu::PowerPreference::None,
                    native_adapter_selector: Some(std::sync::Arc::new(|adapters: &[wgpu::Adapter], _surface: Option<&wgpu::Surface<'_>>| {
                        adapters
                            .iter()
                            .find(|a| a.get_info().device_type == wgpu::DeviceType::Cpu)
                            .cloned()
                            .ok_or_else(|| "Windows' software renderer (WARP) isn't available".to_string())
                    })),
                    ..Default::default()
                });
            }
        }
    }
}

/// Opens the window with eframe.
///
/// Windows: the graphics card through wgpu first, then OpenGL, then Windows' software
/// renderer (WARP), which needs no graphics driver (virtual machines, Remote Desktop).
/// One that worked other than the first is remembered and tried first next time; one that
/// stops working is forgotten. `RUSTDO_RENDERER=gpu|opengl|software` (or `--software`)
/// uses just that one. Every attempt and failure is logged.
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub fn run_native(
    app_name: &str,
    options: impl Fn() -> eframe::NativeOptions,
    mut create: impl FnMut(&eframe::CreationContext<'_>) -> Box<dyn eframe::App>,
) -> eframe::Result<()> {
    #[cfg(windows)]
    {
        let forced = if std::env::args().any(|a| a == "--software") {
            Some(Renderer::Software)
        } else {
            std::env::var("RUSTDO_RENDERER").ok().and_then(|v| Renderer::parse(&v))
        };
        let remembered = renderer_file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| Renderer::parse(&s));
        let order: Vec<Renderer> = match forced {
            Some(r) => vec![r],
            None => remembered.into_iter().chain(Renderer::ALL).fold(Vec::new(), |mut v, r| {
                if !v.contains(&r) {
                    v.push(r);
                }
                v
            }),
        };
        let mut first_err = None;
        for r in order {
            log::info!(target: "rustdo", "opening the window with {}", r.name());
            let mut opts = options();
            r.apply(&mut opts);
            match eframe::run_native(app_name, opts, Box::new(|cc| Ok(create(cc)))) {
                Ok(()) => {
                    log::info!(target: "rustdo", "window closed normally");
                    if forced.is_none() && remembered != Some(r) {
                        if let Some(f) = renderer_file() {
                            // The usual one needs no note; another is tried first next time.
                            let _ = if r == Renderer::Gpu { std::fs::remove_file(f) } else { std::fs::write(f, r.key()) };
                        }
                        if r != Renderer::Gpu {
                            log::info!(target: "rustdo", "{} worked; it will be tried first from now on", r.name());
                        }
                    }
                    log::logger().flush();
                    return Ok(());
                }
                Err(e) => {
                    log::error!(target: "rustdo", "couldn't open the window with {}: {e}", r.name());
                    if remembered == Some(r) {
                        if let Some(f) = renderer_file() {
                            let _ = std::fs::remove_file(f);
                        }
                    }
                    // The first error says the most (e.g. "no suitable adapter found").
                    first_err.get_or_insert(e);
                }
            }
        }
        log::logger().flush();
        #[allow(clippy::needless_return)] // not the last line on other systems
        return Err(first_err.unwrap_or_else(|| eframe::Error::AppCreation("no way to draw the window".into())));
    }
    #[cfg(not(windows))]
    {
        let result = eframe::run_native(app_name, options(), Box::new(|cc| Ok(create(cc))));
        match &result {
            Ok(()) => log::info!(target: "rustdo", "window closed normally"),
            Err(e) => log::error!(target: "rustdo", "couldn't open the window: {e}"),
        }
        log::logger().flush();
        result
    }
}
