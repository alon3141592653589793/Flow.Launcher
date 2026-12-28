use std::path::PathBuf;

use crate::history::History;
use crate::paths;
use crate::settings::{CustomHotkey, Settings};

fn roots() -> Vec<(PathBuf, &'static str)> {
    let mut out: Vec<(PathBuf, &'static str)> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        out.push((PathBuf::from(&appdata).join("FlowLauncher"), "Flow Launcher"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        out.push((PathBuf::from(&local).join("FlowLauncher"), "Flow Launcher"));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        out.push((
            PathBuf::from(&program_files).join("FlowLauncher"),
            "Flow Launcher (portable)",
        ));
    }
    out
}

fn settings_paths() -> Vec<(PathBuf, &'static str)> {
    let mut out = Vec::new();
    for (root, label) in roots() {
        out.push((root.join("Settings").join("Settings.json"), label));
        out.push((root.join("UserData").join("Settings").join("Settings.json"), label));
    }
    out
}

/// Scans for an existing Flow Launcher configuration and maps it onto our own settings.
pub fn from_flow_launcher() -> Settings {
    for (path, label) in settings_paths() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(settings) = parse(&text, label) {
                return settings;
            }
        }
    }
    let mut settings = Settings::default();
    if let Some(dir) = paths::flow_plugin_dir() {
        settings.plugin_dir = dir.to_string_lossy().to_string();
    }
    settings
}

fn parse(text: &str, label: &str) -> Option<Settings> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut settings = Settings::default();

    if let Some(hotkey) = value.get("Hotkey").and_then(|item| item.as_str()) {
        let normalized = normalize_hotkey(hotkey);
        if !normalized.is_empty() {
            settings.hotkey = normalized;
        }
    }

    let theme = value
        .get("Theme")
        .and_then(|item| item.as_str())
        .unwrap_or_default()
        .to_lowercase();
    settings.theme = if theme.contains("light") {
        "light".to_string()
    } else {
        "dark".to_string()
    };

    let max = value
        .get("MaxResultsToShow")
        .and_then(|item| item.as_i64())
        .unwrap_or(8);
    settings.max_results = max.clamp(3, 30) as usize;

    settings.custom_query_hotkeys = custom_hotkeys(&value);

    if let Some(dir) = paths::flow_plugin_dir() {
        settings.plugin_dir = dir.to_string_lossy().to_string();
    }

    settings.imported_from = label.to_string();
    Some(settings)
}

fn custom_hotkeys(value: &serde_json::Value) -> Vec<CustomHotkey> {
    let mut out: Vec<CustomHotkey> = Vec::new();
    for key in ["CustomQueryHotkeySetting", "CustomQueryShortcutSetting"] {
        let list = match value.get(key).and_then(|item| item.as_array()) {
            Some(list) => list,
            None => continue,
        };
        for item in list {
            let hotkey = item.get("Hotkey").and_then(|v| v.as_str()).unwrap_or_default();
            let query = item.get("Query").and_then(|v| v.as_str()).unwrap_or_default();
            let normalized = normalize_hotkey(hotkey);
            if normalized.is_empty() || query.trim().is_empty() {
                continue;
            }
            out.push(CustomHotkey {
                hotkey: normalized,
                query: query.trim().to_string(),
            });
        }
    }
    out
}

pub fn seed_history() -> History {
    let mut history = History::default();
    for (root, _) in roots() {
        for rel in ["Settings/Favorites.json", "Favorites.json"] {
            if let Ok(text) = std::fs::read_to_string(root.join(rel)) {
                collect_favorites(&text, &mut history);
            }
        }
        for rel in ["Settings/History.json", "History.json"] {
            if let Ok(text) = std::fs::read_to_string(root.join(rel)) {
                collect_history(&text, &mut history);
            }
        }
        if !history.favorites.is_empty() || !history.recent.is_empty() {
            break;
        }
    }
    history
}

fn collect_favorites(text: &str, history: &mut History) {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return,
    };
    let list = match value.as_array() {
        Some(list) => list,
        None => return,
    };
    for item in list {
        let name = item
            .as_str()
            .map(|value| value.to_string())
            .or_else(|| item.get("Value").and_then(|v| v.as_str()).map(|v| v.to_string()))
            .or_else(|| item.get("Path").and_then(|v| v.as_str()).map(|v| v.to_string()));
        if let Some(name) = name {
            let path = PathBuf::from(name);
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                history.favorites.push(stem.to_string());
            }
        }
    }
}

fn collect_history(text: &str, history: &mut History) {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return,
    };
    let list = match value.as_array() {
        Some(list) => list,
        None => return,
    };
    for item in list {
        if let Some(query) = item.get("Query").and_then(|v| v.as_str()) {
            if !query.trim().is_empty() {
                history.recent.push(query.trim().to_string());
            }
        }
    }
    history.recent.truncate(50);
}

fn normalize_hotkey(spec: &str) -> String {
    spec.split('+')
        .map(|part| part.trim().to_lowercase().replace(' ', ""))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("+")
}
