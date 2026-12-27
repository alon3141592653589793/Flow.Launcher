slint::include_modules!();

mod glass;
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

/// Pushes the saved blur options into the UI and applies the native blur.
fn paint_glass(ui: &AppWindow, config: &settings::Settings) {
    let applied = glass::apply(ui.window(), config);
    let (base, scrim, sheen, edge) = glass::layers(config);

    ui.set_glass_on(applied);
    ui.set_glass_base(base);
    ui.set_glass_scrim(scrim);
    ui.set_glass_sheen(sheen);
    ui.set_glass_edge(edge);
    ui.set_glass_radius(config.glass_radius.clamp(0, 30) as i32);
    ui.set_glass_mode(config.blur.as_str().into());
    ui.set_glass_tint(config.glass_tint.clamp(0, 4) as i32);
    ui.set_glass_tint_opacity(config.glass_tint_opacity.clamp(0, 100) as i32);
    ui.set_glass_frost(config.glass_frost.clamp(0, 100) as i32);
    ui.set_glass_highlight(config.glass_highlight.clamp(0, 100) as i32);
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let config = Rc::new(RefCell::new(settings::load_or_import()));
    let limit = config.borrow().max_results;

    ui.set_dark_mode(config.borrow().dark());
    paint_glass(&ui, &config.borrow());

    let host = Rc::new(RefCell::new(plugins::Host::new()));
    host.borrow_mut().load();
    let plugin_count = host.borrow().names().len();
    let status = {
        let line = config.borrow().status_line();
        if plugin_count > 0 {
            format!("{}  \u{00b7}  {} Flow plugins", line, plugin_count)
        } else {
            line
        }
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

    // Blur panel: every change is saved and re-applied straight away.
    ui.on_glass_changed({
        let weak = ui.as_weak();
        let config = config.clone();
        move || {
            let ui = match weak.upgrade() {
                Some(ui) => ui,
                None => return,
            };
            let mut next = config.borrow().clone();
            next.blur = ui.get_glass_mode().to_string();
            next.glass_tint = ui.get_glass_tint() as i64;
            next.glass_tint_opacity = ui.get_glass_tint_opacity() as i64;
            next.glass_frost = ui.get_glass_frost() as i64;
            next.glass_highlight = ui.get_glass_highlight() as i64;
            next.glass_radius = ui.get_glass_radius() as i64;
            settings::save(&next);
            *config.borrow_mut() = next.clone();
            paint_glass(&ui, &next);
        }
    });

    let _hotkeys = hotkey::install(&config.borrow().hotkey);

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
