use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct StartMenuApp {
    pub name: String,
    pub path: String,
}

/// User and all-users Start Menu Programs folders.
fn start_menu_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(
            Path::new(&appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    }
    if let Some(program_data) = std::env::var_os("ProgramData") {
        dirs.push(
            Path::new(&program_data)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    } else if let Some(all_users) = std::env::var_os("ALLUSERSPROFILE") {
        dirs.push(
            Path::new(&all_users)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    }
    dirs
}

/// Built-in Windows folders that hold system or administrative tools.
fn is_system_folder(folder: &str) -> bool {
    let folder = folder.to_lowercase();
    folder == "startup"
        || folder == "inicio"
        || folder.contains("administrativ")
        || folder == "windows tools"
        || folder == "herramientas de windows"
        || folder == "system tools"
        || folder == "herramientas del sistema"
        || folder == "windows powershell"
}

/// System or administrative tools and uninstallers that users rarely want in a launcher.
/// Users can still add them by hand from Settings.
fn should_skip_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if lower == "services" || lower == "servicios" {
        return true;
    }
    [
        "uninstall",
        "desinstalar",
        "defrag",
        "desfragment",
        "disk cleanup",
        "liberador de espacio",
        "event viewer",
        "visor de eventos",
        "task scheduler",
        "programador de tareas",
        "registry editor",
        "editor del registro",
        "computer management",
        "administracion de equipos",
        "system information",
        "informacion del sistema",
        "resource monitor",
        "monitor de recursos",
        "performance monitor",
        "monitor de rendimiento",
        "windows powershell",
        "command prompt",
        "simbolo del sistema",
        "recovery drive",
        "unidad de recuperacion",
    ]
    .iter()
    .any(|keyword| lower.contains(keyword))
}

fn collect(dir: &Path, apps: &mut Vec<StartMenuApp>, seen_paths: &mut HashSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let folder = entry.file_name().to_string_lossy().to_lowercase();
            if is_system_folder(&folder) {
                continue;
            }
            collect(&path, apps, seen_paths);
            continue;
        }

        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext = ext.to_lowercase();
        if ext != "lnk" && ext != "exe" {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let name = stem.trim();
        if name.is_empty() || should_skip_name(name) {
            continue;
        }

        let path_str = path.to_string_lossy().to_string();
        if !seen_paths.insert(path_str.to_lowercase()) {
            continue;
        }

        apps.push(StartMenuApp {
            name: name.to_string(),
            path: path_str,
        });
    }
}

/// Adds extra apps (for example, from the shell AppsFolder) to a scanned list.
/// Apps already listed by name, empty names and skipped system tools are ignored.
pub fn merge_extra(apps: &mut Vec<StartMenuApp>, extra: Vec<StartMenuApp>) {
    let mut seen_names: HashSet<String> = apps.iter().map(|a| a.name.to_lowercase()).collect();
    for app in extra {
        let name = app.name.trim();
        if name.is_empty() || should_skip_name(name) {
            continue;
        }
        if seen_names.insert(name.to_lowercase()) {
            apps.push(app);
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}

/// Lists Start Menu programs from both the user and all-users folders.
pub fn scan() -> Vec<StartMenuApp> {
    let mut apps = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut seen_names = HashSet::new();

    // Check the user folder first so its shortcuts take priority on name conflicts.
    for dir in start_menu_dirs() {
        let mut found = Vec::new();
        collect(&dir, &mut found, &mut seen_paths);
        found.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        for app in found {
            if seen_names.insert(app.name.to_lowercase()) {
                apps.push(app);
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}
