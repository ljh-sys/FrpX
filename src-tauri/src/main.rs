#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod frpc;
mod github;
mod platform;
mod settings;
mod state;
#[cfg(test)]
mod testutil;

use state::AppState;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, RunEvent, WindowEvent,
};
use tauri_plugin_autostart::MacosLauncher;

fn show_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    // reqwest is built without a default TLS crypto provider; install ring.
    #[allow(deprecated)] // ring provider is sufficient here (no post-quantum requirement)
    let _ = rustls::crypto::ring::default_provider().install_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let state = AppState::new(app.handle().clone())?;
            if state.inner.settings().auto_start_frpc {
                let st = state.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Err(e) = st.inner.frpc.start() {
                        eprintln!("auto-start frpc failed: {e}");
                    }
                });
            }
            app.manage(state);

            let show = MenuItem::with_id(app, "show", "显示 FrpX", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            TrayIconBuilder::new()
                .icon(
                    app.default_window_icon()
                        .cloned()
                        .unwrap_or_else(|| {
                            tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))
                                .expect("valid tray icon png")
                        }),
                )
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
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
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() != "main" {
                    return;
                }
                let state = window.state::<AppState>();
                if state.inner.settings().close_behavior == "tray" {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    api.prevent_close();
                    let app = window.app_handle().clone();
                    let st = state.inner.clone();
                    std::thread::spawn(move || {
                        st.frpc.stop();
                        app.exit(0);
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::has_frpc,
            commands::get_status,
            commands::start_frpc,
            commands::stop_frpc,
            commands::get_config,
            commands::save_config,
            commands::get_versions,
            commands::download_version,
            commands::uninstall_frpc,
            commands::get_logs,
            commands::get_logs_since,
            commands::clear_logs,
            commands::get_settings,
            commands::save_settings,
            commands::get_app_version,
            commands::get_update_capability,
        ])
        .build(tauri::generate_context!())
        .expect("error while building FrpX")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<AppState>().inner.frpc.stop();
            }
        });
}
