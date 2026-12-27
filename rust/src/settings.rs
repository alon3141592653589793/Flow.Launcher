use std::path::PathBuf;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub theme: String,
    pub max_results: usize,
    pub imported_from: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: "ctrl+alt+space".to_string(),
            theme: "dark".to_string(),
            max_results: 8,
            imported_from: String::new(),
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
            format!("{}  ·  settings imported from {}", hotkey, self.imported_from)
        }
    }
}

pub fn data_dir() -> Option<PathBuf> {
    // A "data" folder next to the executable makes the build portable: everything
    // stays with the app instead of the user profile. Scoop keeps that folder.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable = dir.join("data");
            if portable.is_dir() {
                return Some(portable);
            }
        }
    }
    let base = std::env::var("APPDATA").ok()?;
    Some(PathBuf::from(base).join("RustLauncher").join("Rust"))
}

fn path() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("settings.json"))
}

pub fn save(settings: &Settings) {
    if let Some(path) = path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(settings) {
            let _ = std::fs::write(path, text);
        }
    }
}

pub fn load_or_import() -> Settings {
    if let Some(path) = path() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str::<Settings>(&text) {
                return settings;
            }
        }
    }
    let imported = crate::import::from_flow_launcher();
    save(&imported);
    imported
}
