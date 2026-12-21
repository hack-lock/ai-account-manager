use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager, State, Webview};
use tauri_plugin_updater::UpdaterExt;

use crate::db::{AccountRecord, Database, TaskRecord, TierInfo};
use crate::diagnostics::{
    check_network_for_provider, current_memory_policy, detect_chrome_path, launch_chrome_fallback,
    ChromeLaunchResult, MemoryPolicy, NetworkCheckResult,
};
use crate::error::{AppError, IpcError};
use crate::profiles::{get_webview2_info, wipe_account_profile, WebView2Info};
use crate::providers::{list_provider_info, ProviderInfo};
use crate::security::AppLockState;
use crate::windows::{RuntimeAccountStatus, WebviewBounds, WindowManager};

pub struct AppState {
    pub db: Database,
    pub local_data_dir: PathBuf,
    pub window_manager: WindowManager,
    pub lock: AppLockState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLockStatus {
    pub locked: bool,
    pub cooldown_secs: u64,
}

fn require_main_webview(webview: &Webview) -> Result<(), IpcError> {
    if webview.label() != "main" {
        return Err(IpcError::from(AppError::Validation(
            "Unauthorized webview context.".to_string(),
        )));
    }
    Ok(())
}

fn require_main_and_unlocked(webview: &Webview, state: &AppState) -> Result<(), IpcError> {
    require_main_webview(webview)?;
    if state.lock.is_locked() {
        return Err(IpcError::from(AppError::Locked));
    }
    Ok(())
}

#[tauri::command]
pub fn get_app_lock_status(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<AppLockStatus, IpcError> {
    require_main_webview(&webview)?;
    Ok(AppLockStatus {
        locked: state.lock.is_locked(),
        cooldown_secs: state.lock.cooldown_remaining_secs(),
    })
}

#[tauri::command]
pub fn unlock_app(
    webview: Webview,
    state: State<'_, AppState>,
    code: String,
) -> Result<AppLockStatus, IpcError> {
    require_main_webview(&webview)?;
    if let Err(err) = state.lock.verify_and_unlock(&code) {
        log::warn!("App unlock rejected");
        return Err(IpcError::from(err));
    }
    log::info!("App unlocked");
    Ok(AppLockStatus {
        locked: false,
        cooldown_secs: 0,
    })
}

#[tauri::command]
pub fn lock_app(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<AppLockStatus, IpcError> {
    require_main_webview(&webview)?;
    state.window_manager.hide_all(&app);
    state.lock.lock();
    log::info!("App locked");
    Ok(AppLockStatus {
        locked: true,
        cooldown_secs: state.lock.cooldown_remaining_secs(),
    })
}

#[tauri::command]
pub fn list_providers(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<Vec<ProviderInfo>, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    Ok(list_provider_info())
}

#[tauri::command]
pub fn list_accounts(
    webview: Webview,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<Vec<AccountRecord>, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state.db.list_accounts(&provider_id).map_err(IpcError::from)
}

#[tauri::command]
pub fn get_tier_info(
    webview: Webview,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<TierInfo, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state.db.get_tier_info(&provider_id).map_err(IpcError::from)
}

#[tauri::command]
pub fn add_account(
    webview: Webview,
    state: State<'_, AppState>,
    provider_id: String,
    label: String,
) -> Result<AccountRecord, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let record = state
        .db
        .add_account(&provider_id, &label)
        .map_err(IpcError::from)?;

    // Record detected WebView2 isolation mode right on creation.
    let pref = state
        .db
        .get_setting("isolation_preference")
        .ok()
        .flatten()
        .unwrap_or_else(|| "auto".to_string());
    let info = get_webview2_info(&pref);
    if info.active_mode != record.isolation_mode {
        let _ = state
            .db
            .update_account_isolation_mode(&record.id, &info.active_mode);
        return state.db.get_account(&record.id).map_err(IpcError::from);
    }

    Ok(record)
}

#[tauri::command]
pub fn rename_account(
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
    label: String,
) -> Result<AccountRecord, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state.db.rename_account(&id, &label).map_err(IpcError::from)
}

#[tauri::command]
pub fn set_account_pinned(
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
    is_pinned: bool,
) -> Result<AccountRecord, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .db
        .set_account_pinned(&id, is_pinned)
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn remove_account(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let account = state.db.get_account(&id).map_err(IpcError::from)?;
    state
        .window_manager
        .mark_deleting(&account.id)
        .map_err(IpcError::from)?;

    let cleanup_result = async {
        // Close open virtual browser window before wiping WebView2 profile files.
        state.window_manager.close_for_removal(&app, &account.id)?;

        // Wipe both fallback dir (if any) and named WebView2 profile with bounded retry.
        wipe_account_profile(
            &app,
            &state.local_data_dir,
            &account.id,
            &account.isolation_mode,
        )
        .await?;

        state.db.delete_account_row(&account.id)
    }
    .await;

    state.window_manager.clear_deleting(&account.id);
    cleanup_result.map_err(IpcError::from)
}

#[tauri::command]
pub async fn open_account_window(
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<String, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let app = webview.app_handle().clone();
    let account = state.db.get_account(&id).map_err(IpcError::from)?;
    let isolation_pref = state
        .db
        .get_setting("isolation_preference")
        .ok()
        .flatten()
        .unwrap_or_else(|| "auto".to_string());
    let mem_policy = current_memory_policy();
    let configured_max: usize = state
        .db
        .get_setting("max_open_windows")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(mem_policy.recommended_max_open);
    // Cap warm sessions safely on 4 GB / 8 GB RAM laptops; LRU auto-hibernates older hidden tabs.
    let max_open_windows = configured_max.min(mem_policy.recommended_max_open);
    let wv2_info = get_webview2_info(&isolation_pref);

    let actual_mode = state
        .window_manager
        .open_or_focus_account(
            app,
            state.local_data_dir.clone(),
            account.id.clone(),
            account.provider_id,
            account.label,
            account.isolation_mode.clone(),
            isolation_pref,
            wv2_info.major,
            max_open_windows,
            x,
            y,
            width,
            height,
        )
        .await
        .map_err(IpcError::from)?;

    if actual_mode != account.isolation_mode {
        let _ = state
            .db
            .update_account_isolation_mode(&account.id, &actual_mode);
    }
    let _ = state.db.touch_account_last_opened(&account.id);

    Ok(actual_mode)
}

#[tauri::command]
pub fn sync_account_webview_bounds(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
    bounds: WebviewBounds,
    visible: bool,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .window_manager
        .sync_bounds(&app, &id, bounds, visible)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn hide_all_account_webviews(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<(), IpcError> {
    require_main_webview(&webview)?;
    state.window_manager.hide_all(&app);
    Ok(())
}

#[tauri::command]
pub fn navigate_account_webview(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
    action: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let account = state.db.get_account(&id).map_err(IpcError::from)?;
    state
        .window_manager
        .navigate_account(&app, &account.id, &account.provider_id, &action)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn hibernate_account_window(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
) -> Result<bool, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .window_manager
        .hibernate_account(&app, &id)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn hibernate_all_windows(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<usize, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    Ok(state.window_manager.hibernate_all(&app))
}

#[tauri::command]
pub fn get_account_statuses(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<HashMap<String, RuntimeAccountStatus>, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    Ok(state.window_manager.snapshot_statuses())
}

#[tauri::command]
pub fn get_webview2_runtime_info(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<WebView2Info, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let pref = state
        .db
        .get_setting("isolation_preference")
        .ok()
        .flatten()
        .unwrap_or_else(|| "auto".to_string());
    Ok(get_webview2_info(&pref))
}

#[tauri::command]
pub fn get_theme_preference(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<String, IpcError> {
    require_main_webview(&webview)?;
    let val = state
        .db
        .get_setting("theme")
        .map_err(IpcError::from)?
        .unwrap_or_else(|| "auto".to_string());
    match val.as_str() {
        "auto" | "light" | "dark" => Ok(val),
        _ => Ok("auto".to_string()),
    }
}

#[tauri::command]
pub fn set_theme_preference(
    webview: Webview,
    state: State<'_, AppState>,
    theme: String,
) -> Result<(), IpcError> {
    require_main_webview(&webview)?;
    match theme.as_str() {
        "auto" | "light" | "dark" => state
            .db
            .set_setting("theme", &theme)
            .map_err(IpcError::from),
        _ => Err(IpcError::from(AppError::Validation(
            "Invalid theme preference.".to_string(),
        ))),
    }
}

#[tauri::command]
pub fn get_plain_settings(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<HashMap<String, String>, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state.db.get_plain_settings().map_err(IpcError::from)
}

#[tauri::command]
pub fn set_app_setting(
    webview: Webview,
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    match key.as_str() {
        "hibernate_minutes" => {
            let mins = value.parse::<u64>().map_err(|_| {
                IpcError::from(AppError::Validation(
                    "Invalid hibernate timeout.".to_string(),
                ))
            })?;
            if mins > 240 {
                return Err(IpcError::from(AppError::Validation(
                    "Hibernate timeout must be between 0 and 240 minutes.".to_string(),
                )));
            }
            state
                .db
                .set_setting(&key, &mins.to_string())
                .map_err(IpcError::from)
        }
        "max_open_windows" => {
            let cap = value.parse::<usize>().map_err(|_| {
                IpcError::from(AppError::Validation("Invalid window limit.".to_string()))
            })?;
            if !(1..=12).contains(&cap) {
                return Err(IpcError::from(AppError::Validation(
                    "Max open sessions must be between 1 and 12.".to_string(),
                )));
            }
            state
                .db
                .set_setting(&key, &cap.to_string())
                .map_err(IpcError::from)
        }
        "notifications_enabled" => match value.as_str() {
            "true" | "false" => state.db.set_setting(&key, &value).map_err(IpcError::from),
            _ => Err(IpcError::from(AppError::Validation(
                "Notifications toggle must be true or false.".to_string(),
            ))),
        },
        "theme" => match value.as_str() {
            "auto" | "light" | "dark" => state.db.set_setting(&key, &value).map_err(IpcError::from),
            _ => Err(IpcError::from(AppError::Validation(
                "Invalid theme preference.".to_string(),
            ))),
        },
        _ => Err(IpcError::from(AppError::Validation(
            "Setting cannot be modified directly.".to_string(),
        ))),
    }
}

#[tauri::command]
pub fn list_tasks(
    webview: Webview,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<Vec<TaskRecord>, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .db
        .list_tasks_for_provider(&provider_id)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn add_task(
    webview: Webview,
    state: State<'_, AppState>,
    account_id: String,
    title: String,
) -> Result<TaskRecord, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .db
        .add_task(&account_id, &title)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn update_task_status(
    webview: Webview,
    state: State<'_, AppState>,
    task_id: String,
    status: String,
) -> Result<TaskRecord, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state
        .db
        .update_task_status(&task_id, &status)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn delete_task(
    webview: Webview,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    state.db.delete_task(&task_id).map_err(IpcError::from)
}

#[tauri::command]
pub fn backup_database(
    webview: Webview,
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let trimmed = dest_path.trim();
    if trimmed.is_empty() {
        return Err(IpcError::from(AppError::Validation(
            "Invalid backup destination.".to_string(),
        )));
    }
    state
        .db
        .backup_to(std::path::Path::new(trimmed))
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn restore_database(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    src_path: String,
) -> Result<(), IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let trimmed = src_path.trim();
    if trimmed.is_empty() {
        return Err(IpcError::from(AppError::Validation(
            "Invalid backup source.".to_string(),
        )));
    }
    state.window_manager.hibernate_all(&app);
    state
        .db
        .restore_from(std::path::Path::new(trimmed))
        .map_err(IpcError::from)
}

#[tauri::command]
pub async fn check_network_connectivity(
    webview: Webview,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<NetworkCheckResult, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    check_network_for_provider(&provider_id).map_err(IpcError::from)
}

#[tauri::command]
pub fn is_chrome_available(webview: Webview, state: State<'_, AppState>) -> Result<bool, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    Ok(detect_chrome_path().is_some())
}

#[tauri::command]
pub fn open_account_in_chrome_fallback(
    webview: Webview,
    state: State<'_, AppState>,
    id: String,
) -> Result<ChromeLaunchResult, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let account = state.db.get_account(&id).map_err(IpcError::from)?;
    launch_chrome_fallback(&state.local_data_dir, &account.id, &account.provider_id)
        .map_err(IpcError::from)
}

#[tauri::command]
pub fn get_system_memory_info(
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<MemoryPolicy, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    Ok(current_memory_policy())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckInfo {
    pub available: bool,
    pub current_version: String,
    pub version: Option<String>,
    pub notes: Option<String>,
}

#[tauri::command]
pub async fn check_for_app_update(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<UpdateCheckInfo, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let updater = app
        .updater()
        .map_err(|e| IpcError::from(AppError::Internal(format!("Updater init failed: {e}"))))?;
    match updater.check().await {
        Ok(Some(update)) => Ok(UpdateCheckInfo {
            available: true,
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            version: Some(update.version),
            notes: update.body,
        }),
        Ok(None) => Ok(UpdateCheckInfo {
            available: false,
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            version: None,
            notes: None,
        }),
        Err(e) => Err(IpcError::from(AppError::Validation(format!(
            "Could not check for updates: {e}"
        )))),
    }
}

#[tauri::command]
pub async fn install_app_update(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
) -> Result<bool, IpcError> {
    require_main_and_unlocked(&webview, &state)?;
    let updater = app
        .updater()
        .map_err(|e| IpcError::from(AppError::Internal(format!("Updater init failed: {e}"))))?;
    let Some(update) = updater
        .check()
        .await
        .map_err(|e| IpcError::from(AppError::Validation(format!("Update check failed: {e}"))))?
    else {
        return Ok(false);
    };

    state.window_manager.hibernate_all(&app);
    let target_version = update.version.clone();
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            IpcError::from(AppError::Validation(format!(
                "Signed update verification or install failed: {e}"
            )))
        })?;
    log::info!("Signed update installed version={target_version}; restarting application");
    app.restart();
}
