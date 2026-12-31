mod start_menu;
#[cfg(windows)]
mod shell;

use std::{collections::HashMap, sync::Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::path::Path;

use tauri::{
    Manager, State,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+Space";

#[derive(Default)]
struct LauncherShortcutState(Mutex<Option<String>>);

#[derive(Default)]
struct AppIconCache(Mutex<HashMap<String, Option<String>>>);

/// Extracts a file icon and encodes it as a PNG data URL.
fn extract_icon(path: &str) -> Option<String> {
    let icon = file_icon_provider::get_file_icon(path, 48).ok()?;
    if icon.width == 0 || icon.height == 0 {
        return None;
    }

    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, icon.width, icon.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&icon.pixels).ok()?;
    }

    Some(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(png_bytes)
    ))
}

/// Returns the icon of an app or shortcut as a PNG data URL, or null on failure.
#[tauri::command]
async fn get_app_icon(
    state: State<'_, AppIconCache>,
    path: String,
) -> Result<Option<String>, String> {
    let key = path.to_lowercase();
    if let Some(cached) = state.0.lock().map_err(|e| e.to_string())?.get(&key).cloned() {
        return Ok(cached);
    }

    let result = tauri::async_runtime::spawn_blocking(move || extract_icon(&path))
        .await
        .map_err(|e| e.to_string())?;

    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .insert(key, result.clone());
    Ok(result)
}

/// Shows and focuses the launcher window.
fn show_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Toggles the launcher window when the global shortcut is pressed.
fn toggle_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        let focused = window.is_focused().unwrap_or(false);
        if visible && focused {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

/// Registers a new global shortcut and restores the previous one on failure.
#[tauri::command]
fn set_global_shortcut(
    app: tauri::AppHandle,
    state: State<'_, LauncherShortcutState>,
    shortcut: String,
) -> Result<(), String> {
    let shortcut = shortcut.trim().to_string();
    if shortcut.is_empty() {
        return Err("El atajo no puede estar vacio".into());
    }

    let parsed: Shortcut = shortcut
        .parse()
        .map_err(|_| format!("Atajo invalido: {shortcut}"))?;

    let gs = app.global_shortcut();
    let previous = state.0.lock().map_err(|e| e.to_string())?.clone();

    if let Some(ref prev) = previous {
        let _ = gs.unregister(prev.as_str());
    }

    if let Err(err) = gs.register(parsed) {
        // Restore the previous shortcut so the launcher keeps working.
        if let Some(ref prev) = previous {
            let _ = gs.register(prev.as_str());
        }
        return Err(format!("No se pudo registrar {shortcut}: {err}"));
    }

    *state.0.lock().map_err(|e| e.to_string())? = Some(shortcut);
    Ok(())
}

/// Returns the programs found in the user and all-users Start Menu folders.
#[tauri::command]
fn scan_start_menu() -> Vec<start_menu::StartMenuApp> {
    start_menu::scan()
}

/// Opens an application or file with the default Windows handler.
#[tauri::command]
fn launch_app(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("La ruta esta vacia".into());
    }
    if !Path::new(path).exists() {
        return Err(format!("La ruta no existe: {path}"));
    }
    // Launch through the desktop shell so the new process does not inherit
    // Catapulta's RedirectionGuard, which blocks tools like VS Code from
    // following pnpm junctions in node_modules.
    #[cfg(windows)]
    if shell::launch(path).is_ok() {
        return Ok(());
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| format!("No se pudo abrir: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(LauncherShortcutState::default())
        .manage(AppIconCache::default())
        // Must be the first plugin: a second launch shows the existing window instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_launcher(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_launcher(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            if app
                .global_shortcut()
                .register(DEFAULT_SHORTCUT)
                .is_ok()
            {
                let state = app.state::<LauncherShortcutState>();
                *state.0.lock().unwrap() = Some(DEFAULT_SHORTCUT.to_string());
            }

            // Tray icon: open the launcher or quit from the Windows notification area.
            let open_item = MenuItem::with_id(app, "open", "Abrir", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;
            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("Catapulta")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_launcher(app),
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
                        show_launcher(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            set_global_shortcut,
            launch_app,
            scan_start_menu,
            get_app_icon
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
