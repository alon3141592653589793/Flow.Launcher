use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

const MAX_FILES: usize = 20000;
const CACHE_VERSION: u32 = 2;
const CACHE_MAX_AGE: u64 = 86400;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub enum Kind {
    App,
    File,
    Command,
    Url,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    pub subtitle: String,
    pub kind: Kind,
    pub target: String,
}

#[derive(Serialize, Deserialize)]
struct Cache {
    version: u32,
    built: u64,
    roots: Vec<String>,
    entries: Vec<Entry>,
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0)
}

pub fn build(extra_roots: &[PathBuf]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    scan_start_menu(&mut entries);
    scan_path(&mut entries);

    let mut folders: Vec<PathBuf> = Vec::new();
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(profile);
        folders.push(base.join("Desktop"));
        folders.push(base.join("Downloads"));
        folders.push(base.join("Documents"));
    }
    for root in extra_roots {
        folders.push(root.clone());
    }
    scan_folders(&mut entries, &folders);
    builtin(&mut entries);

    entries.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    entries.dedup_by(|a, b| a.title.eq_ignore_ascii_case(&b.title) && a.kind == b.kind);
    entries
}

fn push(entries: &mut Vec<Entry>, title: &str, subtitle: &str, kind: Kind, target: String) {
    if title.trim().is_empty() {
        return;
    }
    entries.push(Entry {
        title: title.to_string(),
        subtitle: subtitle.to_string(),
        kind,
        target,
    });
}

fn scan_start_menu(entries: &mut Vec<Entry>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
    }
    if let Ok(programdata) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(programdata).join("Microsoft/Windows/Start Menu/Programs"));
    }
    for root in roots {
        for item in WalkDir::new(&root).max_depth(4).into_iter().filter_map(|e| e.ok()) {
            let path = item.path();
            let is_link = path
                .extension()
                .map(|ext| ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url"))
                .unwrap_or(false);
            if !is_link {
                continue;
            }
            if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                push(entries, name, "Application", Kind::App, path.to_string_lossy().to_string());
            }
        }
    }
}

fn scan_path(entries: &mut Vec<Entry>) {
    let path = match std::env::var("PATH") {
        Ok(value) => value,
        Err(_) => return,
    };
    for dir in path.split(';') {
        let dir = dir.trim();
        if dir.is_empty() {
            continue;
        }
        let listing = match std::fs::read_dir(dir) {
            Ok(listing) => listing,
            Err(_) => continue,
        };
        for item in listing.filter_map(|e| e.ok()) {
            let path = item.path();
            let is_exe = path
                .extension()
                .map(|ext| ext.eq_ignore_ascii_case("exe"))
                .unwrap_or(false);
            if !is_exe {
                continue;
            }
            let name = match path.file_stem().and_then(|s| s.to_str()) {
                Some(name) => name,
                None => continue,
            };
            let lower = name.to_lowercase();
            if lower.starts_with("unins") || lower.starts_with("setup") {
                continue;
            }
            push(
                entries,
                name,
                dir,
                Kind::Command,
                format!("\"{}\"", path.to_string_lossy()),
            );
        }
    }
}

fn scan_folders(entries: &mut Vec<Entry>, folders: &[PathBuf]) {
    let mut count = 0usize;
    for root in folders {
        for item in WalkDir::new(root).max_depth(3).into_iter().filter_map(|e| e.ok()) {
            if !item.file_type().is_file() {
                continue;
            }
            let path = item.path();
            let name = match path.file_name().and_then(|s| s.to_str()) {
                Some(name) => name,
                None => continue,
            };
            let parent = path
                .parent()
                .and_then(|p| p.to_str())
                .unwrap_or_default()
                .to_string();
            push(entries, name, &parent, Kind::File, path.to_string_lossy().to_string());
            count += 1;
            if count > MAX_FILES {
                return;
            }
        }
    }
}

fn builtin(entries: &mut Vec<Entry>) {
    let commands: [(&str, &str, &str); 8] = [
        ("Settings", "Windows settings", "start ms-settings:"),
        ("Task Manager", "System", "taskmgr"),
        ("Control Panel", "System", "control"),
        ("Recycle Bin", "System", "start shell:RecycleBinFolder"),
        ("Device Manager", "System", "devmgmt.msc"),
        ("Services", "System", "services.msc"),
        ("Programs and Features", "System", "start appwiz.cpl"),
        ("Registry Editor", "System", "regedit"),
    ];
    for (title, subtitle, target) in commands {
        push(entries, title, subtitle, Kind::Command, target.to_string());
    }
}

pub fn load_cache(roots: &[String]) -> Option<Vec<Entry>> {
    let text = std::fs::read_to_string(crate::paths::index_cache_file()).ok()?;
    let cache: Cache = serde_json::from_str(&text).ok()?;
    if cache.version != CACHE_VERSION || cache.roots.as_slice() != roots {
        return None;
    }
    if now().saturating_sub(cache.built) > CACHE_MAX_AGE {
        return None;
    }
    Some(cache.entries)
}

pub fn save_cache(roots: &[String], entries: &[Entry]) {
    let cache = Cache {
        version: CACHE_VERSION,
        built: now(),
        roots: roots.to_vec(),
        entries: entries.to_vec(),
    };
    if let Ok(text) = serde_json::to_string(&cache) {
        let _ = std::fs::write(crate::paths::index_cache_file(), text);
    }
}
