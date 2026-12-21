mod commands;
mod db;
mod diagnostics;
mod error;
mod profiles;
mod providers;
mod security;
mod windows;

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

use crate::commands::AppState;
use crate::db::Database;
use crate::windows::WindowManager;

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Show AI Account Manager", true, None::<&str>)?;
    let lock_item = MenuItem::with_id(app, "lock_app", "Lock App", true, None::<&str>)?;
    let hibernate_all_item = MenuItem::with_id(
        app,
        "hibernate_all",
        "Hibernate All Accounts",
        true,
        None::<&str>,
    )?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &lock_item,
            &hibernate_all_item,
            &sep,
            &quit_item,
        ],
    )?;

    let mut tray_builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("AI ACCOUNT MANAGER")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main_window(app),
            "lock_app" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.window_manager.hide_all(app);
                    state.lock.lock();
                    let _ = app.emit_to("main", "app-lock-changed", true);
                    log::info!("Tray action: app locked");
                }
            }
            "hibernate_all" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let count = state.window_manager.hibernate_all(app);
                    log::info!("Tray action: hibernated {count} session(s)");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray_builder = tray_builder.icon(icon.clone());
    }

    tray_builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance MUST be registered first so a second launch focuses the running app.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        // Restore main window size/position cleanly without tracking child webviews.
        .plugin(tauri_plugin_window_state::Builder::new().build())
        // Local redacted operational logging (never logs passwords, cookies, or tokens).
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(2 * 1024 * 1024)
                .rotation_strategy(RotationStrategy::KeepOne)
                .targets([Target::new(TargetKind::LogDir {
                    file_name: Some("app".to_string()),
                })])
                .format(|out, message, record| {
                    let safe = security::redact_sensitive(&message.to_string());
                    out.finish(format_args!("[{}] {}", record.level(), safe))
                })
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let local_data_dir = app.path().app_local_data_dir()?;
            let db_path = local_data_dir.join("data").join("manager.sqlite");
            let db = Database::open_at(&db_path).map_err(|e| {
                let msg = security::redact_sensitive(&e.to_string());
                Box::new(std::io::Error::other(msg))
            })?;

            let window_manager = WindowManager::new();
            window_manager.spawn_hibernation_monitor(app.handle().clone());

            app.manage(AppState {
                db,
                local_data_dir,
                window_manager,
                lock: security::AppLockState::new(),
            });
            setup_tray(app)?;
            log::info!("AI ACCOUNT MANAGER started cleanly (locked)");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_lock_status,
            commands::unlock_app,
            commands::lock_app,
            commands::list_providers,
            commands::list_accounts,
            commands::get_tier_info,
            commands::add_account,
            commands::rename_account,
            commands::set_account_pinned,
            commands::remove_account,
            commands::open_account_window,
            commands::sync_account_webview_bounds,
            commands::hide_all_account_webviews,
            commands::navigate_account_webview,
            commands::hibernate_account_window,
            commands::hibernate_all_windows,
            commands::get_account_statuses,
            commands::get_webview2_runtime_info,
            commands::get_theme_preference,
            commands::set_theme_preference,
            commands::get_plain_settings,
            commands::set_app_setting,
            commands::list_tasks,
            commands::add_task,
            commands::update_task_status,
            commands::delete_task,
            commands::backup_database,
            commands::restore_database,
            commands::check_network_connectivity,
            commands::is_chrome_available,
            commands::open_account_in_chrome_fallback,
            commands::get_system_memory_info,
            commands::check_for_app_update,
            commands::install_app_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI ACCOUNT MANAGER");
}
