slint::include_modules!();

mod history;
mod hotkey;
mod import;
mod launch;
mod plugins;
mod providers;
mod search;
mod settings;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ModelRc, VecModel};

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let settings = settings::load_or_import();
    let limit = settings.max_results;

    ui.set_dark_mode(settings.dark());

    let host = Rc::new(RefCell::new(plugins::Host::new()));
    host.borrow_mut().load();
    let plugin_count = host.borrow().names().len();
    let status = if plugin_count > 0 {
        format!("{}  \u{00b7}  {} Flow plugins", settings.status_line(), plugin_count)
    } else {
        settings.status_line()
    };
    ui.set_status_text(status.into());

    let engine = Rc::new(RefCell::new(search::Engine::new(host.clone())));
    engine.borrow_mut().prime();

    let mut initial = engine.borrow_mut().query("");
    initial.truncate(limit);
    ui.set_results(ModelRc::new(VecModel::from(initial)));
    ui.set_selected(0);

    ui.on_query_changed({
        let weak = ui.as_weak();
        let engine = engine.clone();
        move |text| {
            let mut items = engine.borrow_mut().query(text.as_str());
            items.truncate(limit);
            if let Some(ui) = weak.upgrade() {
                ui.set_results(ModelRc::new(VecModel::from(items)));
                ui.set_selected(0);
            }
        }
    });

    ui.on_accept_selected({
        let weak = ui.as_weak();
        let engine = engine.clone();
        let host = host.clone();
        move || {
            let ui = match weak.upgrade() {
                Some(ui) => ui,
                None => return,
            };
            let index = ui.get_selected().max(0) as usize;
            let action = engine.borrow().target_at(index);
            if let Some(action) = action {
                engine.borrow_mut().record(index);
                launch::run(&action, &host);
                let _ = ui.hide();
            }
        }
    });

    ui.on_dismiss({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        }
    });

    let _hotkeys = hotkey::install(&settings.hotkey);

    let ticker = slint::Timer::default();
    ticker.start(slint::TimerMode::Repeated, Duration::from_millis(40), {
        let weak = ui.as_weak();
        move || {
            if !hotkey::pressed() {
                return;
            }
            if let Some(ui) = weak.upgrade() {
                if ui.window().is_visible() {
                    let _ = ui.hide();
                } else {
                    let _ = ui.show();
                }
            }
        }
    });

    let _keep_alive = ticker;
    ui.run()
}
