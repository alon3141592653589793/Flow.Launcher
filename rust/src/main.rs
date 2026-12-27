slint::include_modules!();

mod hotkey;
mod launch;
mod search;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ModelRc, VecModel};

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;

    let engine = Rc::new(RefCell::new(search::Engine::new()));
    engine.borrow_mut().prime();

    let mut initial = engine.borrow_mut().query("");
    initial.truncate(8);
    ui.set_results(ModelRc::new(VecModel::from(initial)));
    ui.set_selected(0);
    ui.set_status_text("Ctrl + Alt + Space toggles RustLauncher".into());

    ui.on_query_changed({
        let weak = ui.as_weak();
        let engine = engine.clone();
        move |text| {
            let mut items = engine.borrow_mut().query(text.as_str());
            items.truncate(8);
            if let Some(ui) = weak.upgrade() {
                ui.set_results(ModelRc::new(VecModel::from(items)));
                ui.set_selected(0);
            }
        }
    });

    ui.on_accept_selected({
        let weak = ui.as_weak();
        let engine = engine.clone();
        move || {
            let ui = match weak.upgrade() {
                Some(ui) => ui,
                None => return,
            };
            let index = ui.get_selected().max(0) as usize;
            if let Some(action) = engine.borrow().target_at(index) {
                launch::run(&action);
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

    let _hotkeys = hotkey::install();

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
