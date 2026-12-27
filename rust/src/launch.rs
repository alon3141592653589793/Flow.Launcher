use crate::plugins::Host;
use crate::search::Action;
use std::cell::RefCell;
use std::rc::Rc;

pub fn run(action: &Action, host: &Rc<RefCell<Host>>) {
    match action {
        Action::Open(path) => {
            let _ = open::that(path);
        }
        Action::Url(url) => {
            let _ = open::that(url);
        }
        Action::Run(command) => {
            let _ = std::process::Command::new("cmd").args(["/C", command.as_str()]).spawn();
        }
        Action::Copy(text) => {
            let line = format!("echo {}| clip", text);
            let _ = std::process::Command::new("cmd").args(["/C", line.as_str()]).spawn();
        }
        Action::Plugin {
            plugin,
            method,
            parameters,
        } => {
            host.borrow_mut().execute(*plugin, method, parameters.clone());
        }
        Action::System(id) => run_system(id),
    }
}

fn run_system(id: &str) {
    match id {
        "shutdown" => spawn("shutdown", &["/s", "/t", "0"]),
        "restart" => spawn("shutdown", &["/r", "/t", "0"]),
        "logoff" => spawn("shutdown", &["/l"]),
        "lock" => spawn("rundll32.exe", &["user32.dll,LockWorkStation"]),
        "sleep" => spawn("rundll32.exe", &["powrprof.dll", "SetSuspendState", "0,1,0"]),
        "settings" => {
            if let Some(dir) = crate::settings::data_dir() {
                let _ = open::that(dir);
            }
        }
        "quit" => std::process::exit(0),
        _ => {}
    }
}

fn spawn(program: &str, args: &[&str]) {
    let mut command = std::process::Command::new(program);
    command.args(args);
    let _ = command.spawn();
}
