const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub fn apply(enabled: bool) {
    let exe = match std::env::current_exe() {
        Ok(path) => path.to_string_lossy().to_string(),
        Err(_) => return,
    };

    let mut command = std::process::Command::new("reg");
    if enabled {
        command.args([
            "add",
            RUN_KEY,
            "/v",
            "RustLauncher",
            "/t",
            "REG_SZ",
            "/d",
            &format!("\"{}\"", exe),
            "/f",
        ]);
    } else {
        command.args(["delete", RUN_KEY, "/v", "RustLauncher", "/f"]);
    }
    crate::launch::hide(&mut command);
    let _ = command.output();
}
