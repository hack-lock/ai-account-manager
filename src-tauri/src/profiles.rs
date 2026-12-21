use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Url};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::security::{ensure_child_path, parse_account_uuid};

/// Minimum WebView2 runtime major version supporting named `profile_identifier` profiles.
pub const MIN_WEBVIEW2_NAMED_PROFILE_MAJOR: u32 = 101;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebView2Info {
    pub version: Option<String>,
    pub major: Option<u32>,
    pub supports_named_profiles: bool,
    pub active_mode: String,
}

/// Directory containing fallback per-account WebView2 data directories.
pub fn profiles_root(app_local_data_dir: &Path) -> PathBuf {
    app_local_data_dir.join("profiles")
}

/// Deterministic, safe Tauri window label for an account's isolated virtual browser.
/// Never collides with `"main"`, ensuring remote pages receive zero IPC capabilities.
pub fn account_window_label(account_id: &str) -> AppResult<String> {
    let uuid = parse_account_uuid(account_id)?;
    Ok(format!("acct-{}", uuid.simple()))
}

/// Parse a WebView2 version string (e.g. `"159.0.4402.72"`) into its major version.
pub fn parse_webview2_major(version: &str) -> Option<u32> {
    version.trim().split('.').next()?.parse::<u32>().ok()
}

/// Choose `"named_profile"` (Tauri 2.13+ `profile_identifier`) when supported,
/// or fall back cleanly to per-account `"data_directory"`.
pub fn resolve_isolation_mode(preference: &str, webview2_major: Option<u32>) -> &'static str {
    if preference.eq_ignore_ascii_case("data_directory") {
        return "data_directory";
    }
    match webview2_major {
        Some(major) if major >= MIN_WEBVIEW2_NAMED_PROFILE_MAJOR => "named_profile",
        _ => "data_directory",
    }
}

/// Strict navigation guard for isolated remote browser windows.
/// Allows only official `https://` navigation (including OAuth/SSO HTTPS redirects)
/// and `about:blank`. Blocks `file:`, `javascript:`, `data:`, `http:`, etc.
pub fn is_allowed_navigation_url(url: &Url) -> bool {
    match url.scheme() {
        "https" => url.host_str().is_some(),
        "about" => url.as_str() == "about:blank",
        _ => false,
    }
}

/// Detect installed Microsoft Edge WebView2 Runtime version on Windows via Registry.
#[cfg(windows)]
pub fn detect_webview2_version() -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        KEY_READ, REG_SZ,
    };

    const SUBKEYS: &[(HKEY, &str)] = &[
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
    ];

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    for &(root, subkey) in SUBKEYS {
        let subkey_w = to_wide(subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        // SAFETY: Valid null-terminated wide string and valid out-pointer.
        let open_rc = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if open_rc != 0 {
            continue;
        }

        let value_name = to_wide("pv");
        let mut value_type: u32 = 0;
        let mut buf = [0u16; 128];
        let mut buf_bytes = (buf.len() * std::mem::size_of::<u16>()) as u32;

        // SAFETY: `hkey` is open and `buf` is valid for `buf_bytes`.
        let query_rc = unsafe {
            RegQueryValueExW(
                hkey,
                value_name.as_ptr(),
                std::ptr::null_mut(),
                &mut value_type,
                buf.as_mut_ptr().cast(),
                &mut buf_bytes,
            )
        };
        // SAFETY: `hkey` was opened successfully above.
        unsafe {
            RegCloseKey(hkey);
        }

        if query_rc == 0 && value_type == REG_SZ {
            let len = (buf_bytes as usize / std::mem::size_of::<u16>()).min(buf.len());
            let version = String::from_utf16_lossy(&buf[..len])
                .trim_end_matches('\0')
                .trim()
                .to_string();
            if !version.is_empty() && version != "0.0.0.0" {
                return Some(version);
            }
        }
    }

    None
}

#[cfg(not(windows))]
pub fn detect_webview2_version() -> Option<String> {
    None
}

pub fn get_webview2_info(isolation_preference: &str) -> WebView2Info {
    let version = detect_webview2_version();
    let major = version.as_deref().and_then(parse_webview2_major);
    let supports_named_profiles = major.is_some_and(|m| m >= MIN_WEBVIEW2_NAMED_PROFILE_MAJOR);
    let active_mode = resolve_isolation_mode(isolation_preference, major).to_string();

    WebView2Info {
        version,
        major,
        supports_named_profiles,
        active_mode,
    }
}

/// Remove a fallback per-account `data_directory` safely and verify it is gone.
pub fn wipe_fallback_profile_dir(app_local_data_dir: &Path, account_id: &str) -> AppResult<()> {
    let uuid = parse_account_uuid(account_id)?;
    let root = profiles_root(app_local_data_dir);
    let target = ensure_child_path(&root, &uuid.to_string())?;

    if !target.exists() {
        return Ok(());
    }

    let canonical_root = fs::canonicalize(&root)
        .map_err(|e| AppError::WipeFailed(format!("Could not verify profile root: {e}")))?;
    let canonical_target = fs::canonicalize(&target)
        .map_err(|e| AppError::WipeFailed(format!("Could not verify profile folder: {e}")))?;

    if !canonical_target.starts_with(&canonical_root) || canonical_target == canonical_root {
        return Err(AppError::WipeFailed(
            "Refused to delete path outside profile storage.".to_string(),
        ));
    }

    // Retry briefly while WebView2 releases Windows file locks asynchronously.
    let mut last_err: Option<std::io::Error> = None;
    for attempt in 0..6 {
        match fs::remove_dir_all(&canonical_target) {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(e) => {
                last_err = Some(e);
                if attempt < 5 {
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
        }
    }

    if let Some(e) = last_err {
        return Err(AppError::WipeFailed(format!(
            "Close the account's browser window and retry ({e})."
        )));
    }

    if target.exists() {
        return Err(AppError::WipeFailed(
            "Profile folder still exists after deletion.".to_string(),
        ));
    }

    Ok(())
}

/// Remove a Tauri 2.13+ named WebView2 profile with bounded retry and post-delete verification.
pub async fn wipe_named_profile(app: &AppHandle, uuid: Uuid) -> AppResult<()> {
    let id_bytes = *uuid.as_bytes();

    // If profile was never opened on disk yet, nothing to remove.
    let existing = app
        .fetch_profile_identifiers()
        .await
        .map_err(|e| AppError::WipeFailed(format!("Could not inspect profiles: {e}")))?;
    if !existing.contains(&id_bytes) {
        return Ok(());
    }

    let mut last_err: Option<String> = None;
    for attempt in 0..6 {
        match app.remove_profile(id_bytes).await {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(e) => {
                last_err = Some(e.to_string());
                if attempt < 5 {
                    std::thread::sleep(Duration::from_millis(450));
                }
            }
        }
    }

    if let Some(err) = last_err {
        return Err(AppError::WipeFailed(format!(
            "WebView2 is still releasing this profile. Wait a moment and retry ({err})."
        )));
    }

    // Verify profile identifier is truly gone.
    let after = app
        .fetch_profile_identifiers()
        .await
        .map_err(|e| AppError::WipeFailed(format!("Could not verify profile removal: {e}")))?;
    if after.contains(&id_bytes) {
        return Err(AppError::WipeFailed(
            "Profile remained present after removal request.".to_string(),
        ));
    }

    Ok(())
}

/// Complete profile wipe handling both `named_profile` and fallback `data_directory`.
pub async fn wipe_account_profile(
    app: &AppHandle,
    app_local_data_dir: &Path,
    account_id: &str,
    isolation_mode: &str,
) -> AppResult<()> {
    let uuid = parse_account_uuid(account_id)?;

    // Always clean any fallback directory if present.
    wipe_fallback_profile_dir(app_local_data_dir, account_id)?;

    if isolation_mode == "named_profile" {
        wipe_named_profile(app, uuid).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_webview2_major_version() {
        assert_eq!(parse_webview2_major("159.0.4402.72"), Some(159));
        assert_eq!(parse_webview2_major("101.0.1210.39"), Some(101));
        assert_eq!(parse_webview2_major("100.0.1185.50"), Some(100));
        assert_eq!(parse_webview2_major("invalid"), None);
    }

    #[test]
    fn resolves_isolation_mode_with_fallback() {
        assert_eq!(resolve_isolation_mode("auto", Some(159)), "named_profile");
        assert_eq!(resolve_isolation_mode("auto", Some(101)), "named_profile");
        assert_eq!(resolve_isolation_mode("auto", Some(100)), "data_directory");
        assert_eq!(resolve_isolation_mode("auto", None), "data_directory");
        assert_eq!(
            resolve_isolation_mode("data_directory", Some(159)),
            "data_directory"
        );
    }

    #[test]
    fn window_label_is_deterministic_and_never_main() {
        let id = "123e4567-e89b-12d3-a456-426614174000";
        let label = account_window_label(id).expect("valid label");
        assert_eq!(label, "acct-123e4567e89b12d3a456426614174000");
        assert_ne!(label, "main");
        assert!(account_window_label("not-a-uuid").is_err());
    }

    #[test]
    fn navigation_guard_allows_https_and_blocks_unsafe_schemes() {
        assert!(is_allowed_navigation_url(
            &Url::parse("https://muse.ai").expect("url")
        ));
        assert!(is_allowed_navigation_url(
            &Url::parse("https://accounts.google.com/o/oauth2/auth").expect("url")
        ));
        assert!(is_allowed_navigation_url(
            &Url::parse("about:blank").expect("url")
        ));

        assert!(!is_allowed_navigation_url(
            &Url::parse("http://muse.ai").expect("url")
        ));
        assert!(!is_allowed_navigation_url(
            &Url::parse("file:///C:/Windows/win.ini").expect("url")
        ));
        assert!(!is_allowed_navigation_url(
            &Url::parse("javascript:alert(1)").expect("url")
        ));
        assert!(!is_allowed_navigation_url(
            &Url::parse("data:text/html,<h1>x</h1>").expect("url")
        ));
    }
}
