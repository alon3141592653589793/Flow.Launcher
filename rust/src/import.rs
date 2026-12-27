use crate::settings::Settings;
use std::path::PathBuf;

fn candidates() -> Vec<(PathBuf, &'static str)> {
    let mut out: Vec<(PathBuf, &'static str)> = Vec::new();
    let settings = ["Settings/Settings.json", "UserData/Settings/Settings.json"];

    if let Ok(appdata) = std::env::var("APPDATA") {
        for rel in settings {
            out.push((PathBuf::from(&appdata).join("FlowLauncher").join(rel), "Flow Launcher"));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        for rel in settings {
            out.push((PathBuf::from(&local).join("FlowLauncher").join(rel), "Flow Launcher"));
        }
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        for rel in settings {
            out.push((
                PathBuf::from(&program_files).join("FlowLauncher").join(rel),
                "Flow Launcher (portable)",
            ));
        }
    }
    out
}

/// Scans for an existing Flow Launcher configuration and maps it onto our own settings.
pub fn from_flow_launcher() -> Settings {
    for (path, label) in candidates() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(settings) = parse(&text, label) {
                return settings;
            }
        }
    }
    Settings::default()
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

    settings.imported_from = label.to_string();
    Some(settings)
}

fn normalize_hotkey(spec: &str) -> String {
    spec.split('+')
        .map(|part| part.trim().to_lowercase().replace(' ', ""))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("+")
}
