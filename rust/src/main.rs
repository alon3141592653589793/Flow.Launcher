#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

slint::include_modules!();

mod glass;
mod history;
mod hotkey;
mod icons;
mod import;
mod launch;
mod plugins;
mod providers;
mod search;
mod settings;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use slint::{ModelRc, SharedString, VecModel};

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
    let limit = Rc::new(Cell::new(config.borrow().max_results.clamp(3, 30)));

    ui.set_dark_mode(config.borrow().dark());
    paint_glass(&ui, &config.borrow());

    let host = Rc::new(RefCell::new(plugins::Host::new()));
    host.borrow_mut().load(&config.borrow().plugin_dir);
    let names = host.borrow().names();
    let plugin_count = names.len();

    let status = {
        let line = config.borrow().status_line();
        if plugin_count > 0 {
            format!("{}  \u{00b7}  {} Flow plugins", line, plugin_count)
        } else {
            line
        }
    };
    ui.set_status_text(status.into());

    {
        let cfg = config.borrow();
        ui.set_hotkey_text(cfg.hotkey.replace('+', " + ").into());
        ui.set_max_results(limit.get() as i32);
        ui.set_theme(cfg.theme.as_str().into());
        ui.set_plugin_dir(cfg.plugin_dir.as_str().into());
        ui.set_rank_history(cfg.rank_history);
        ui.set_history_size(cfg.history_size.clamp(0, 2000) as i32);
        let origin = if cfg.imported_from.is_empty() {
            "RustLauncher defaults".to_string()
        } else {
            format!("Imported from {}", cfg.imported_from)
        };
        ui.set_imported_from(origin.into());
    }

    let plugin_names: Vec<SharedString> = names.iter().map(|name| SharedString::from(name.as_str())).collect();
    ui.set_plugin_names(ModelRc::new(VecModel::from(plugin_names)));
    ui.set_data_folder(
        settings::data_dir()
            .map(|dir| dir.to_string_lossy().to_string())
            .unwrap_or_else(|| "no data folder".to_string())
            .into(),
    );
    ui.set_version_text(
        format!(
            "RustLauncher {}  \u{00b7}  Rust port of Flow Launcher",
            env!("CARGO_PKG_VERSION")
        )
        .into(),
    );

    let engine = Rc::new(RefCell::new(search::Engine::new(
        host.clone(),
        config.borrow().rank_history,
        config.borrow().history_size,
    )));
    // Flow Launcher opens with an empty box. The index is built once the window is up, so a
    // cold disk never delays the window appearing.
    let empty: Vec<ResultItem> = Vec::new();
    ui.set_results(ModelRc::new(VecModel::from(empty)));
    ui.set_selected(0);
    {
        let engine = engine.clone();
        slint::Timer::single_shot(Duration::from_millis(50), move || {
            engine.borrow_mut().prime();
        });
    }

    ui.on_query_changed({
        let weak = ui.as_weak();
        let engine = engine.clone();
        let limit = limit.clone();
        move |text| {
            let mut items = engine.borrow_mut().query(text.as_str());
            items.truncate(limit.get());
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
                ui.set_query("".into());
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

    // Settings window: every change is saved and re-applied straight away.
    ui.on_settings_changed({
        let weak = ui.as_weak();
        let config = config.clone();
        let limit = limit.clone();
        let engine = engine.clone();
        move || {
            let ui = match weak.upgrade() {
                Some(ui) => ui,
                None => return,
            };
            let mut next = config.borrow().clone();
            next.theme = ui.get_theme().to_string();
            next.max_results = ui.get_max_results().clamp(3, 30) as usize;
            next.blur = ui.get_glass_mode().to_string();
            next.glass_tint = ui.get_glass_tint() as i64;
            next.glass_tint_opacity = ui.get_glass_tint_opacity() as i64;
            next.glass_frost = ui.get_glass_frost() as i64;
            next.glass_highlight = ui.get_glass_highlight() as i64;
            next.glass_radius = ui.get_glass_radius() as i64;
            next.plugin_dir = ui.get_plugin_dir().trim().to_string();
            next.rank_history = ui.get_rank_history();
            next.history_size = ui.get_history_size().clamp(0, 2000) as i64;

            settings::save(&next);
            *config.borrow_mut() = next.clone();
            limit.set(next.max_results);
            engine.borrow_mut().configure(next.rank_history, next.history_size);
            ui.set_dark_mode(next.dark());
            paint_glass(&ui, &next);
        }
    });

    // Show the window with the caret in the box before the event loop starts.
    let _ = ui.show();
    ui.invoke_focus_input();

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
                    // Flow Launcher opens with an empty box and the caret ready.
                    ui.set_query("".into());
                    ui.set_selected(0);
                    ui.invoke_query_changed("".into());
                    let _ = ui.show();
                    ui.invoke_focus_input();
                }
            }
        }
    });

    let _keep_alive = ticker;
    ui.run()
}
