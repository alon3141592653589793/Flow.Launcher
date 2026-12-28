use std::path::{Path, PathBuf};

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
}

/// Portable builds keep a data folder next to the exe; installed builds use APPDATA.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = exe_dir() {
        let portable = dir.join("data");
        if portable.is_dir() {
            return portable;
        }
    }
    match std::env::var("APPDATA") {
        Ok(base) => PathBuf::from(base).join("RustLauncher").join("Rust"),
        Err(_) => std::env::temp_dir().join("RustLauncher"),
    }
}

pub fn ensure_dir(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
}

fn in_data(name: &str) -> PathBuf {
    let dir = data_dir();
    ensure_dir(&dir);
    dir.join(name)
}

pub fn settings_file() -> PathBuf {
    in_data("settings.json")
}

pub fn index_cache_file() -> PathBuf {
    in_data("index.json")
}

pub fn history_file() -> PathBuf {
    in_data("history.json")
}

pub fn log_file() -> PathBuf {
    in_data("rustlauncher.log")
}

/// Flow Launcher's own plugin folder, read only.
pub fn flow_plugin_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(&appdata).join("FlowLauncher").join("Plugins"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join("FlowLauncher").join("Plugins"));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(&program_files).join("FlowLauncher").join("Plugins"));
    }
    candidates.into_iter().find(|dir| dir.is_dir())
}
