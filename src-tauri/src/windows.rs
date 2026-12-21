use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{
    webview::{NewWindowResponse, WebviewBuilder},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Url, WebviewUrl,
};

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WebviewBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

use crate::commands::AppState;
use crate::error::{AppError, AppResult};
use crate::profiles::{
    account_window_label, is_allowed_navigation_url, profiles_root, resolve_isolation_mode,
};
use crate::providers::find_adapter;
use crate::security::parse_account_uuid;

pub const EVENT_ACCOUNT_STATUS: &str = "account-status-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeAccountStatus {
    #[allow(dead_code)]
    Closed,
    Open,
    Hibernated,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatusEvent {
    pub account_id: String,
    pub status: RuntimeAccountStatus,
}

#[derive(Debug)]
struct EmbeddedEntry {
    label: String,
    last_active: Instant,
    is_visible: bool,
    is_suspended: bool,
    last_rgn: Option<(i32, i32, i32)>,
}

/// Free physical RAM threshold (MB) triggering immediate hibernation of hidden idle sessions.
const LOW_FREE_RAM_HIBERNATE_MB: u64 = 450;

/// Corner radius in logical pixels applied to the embedded browser viewport.
const EMBEDDED_CORNER_RADIUS_LOGICAL: f64 = 12.0;

#[derive(Default)]
struct InnerState {
    embedded: HashMap<String, EmbeddedEntry>,
    statuses: HashMap<String, RuntimeAccountStatus>,
    pending_bounds: HashMap<String, (WebviewBounds, bool)>,
    active_account_id: Option<String>,
    opening: HashSet<String>,
    deleting: HashSet<String>,
}

/// Manages isolated child WebView2 instances embedded **directly inside** the main
/// application Workspace (no external pop-up or Chrome windows).
#[derive(Clone, Default)]
pub struct WindowManager {
    inner: Arc<Mutex<InnerState>>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self::default()
    }

    fn emit_status(app: &AppHandle, account_id: &str, status: RuntimeAccountStatus) {
        let _ = app.emit_to(
            "main",
            EVENT_ACCOUNT_STATUS,
            AccountStatusEvent {
                account_id: account_id.to_string(),
                status,
            },
        );
    }

    pub fn snapshot_statuses(&self) -> HashMap<String, RuntimeAccountStatus> {
        self.inner
            .lock()
            .map(|g| g.statuses.clone())
            .unwrap_or_default()
    }

    pub fn mark_deleting(&self, account_id: &str) -> AppResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("Window manager lock poisoned.".to_string()))?;
        if guard.opening.contains(account_id) {
            return Err(AppError::WipeFailed(
                "Account browser is currently loading. Wait a second and retry.".to_string(),
            ));
        }
        guard.deleting.insert(account_id.to_string());
        Ok(())
    }

    pub fn clear_deleting(&self, account_id: &str) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.deleting.remove(account_id);
        }
    }

    /// Hide and immediately `TrySuspend` every embedded account WebView to slash RAM usage.
    pub fn hide_all(&self, app: &AppHandle) {
        let labels: Vec<(String, String, bool)> = self
            .inner
            .lock()
            .map(|mut g| {
                g.active_account_id = None;
                g.embedded
                    .iter_mut()
                    .map(|(id, entry)| {
                        let need_suspend = !entry.is_suspended;
                        entry.is_visible = false;
                        entry.is_suspended = true;
                        (id.clone(), entry.label.clone(), need_suspend)
                    })
                    .collect()
            })
            .unwrap_or_default();

        for (_id, label, need_suspend) in labels {
            if let Some(wv) = app.get_webview(&label) {
                let _ = wv.hide();
                if need_suspend {
                    try_suspend_webview(&wv);
                }
            }
        }
    }

    /// Close an account's embedded WebView cleanly before profile removal.
    pub fn close_for_removal(&self, app: &AppHandle, account_id: &str) -> AppResult<()> {
        let label = account_window_label(account_id)?;
        if let Some(webview) = app.get_webview(&label) {
            webview.close().map_err(|e| {
                AppError::WipeFailed(format!("Could not close account browser: {e}"))
            })?;

            // Wait up to ~2.5s for WebView2 handle release.
            for _ in 0..25 {
                if app.get_webview(&label).is_none() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        if let Ok(mut guard) = self.inner.lock() {
            guard.embedded.remove(account_id);
            guard.statuses.remove(account_id);
            if guard.active_account_id.as_deref() == Some(account_id) {
                guard.active_account_id = None;
            }
        }
        Ok(())
    }

    /// Hibernate an embedded account WebView (closes it to free RAM; session persists).
    pub fn hibernate_account(&self, app: &AppHandle, account_id: &str) -> AppResult<bool> {
        let label = account_window_label(account_id)?;
        let Some(webview) = app.get_webview(&label) else {
            return Ok(false);
        };

        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| AppError::Internal("Window manager lock poisoned.".to_string()))?;
            guard.embedded.remove(account_id);
            if guard.active_account_id.as_deref() == Some(account_id) {
                guard.active_account_id = None;
            }
            guard
                .statuses
                .insert(account_id.to_string(), RuntimeAccountStatus::Hibernated);
        }

        webview
            .close()
            .map_err(|e| AppError::Internal(format!("Could not hibernate browser: {e}")))?;

        Self::emit_status(app, account_id, RuntimeAccountStatus::Hibernated);
        Ok(true)
    }

    /// Hibernate all currently open embedded account WebViews to reclaim RAM.
    pub fn hibernate_all(&self, app: &AppHandle) -> usize {
        let open_ids: Vec<String> = self
            .inner
            .lock()
            .map(|g| g.embedded.keys().cloned().collect())
            .unwrap_or_default();

        let mut count = 0;
        for id in open_ids {
            if matches!(self.hibernate_account(app, &id), Ok(true)) {
                count += 1;
            }
        }
        count
    }

    /// Reposition, apply curved corners, and toggle visibility of an account's embedded WebView.
    pub fn sync_bounds(
        &self,
        app: &AppHandle,
        account_id: &str,
        bounds: WebviewBounds,
        visible: bool,
    ) -> AppResult<()> {
        let label = account_window_label(account_id)?;
        let Some(webview) = app.get_webview(&label) else {
            // Save the latest bounds if the WebView is still initializing so we apply them
            // immediately once creation finishes (eliminates mid-transition stale width!).
            if let Ok(mut guard) = self.inner.lock() {
                if guard.opening.contains(account_id) {
                    guard
                        .pending_bounds
                        .insert(account_id.to_string(), (bounds, visible));
                }
            }
            return Ok(());
        };

        let scale = app
            .get_window("main")
            .and_then(|w| w.scale_factor().ok())
            .unwrap_or(1.0);
        let target_rgn = if visible && bounds.width >= 10.0 && bounds.height >= 10.0 {
            Some(compute_rgn_dims(bounds.width, bounds.height, scale))
        } else {
            None
        };
        let (needs_rgn, was_suspended) = self
            .inner
            .lock()
            .ok()
            .and_then(|g| {
                g.embedded.get(account_id).map(|e| {
                    (
                        target_rgn.is_some() && e.last_rgn != target_rgn,
                        e.is_suspended,
                    )
                })
            })
            .unwrap_or((target_rgn.is_some(), false));

        if visible && bounds.width >= 10.0 && bounds.height >= 10.0 {
            if was_suspended {
                resume_webview(&webview);
            }
            apply_bounds_and_corners(&webview, bounds, true, scale, needs_rgn);
        } else {
            let _ = webview.hide();
            if !was_suspended {
                try_suspend_webview(&webview);
            }
        }

        if let Ok(mut guard) = self.inner.lock() {
            if !visible || bounds.width < 10.0 || bounds.height < 10.0 {
                if let Some(entry) = guard.embedded.get_mut(account_id) {
                    entry.is_visible = false;
                    entry.is_suspended = true;
                }
                if guard.active_account_id.as_deref() == Some(account_id) {
                    guard.active_account_id = None;
                }
            } else {
                guard.active_account_id = Some(account_id.to_string());
                if let Some(entry) = guard.embedded.get_mut(account_id) {
                    entry.is_visible = true;
                    entry.is_suspended = false;
                    entry.last_active = Instant::now();
                    if needs_rgn {
                        entry.last_rgn = target_rgn;
                    }
                }
            }
        }
        Ok(())
    }

    /// Navigate inside the account's embedded WebView (`"back"`, `"forward"`, `"reload"`, `"home"`).
    pub fn navigate_account(
        &self,
        app: &AppHandle,
        account_id: &str,
        provider_id: &str,
        action: &str,
    ) -> AppResult<()> {
        let label = account_window_label(account_id)?;
        let Some(webview) = app.get_webview(&label) else {
            return Err(AppError::Validation(
                "Account browser is not open yet.".to_string(),
            ));
        };

        match action {
            "back" => {
                webview
                    .eval("window.history.back();")
                    .map_err(|e| AppError::Internal(format!("Back failed: {e}")))?;
            }
            "forward" => {
                webview
                    .eval("window.history.forward();")
                    .map_err(|e| AppError::Internal(format!("Forward failed: {e}")))?;
            }
            "reload" => {
                webview
                    .reload()
                    .map_err(|e| AppError::Internal(format!("Reload failed: {e}")))?;
            }
            "home" => {
                let adapter = find_adapter(provider_id)
                    .ok_or_else(|| AppError::Validation("Unknown AI provider.".to_string()))?;
                if let Some(url_str) = adapter.entry_url() {
                    let url = Url::parse(url_str)
                        .map_err(|_| AppError::Validation("Invalid provider URL.".to_string()))?;
                    webview
                        .navigate(url)
                        .map_err(|e| AppError::Internal(format!("Navigate failed: {e}")))?;
                }
            }
            _ => {
                return Err(AppError::Validation(
                    "Unsupported navigation action.".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Open (or show & resize if already created) an account's isolated embedded WebView
    /// inside the `"main"` window's Workspace area.
    #[allow(clippy::too_many_arguments)]
    pub async fn open_or_focus_account(
        &self,
        app: AppHandle,
        local_data_dir: PathBuf,
        account_id: String,
        provider_id: String,
        _account_label: String,
        stored_isolation_mode: String,
        isolation_preference: String,
        webview2_major: Option<u32>,
        max_open_windows: usize,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> AppResult<String> {
        let uuid = parse_account_uuid(&account_id)?;
        let label = account_window_label(&account_id)?;

        let adapter = find_adapter(&provider_id)
            .ok_or_else(|| AppError::Validation("Unknown AI provider.".to_string()))?;
        if !adapter.is_enabled() {
            return Err(AppError::ProviderDisabled(
                adapter.display_name().to_string(),
            ));
        }
        let entry_url_str = adapter
            .entry_url()
            .ok_or_else(|| AppError::Validation("Provider has no configured URL.".to_string()))?;
        let entry_url = Url::parse(entry_url_str)
            .map_err(|_| AppError::Validation("Invalid provider URL.".to_string()))?;

        // Hide AND suspend every other embedded WebView so only 1 renderer stays active in RAM.
        let other_labels: Vec<(String, bool)> = self
            .inner
            .lock()
            .map(|mut g| {
                g.embedded
                    .iter_mut()
                    .filter(|(id, _)| id.as_str() != account_id)
                    .map(|(_, entry)| {
                        let need_suspend = !entry.is_suspended;
                        entry.is_visible = false;
                        entry.is_suspended = true;
                        (entry.label.clone(), need_suspend)
                    })
                    .collect()
            })
            .unwrap_or_default();
        for (other_label, need_suspend) in other_labels {
            if let Some(other_wv) = app.get_webview(&other_label) {
                let _ = other_wv.hide();
                if need_suspend {
                    try_suspend_webview(&other_wv);
                }
            }
        }

        // Fast path: resume & reuse existing embedded WebView without reloading its session.
        if let Some(existing) = app.get_webview(&label) {
            let scale = app
                .get_window("main")
                .and_then(|w| w.scale_factor().ok())
                .unwrap_or(1.0);
            let bounds = WebviewBounds {
                x,
                y,
                width,
                height,
            };
            let is_vis = width >= 10.0 && height >= 10.0;
            let target_rgn = if is_vis {
                Some(compute_rgn_dims(width, height, scale))
            } else {
                None
            };
            let (needs_rgn, was_suspended) = self
                .inner
                .lock()
                .ok()
                .and_then(|g| {
                    g.embedded.get(&account_id).map(|e| {
                        (
                            target_rgn.is_some() && e.last_rgn != target_rgn,
                            e.is_suspended,
                        )
                    })
                })
                .unwrap_or((target_rgn.is_some(), false));
            if is_vis && was_suspended {
                resume_webview(&existing);
            }
            apply_bounds_and_corners(&existing, bounds, is_vis, scale, needs_rgn);
            if let Ok(mut guard) = self.inner.lock() {
                guard.active_account_id = if is_vis {
                    Some(account_id.clone())
                } else {
                    None
                };
                if let Some(entry) = guard.embedded.get_mut(&account_id) {
                    entry.is_visible = is_vis;
                    entry.is_suspended = !is_vis;
                    entry.last_active = Instant::now();
                    if needs_rgn {
                        entry.last_rgn = target_rgn;
                    }
                }
                guard
                    .statuses
                    .insert(account_id.clone(), RuntimeAccountStatus::Open);
            }
            log::info!("Reused embedded WebView account={account_id} resumed={was_suspended}");
            Self::emit_status(&app, &account_id, RuntimeAccountStatus::Open);
            return Ok(stored_isolation_mode);
        }

        // Guard against races; automatically LRU-hibernate oldest hidden session on low RAM
        // so 5+ accounts run effortlessly on 4 GB RAM without blocking errors.
        let evict_ids: Vec<String> = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| AppError::Internal("Window manager lock poisoned.".to_string()))?;
            if guard.deleting.contains(&account_id) {
                return Err(AppError::Validation(
                    "Account is currently being removed.".to_string(),
                ));
            }
            if guard.opening.contains(&account_id) {
                return Ok(stored_isolation_mode);
            }
            let mut to_evict = Vec::new();
            if max_open_windows > 0 && guard.embedded.len() >= max_open_windows {
                let need_free = guard.embedded.len() + 1 - max_open_windows;
                let mut hidden: Vec<(String, Instant)> = guard
                    .embedded
                    .iter()
                    .filter(|(id, entry)| id.as_str() != account_id && !entry.is_visible)
                    .map(|(id, entry)| (id.clone(), entry.last_active))
                    .collect();
                hidden.sort_by_key(|(_, ts)| *ts);
                for (id, _) in hidden.into_iter().take(need_free) {
                    to_evict.push(id);
                }
            }
            guard.opening.insert(account_id.clone());
            to_evict
        };

        for old_id in evict_ids {
            log::info!("LRU auto-hibernate account={old_id} to keep RAM low");
            let _ = self.hibernate_account(&app, &old_id);
        }

        let main_window = match app.get_window("main") {
            Some(w) => w,
            None => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.opening.remove(&account_id);
                }
                return Err(AppError::Internal(
                    "Main application window not found.".to_string(),
                ));
            }
        };

        let effective_mode = if stored_isolation_mode == "data_directory" {
            "data_directory"
        } else {
            resolve_isolation_mode(&isolation_preference, webview2_major)
        };

        let fallback_dir = profiles_root(&local_data_dir).join(uuid.to_string());
        let safe_w = width.max(100.0);
        let safe_h = height.max(100.0);

        let open_started = Instant::now();
        let build_result = {
            let mut used_mode = effective_mode;
            let first_try = build_embedded_webview(
                &app,
                &main_window,
                &label,
                &provider_id,
                entry_url.clone(),
                uuid,
                used_mode,
                &fallback_dir,
                x,
                y,
                safe_w,
                safe_h,
            );

            match first_try {
                Ok(wv) => Ok((wv, used_mode)),
                Err(err) if used_mode == "named_profile" => {
                    log::warn!("named_profile failed for account={account_id} ({err}); falling back to data_directory");
                    used_mode = "data_directory";
                    build_embedded_webview(
                        &app,
                        &main_window,
                        &label,
                        &provider_id,
                        entry_url,
                        uuid,
                        used_mode,
                        &fallback_dir,
                        x,
                        y,
                        safe_w,
                        safe_h,
                    )
                    .map(|wv| (wv, used_mode))
                }
                Err(err) => Err(err),
            }
        };

        let (webview, actual_mode) = match build_result {
            Ok(pair) => pair,
            Err(err) => {
                log::error!("Failed to open embedded WebView account={account_id}: {err}");
                if let Ok(mut guard) = self.inner.lock() {
                    guard.opening.remove(&account_id);
                    guard.pending_bounds.remove(&account_id);
                }
                return Err(AppError::Internal(format!(
                    "Could not open embedded browser: {err}"
                )));
            }
        };

        let pending = self
            .inner
            .lock()
            .ok()
            .and_then(|mut g| g.pending_bounds.remove(&account_id));
        let (final_bounds, final_visible) = pending.unwrap_or((
            WebviewBounds {
                x,
                y,
                width,
                height,
            },
            width >= 10.0 && height >= 10.0,
        ));
        let scale = main_window.scale_factor().unwrap_or(1.0);
        let applied_rgn = if final_visible {
            Some(compute_rgn_dims(
                final_bounds.width,
                final_bounds.height,
                scale,
            ))
        } else {
            None
        };
        apply_bounds_and_corners(&webview, final_bounds, final_visible, scale, true);
        let elapsed_ms = open_started.elapsed().as_millis();
        log::info!(
            "Opened embedded WebView account={account_id} mode={actual_mode} elapsed_ms={elapsed_ms} size={}x{}",
            final_bounds.width.round(),
            final_bounds.height.round()
        );

        if let Ok(mut guard) = self.inner.lock() {
            guard.opening.remove(&account_id);
            guard.active_account_id = if final_visible {
                Some(account_id.clone())
            } else {
                None
            };
            guard.embedded.insert(
                account_id.clone(),
                EmbeddedEntry {
                    label,
                    last_active: Instant::now(),
                    is_visible: final_visible,
                    is_suspended: !final_visible,
                    last_rgn: applied_rgn,
                },
            );
            guard
                .statuses
                .insert(account_id.clone(), RuntimeAccountStatus::Open);
        }

        Self::emit_status(&app, &account_id, RuntimeAccountStatus::Open);
        Ok(actual_mode.to_string())
    }

    /// Background monitor that hibernates idle hidden account WebViews to reclaim RAM,
    /// with aggressive low-memory protection for 4 GB / 8 GB laptops.
    pub fn spawn_hibernation_monitor(&self, app: AppHandle) {
        let wm = self.clone();
        std::thread::Builder::new()
            .name("aam-hibernate-monitor".to_string())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_secs(20));

                let state = app.state::<AppState>();
                let policy = crate::diagnostics::current_memory_policy();
                let low_ram_pressure = policy.free_mb > 0 && policy.free_mb <= LOW_FREE_RAM_HIBERNATE_MB;

                let configured_minutes: u64 = state
                    .db
                    .get_setting("hibernate_minutes")
                    .ok()
                    .flatten()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(policy.recommended_hibernate_minutes);

                // Clamp hibernate timeout conservatively on 4 GB laptops under memory pressure.
                let effective_minutes = if low_ram_pressure {
                    1
                } else if configured_minutes == 0 {
                    continue;
                } else {
                    configured_minutes.min(policy.recommended_hibernate_minutes.max(configured_minutes))
                };

                let timeout = Duration::from_secs(effective_minutes * 60);
                let now = Instant::now();

                let candidates: Vec<String> = wm
                    .inner
                    .lock()
                    .map(|g| {
                        g.embedded
                            .iter()
                            .filter(|(_, entry)| {
                                !entry.is_visible
                                    && (low_ram_pressure
                                        || now.saturating_duration_since(entry.last_active) >= timeout)
                            })
                            .map(|(id, _)| id.clone())
                            .collect()
                    })
                    .unwrap_or_default();

                for account_id in candidates {
                    if !low_ram_pressure {
                        let is_pinned = state
                            .db
                            .get_account(&account_id)
                            .map(|a| a.is_pinned)
                            .unwrap_or(false);
                        if is_pinned {
                            continue;
                        }
                    }
                    log::info!(
                        "Auto-hibernate account={account_id} low_ram_pressure={low_ram_pressure} free_mb={}",
                        policy.free_mb
                    );
                    let _ = wm.hibernate_account(&app, &account_id);
                }
            })
            .ok();
    }
}

#[allow(clippy::too_many_arguments)]
fn build_embedded_webview(
    app: &AppHandle,
    main_window: &tauri::Window,
    label: &str,
    provider_id: &str,
    entry_url: Url,
    uuid: uuid::Uuid,
    mode: &str,
    fallback_dir: &std::path::Path,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> tauri::Result<tauri::Webview> {
    let app_for_popup = app.clone();
    let label_for_popup = label.to_string();
    let provider_for_nav = provider_id.to_string();
    let provider_for_popup = provider_id.to_string();

    // Keep allowlisted HTTPS popups/target="_blank" links inside THIS SAME embedded isolated WebView
    // instead of spawning an external Chrome or popup window.
    let mut builder = WebviewBuilder::new(label, WebviewUrl::External(entry_url))
        .on_navigation(move |url| is_allowed_navigation_url(&provider_for_nav, url))
        .on_new_window(move |url, _features| {
            if is_allowed_navigation_url(&provider_for_popup, &url) {
                if let Some(wv) = app_for_popup.get_webview(&label_for_popup) {
                    let _ = wv.navigate(url);
                }
            }
            NewWindowResponse::Deny
        });

    if mode == "named_profile" {
        builder = builder.profile_identifier(*uuid.as_bytes());
    } else {
        std::fs::create_dir_all(fallback_dir).map_err(tauri::Error::Io)?;
        builder = builder.data_directory(fallback_dir.to_path_buf());
    }

    main_window.add_child(
        builder,
        LogicalPosition::new(x, y),
        LogicalSize::new(width, height),
    )
}

fn compute_rgn_dims(logical_width: f64, logical_height: f64, scale_factor: f64) -> (i32, i32, i32) {
    let phys_w = (logical_width * scale_factor).round().max(1.0) as i32;
    let phys_h = (logical_height * scale_factor).round().max(1.0) as i32;
    let diam = ((EMBEDDED_CORNER_RADIUS_LOGICAL * scale_factor).round() * 2.0).max(2.0) as i32;
    (phys_w, phys_h, diam)
}

fn apply_bounds_and_corners(
    webview: &tauri::Webview,
    bounds: WebviewBounds,
    visible: bool,
    scale_factor: f64,
    update_region: bool,
) {
    if !visible || bounds.width < 10.0 || bounds.height < 10.0 {
        let _ = webview.hide();
        return;
    }

    let rect = Rect {
        position: LogicalPosition::new(bounds.x, bounds.y).into(),
        size: LogicalSize::new(bounds.width, bounds.height).into(),
    };
    let _ = webview.set_bounds(rect);
    let _ = webview.show();

    if update_region {
        apply_rounded_region(webview, bounds.width, bounds.height, scale_factor);
    }
}

/// Apply crisp Win32 rounded corners to the embedded child WebView2 container HWND.
#[cfg(windows)]
fn apply_rounded_region(
    webview: &tauri::Webview,
    logical_width: f64,
    logical_height: f64,
    scale_factor: f64,
) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn};

    let (phys_w, phys_h, diam) = compute_rgn_dims(logical_width, logical_height, scale_factor);

    let _ = webview.with_webview(move |platform_webview| {
        let mut parent_hwnd = Default::default();
        // SAFETY: `platform_webview.controller()` is a valid ICoreWebView2Controller
        // on Windows; `parent_hwnd` is initialized and receives its container HWND.
        if unsafe { platform_webview.controller().ParentWindow(&mut parent_hwnd) }.is_ok() {
            let raw_hwnd = parent_hwnd.0;
            if !raw_hwnd.is_null() {
                // SAFETY: Valid physical bounds; +1 accounts for Win32 exclusive right/bottom edges.
                let rgn = unsafe { CreateRoundRectRgn(0, 0, phys_w + 1, phys_h + 1, diam, diam) };
                if !rgn.is_null() {
                    // SAFETY: Windows takes ownership of `rgn` when `SetWindowRgn` returns nonzero.
                    let rc = unsafe { SetWindowRgn(raw_hwnd, rgn, 1) };
                    if rc == 0 {
                        unsafe {
                            DeleteObject(rgn);
                        }
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_rounded_region(
    _webview: &tauri::Webview,
    _logical_width: f64,
    _logical_height: f64,
    _scale_factor: f64,
) {
}

/// Suspend a hidden WebView2 renderer via official `ICoreWebView2_3::TrySuspend`.
/// Freezes JS/timers and slashes RAM consumption while preserving the live DOM/session.
/// Never mixed with `MemoryUsageTargetLevel::Low` per Microsoft WebView2 guidance.
#[cfg(windows)]
fn try_suspend_webview(webview: &tauri::Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows_core::Interface;

    let _ = webview.with_webview(|platform_webview| {
        // SAFETY: Valid ICoreWebView2Controller on Windows; `TrySuspend` is only
        // invoked while hidden so WebView2 suspends cleanly with zero visible flicker.
        unsafe {
            if let Ok(core) = platform_webview.controller().CoreWebView2() {
                if let Ok(core_3) = core.cast::<ICoreWebView2_3>() {
                    let _ = core_3.TrySuspend(None);
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn try_suspend_webview(_webview: &tauri::Webview) {}

/// Resume a suspended WebView2 renderer instantaneously via `ICoreWebView2_3::Resume`.
#[cfg(windows)]
fn resume_webview(webview: &tauri::Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows_core::Interface;

    let _ = webview.with_webview(|platform_webview| {
        // SAFETY: Valid ICoreWebView2Controller on Windows; resumes suspended renderer immediately.
        unsafe {
            if let Ok(core) = platform_webview.controller().CoreWebView2() {
                if let Ok(core_3) = core.cast::<ICoreWebView2_3>() {
                    let _ = core_3.Resume();
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn resume_webview(_webview: &tauri::Webview) {}
