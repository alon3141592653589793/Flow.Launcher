use std::io::Write;

use crate::paths;

const MAX_LOG_BYTES: u64 = 1024 * 1024;

pub fn log(message: &str) {
    let path = paths::log_file();
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|span| span.as_secs())
            .unwrap_or(0);
        let _ = writeln!(file, "[{}] {}", seconds, message);
    }
}

pub fn install() {
    let path = paths::log_file();
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > MAX_LOG_BYTES {
            let _ = std::fs::remove_file(&path);
        }
    }

    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log(&format!("panic: {}", info));
        previous(info);
    }));

    log("starting RustLauncher");
}
