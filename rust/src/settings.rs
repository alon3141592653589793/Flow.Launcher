use std::path::PathBuf;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub theme: String,
    pub max_results: usize,
    pub imported_from: String,
    /// Blur behind the window: "off", "acrylic", "mica" or "liquid_glass".
    pub blur: String,
    /// Index into glass::TINTS.
    pub glass_tint: i64,
    /// 0-100 strength of the tint painted over the blur.
    pub glass_tint_opacity: i64,
    /// 0-100 alpha handed to the Windows acrylic blur.
    pub glass_frost: i64,
    /// 0-100 strength of the specular highlight and edge.
    pub glass_highlight: i64,
    /// Corner radius of the glass surface, in pixels.
    pub glass_radius: i64,
    /// Rust settings tab: an explicit Flow Launcher plugin folder. Empty means
    /// the folder is detected from APPDATA / ProgramData.
    pub plugin_dir: String,
    /// Rust settings tab: whether launches remembered in history push results up.
    pub rank_history: bool,
    /// Rust settings tab: how many launched titles history keeps.
    pub history_size: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: "ctrl+alt+space".to_string(),
            theme: "dark".to_string(),
            max_results: 8,
            imported_from: String::new(),
            blur: "off".to_string(),
            glass_tint: 0,
            glass_tint_opacity: 55,
            glass_frost: 35,
            glass_highlight: 65,
            glass_radius: 14,
            plugin_dir: String::new(),
            rank_history: true,
            history_size: 500,
        }
    }
}

impl Settings {
    pub fn dark(&self) -> bool {
        !self.theme.eq_ignore_ascii_case("light")
    }

    pub fn status_line(&self) -> String {
        let hotkey = self.hotkey.replace('+', " + ");
        let mut line = if self.imported_from.is_empty() {
            format!("{} toggles RustLauncher", hotkey)
        } else {
            format!("{}  \u{00b7}  settings imported from {}", hotkey, self.imported_from)
        };
        line.push_str("  \u{00b7}  Ctrl + , for settings");
        line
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
            if let Ok(mut settings) = serde_json::from_str::<Settings>(&text) {
                // Earlier builds shipped the liquid glass surface as the default. An untouched
                // default now means "no blur", so the window matches Flow Launcher until the
                // user picks a blur themselves.
                if settings.blur == "liquid_glass"
                    && settings.glass_tint == 0
                    && settings.glass_tint_opacity == 55
                    && settings.glass_frost == 35
                    && settings.glass_highlight == 65
                    && settings.glass_radius == 14
                {
                    settings.blur = "off".to_string();
                    save(&settings);
                }
                return settings;
            }
        }
    }
    let imported = crate::import::from_flow_launcher();
    save(&imported);
    imported
}
