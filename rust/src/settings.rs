use std::path::PathBuf;

use crate::paths;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CustomHotkey {
    pub hotkey: String,
    pub query: String,
}

impl Default for CustomHotkey {
    fn default() -> Self {
        CustomHotkey {
            hotkey: String::new(),
            query: String::new(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub theme: String,
    pub max_results: usize,
    pub imported_from: String,
    pub autostart: bool,
    pub plugins_enabled: bool,
    pub plugin_dir: String,
    pub index_roots: Vec<String>,
    pub custom_query_hotkeys: Vec<CustomHotkey>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: "ctrl+alt+space".to_string(),
            theme: "dark".to_string(),
            max_results: 8,
            imported_from: String::new(),
            autostart: false,
            plugins_enabled: true,
            plugin_dir: String::new(),
            index_roots: Vec::new(),
            custom_query_hotkeys: Vec::new(),
        }
    }
}

impl Settings {
    pub fn dark(&self) -> bool {
        !self.theme.eq_ignore_ascii_case("light")
    }

    pub fn status_line(&self) -> String {
        let hotkey = self.hotkey.replace('+', " + ");
        if self.imported_from.is_empty() {
            format!("{} toggles RustLauncher", hotkey)
        } else {
            format!("{}  \u{00b7}  settings imported from {}", hotkey, self.imported_from)
        }
    }

    pub fn roots(&self) -> Vec<PathBuf> {
        self.index_roots
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .collect()
    }
}

pub fn save(settings: &Settings) {
    let path = paths::settings_file();
    if let Some(dir) = path.parent() {
        paths::ensure_dir(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(settings) {
        let temporary = path.with_extension("json.tmp");
        if std::fs::write(&temporary, text).is_ok() {
            let _ = std::fs::rename(&temporary, &path);
        }
    }
}

pub fn load() -> Option<Settings> {
    let text = std::fs::read_to_string(paths::settings_file()).ok()?;
    serde_json::from_str::<Settings>(&text).ok()
}

pub fn load_or_import() -> Settings {
    if let Some(settings) = load() {
        return settings;
    }
    let imported = crate::import::from_flow_launcher();
    save(&imported);
    imported
}
