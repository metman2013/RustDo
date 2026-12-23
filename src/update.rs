//! Update checks against this project's GitHub Releases (desktop and Android).
//!
//! The only network request RustDo makes: an anonymous GET to GitHub's public API,
//! at most once a day, and only while "Check for updates" is on. No task data is sent.

use std::sync::mpsc::{channel, Receiver};

pub const REPO: &str = "metman2013/RustDo";
/// The project's community Discord (linked from the ⚙ menu).
/// The privacy policy, linked from the sidebar, Settings › About and the sharing dialogs.
pub const PRIVACY: &str = "https://rustdo.app/privacy.html";
pub const ACCESSIBILITY: &str = "https://rustdo.app/accessibility.html";

pub const DISCORD: &str = "https://discord.gg/HtEFHsP4TK";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: String,
    pub notes_url: String,
    /// Windows installer (desktop) or APK (Android) for this release, if attached.
    pub download_url: Option<String>,
    pub download_name: Option<String>,
    /// The download's SHA-256 (hex), when GitHub lists it ("digest": "sha256:…").
    pub sha256: Option<String>,
}

#[derive(Debug)]
pub enum CheckResult {
    UpToDate,
    Available(Release),
    Failed(String),
}

/// "v1.2.3" / "1.2.3" → (1, 2, 3). Missing parts count as 0.
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let core = v.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|p| p.parse::<u64>());
    let major = parts.next()?.ok()?;
    let minor = parts.next().unwrap_or(Ok(0)).ok()?;
    let patch = parts.next().unwrap_or(Ok(0)).ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// True when running from the Windows installer's copy (Inno Setup puts its uninstaller
/// next to the exe), as opposed to the portable exe, which should never update itself.
pub fn is_installed_copy() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("unins000.exe")))
        .is_some_and(|uninstaller| uninstaller.exists())
}

/// Which release asset this platform installs.
fn wanted_asset(name: &str) -> bool {
    let n = name.to_lowercase();
    if cfg!(target_os = "android") {
        n.ends_with(".apk")
    } else if cfg!(windows) {
        n.ends_with("-setup.exe")
    } else {
        false
    }
}

/// Parses the GitHub "latest release" API response.
pub fn parse_release(json: &str) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let tag = v.get("tag_name").and_then(|t| t.as_str()).ok_or("no tag_name in release")?;
    let asset = v
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|assets| {
            assets
                .iter()
                .find(|a| a.get("name").and_then(|n| n.as_str()).is_some_and(wanted_asset))
        });
    Ok(Release {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        notes_url: v
            .get("html_url")
            .and_then(|u| u.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/latest")),
        download_url: asset
            .and_then(|a| a.get("browser_download_url"))
            .and_then(|u| u.as_str())
            .map(str::to_string),
        download_name: asset.and_then(|a| a.get("name")).and_then(|n| n.as_str()).map(str::to_string),
        sha256: asset
            .and_then(|a| a.get("digest"))
            .and_then(|d| d.as_str())
            .and_then(|d| d.strip_prefix("sha256:"))
            .filter(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
            .map(str::to_lowercase),
    })
}

#[cfg(all(not(target_arch = "wasm32"), feature = "updates"))]
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(30))
        // A generic user agent: no machine or user details.
        .user_agent(&format!("RustDo/{CURRENT_VERSION}"))
        .build()
}

/// Starts a check on a background thread; poll the receiver each frame.
#[cfg(all(not(target_arch = "wasm32"), feature = "updates"))]
pub fn check_in_background(ctx: eframe::egui::Context) -> Receiver<CheckResult> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
        let result = match agent().get(&url).set("Accept", "application/vnd.github+json").call() {
            Ok(resp) => match resp.into_string() {
                Ok(body) => match parse_release(&body) {
                    Ok(r) if is_newer(&r.version, CURRENT_VERSION) => CheckResult::Available(r),
                    Ok(_) => CheckResult::UpToDate,
                    Err(e) => CheckResult::Failed(e),
                },
                Err(e) => CheckResult::Failed(e.to_string()),
            },
            // 404 = no releases published yet.
            Err(ureq::Error::Status(404, _)) => CheckResult::UpToDate,
            Err(e) => CheckResult::Failed(e.to_string()),
        };
        let _ = tx.send(result);
        ctx.request_repaint();
    });
    rx
}

/// The web app updates itself through its service worker; builds without the
/// `updates` feature never contact the network.
#[cfg(any(target_arch = "wasm32", not(feature = "updates")))]
pub fn check_in_background(_ctx: eframe::egui::Context) -> Receiver<CheckResult> {
    let (tx, rx) = channel();
    let _ = tx.send(if cfg!(target_arch = "wasm32") {
        CheckResult::UpToDate
    } else {
        CheckResult::Failed("this build doesn't include update checks".into())
    });
    rx
}

/// Downloads the installer (Windows: to the temp folder) or the APK (Android: to RustDo's
/// own files, replacing an older one) and returns its path. When GitHub lists the file's
/// SHA-256, a download that doesn't match is thrown away.
#[cfg(all(any(windows, target_os = "android"), feature = "updates"))]
pub fn download_installer(url: &str, name: &str, sha256: Option<&str>) -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    // Only accept files from this project's GitHub releases.
    let allowed = format!("https://github.com/{REPO}/releases/download/");
    if !url.starts_with(&allowed) {
        return Err("unexpected download location".into());
    }
    let safe_name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).collect();
    #[cfg(target_os = "android")]
    let dir = {
        let dir = crate::platform::android_data_dir().ok_or("no app folder")?.join("updates");
        // Only the newest download is kept.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        dir
    };
    #[cfg(not(target_os = "android"))]
    let dir = std::env::temp_dir();
    let fallback = if cfg!(target_os = "android") { "RustDo.apk" } else { "RustDo-setup.exe" };
    let path = dir.join(if safe_name.is_empty() { fallback.into() } else { safe_name });
    let resp = agent().get(url).call().map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    if let Some(expected) = sha256 {
        let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if got != expected {
            let _ = std::fs::remove_file(&path);
            return Err("the download was damaged (its checksum doesn't match); try again later".into());
        }
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0-beta", "0.1.0"));
        assert!(!is_newer("garbage", "0.1.0"));
        assert_eq!(parse_version("V2.10.3+build"), Some((2, 10, 3)));
    }

    #[test]
    fn parses_github_release() {
        let json = r#"{"tag_name":"v0.3.0","html_url":"https://github.com/metman2013/RustDo/releases/tag/v0.3.0",
            "assets":[{"name":"RustDo.apk","browser_download_url":"https://github.com/metman2013/RustDo/releases/download/v0.3.0/RustDo.apk"},
                      {"name":"RustDo-0.3.0-setup.exe","browser_download_url":"https://github.com/metman2013/RustDo/releases/download/v0.3.0/RustDo-0.3.0-setup.exe"}]}"#;
        let r = parse_release(json).unwrap();
        assert_eq!(r.version, "0.3.0");
        assert_eq!(r.sha256, None);
        if cfg!(windows) {
            assert_eq!(r.download_name.as_deref(), Some("RustDo-0.3.0-setup.exe"));
        }
    }

    #[test]
    fn reads_the_downloads_checksum() {
        let json = r#"{"tag_name":"v0.7.0","assets":[
            {"name":"RustDo-0.7.0.apk","digest":"sha256:ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789","browser_download_url":"https://github.com/metman2013/RustDo/releases/download/v0.7.0/RustDo-0.7.0.apk"},
            {"name":"RustDo-0.7.0-setup.exe","digest":"sha256:abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789","browser_download_url":"https://github.com/metman2013/RustDo/releases/download/v0.7.0/RustDo-0.7.0-setup.exe"}]}"#;
        let r = parse_release(json).unwrap();
        if cfg!(any(windows, target_os = "android")) {
            assert_eq!(r.sha256.as_deref(), Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"));
        }
        let bad = json.replace("sha256:ABCDEF", "md5:ABCDEF").replace("sha256:abcdef", "md5:abcdef");
        assert_eq!(parse_release(&bad).unwrap().sha256, None);
    }
}
