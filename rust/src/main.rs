slint::include_modules!();

mod autostart;
mod history;
mod hotkey;
mod import;
mod index;
mod launch;
mod logging;
mod paths;
mod plugins;
mod search;
mod settings;
mod single_instance;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::Duration;

use slint::{ModelRc, VecModel};

type Row = (String, String, launch::Action);

struct App {
    ui: slint::Weak<AppWindow>,
    engine: RefCell<search::Engine>,
    history: RefCell<history::History>,
    plugins: plugins::Host,
    current: RefCell<Vec<Row>>,
    plugin_hits: RefCell<Vec<Row>>,
    generation: Cell<u64>,
    limit: usize,
}

impl App {
    fn refresh(&self) {
        let ui = match self.ui.upgrade() {
            Some(ui) => ui,
            None => return,
        };
        let text = ui.get_query().to_string();

        let mut rows: Vec<Row> = Vec::new();
        for (title, subtitle, action) in self.plugin_hits.borrow().iter() {
            rows.push((title.clone(), subtitle.clone(), action.clone()));
        }

        let remaining = self.limit.saturating_sub(rows.len());
        {
            let history = self.history.borrow();
            let engine = self.engine.borrow();
            for (item, action) in engine.query(&text, remaining, &history) {
                rows.push((item.title.to_string(), item.subtitle.to_string(), action));
            }
        }

        rows.truncate(self.limit);
        let items: Vec<ResultItem> = rows
            .iter()
            .map(|(title, subtitle, _)| ResultItem {
                title: title.as_str().into(),
                subtitle: subtitle.as_str().into(),
            })
            .collect();

        *self.current.borrow_mut() = rows;
        ui.set_results(ModelRc::new(VecModel::from(items)));
        ui.set_selected(0);
    }

    fn run_query(&self, text: &str) {
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        self.plugins.query(generation, text);
        self.plugin_hits.borrow_mut().clear();
        self.refresh();
    }

    fn set_query(&self, text: &str) {
        if let Some(ui) = self.ui.upgrade() {
            ui.set_query(text.into());
            let _ = ui.show();
        }
        self.run_query(text);
    }

    fn toggle(&self) {
        if let Some(ui) = self.ui.upgrade() {
            if ui.window().is_visible() {
                let _ = ui.hide();
            } else {
                let _ = ui.show();
            }
        }
    }

    fn accept(&self) {
        let ui = match self.ui.upgrade() {
            Some(ui) => ui,
            None => return,
        };
        let index = ui.get_selected().max(0) as usize;
        let chosen = self
            .current
            .borrow()
            .get(index)
            .map(|row| (row.0.clone(), row.2.clone()));
        let (title, action) = match chosen {
            Some(pair) => pair,
            None => return,
        };

        let query = ui.get_query().to_string();
        {
            let mut history = self.history.borrow_mut();
            history.record_query(&query);
            history.record_use(&title);
        }

        launch::run(&action, Some(&self.plugins));
        let _ = ui.hide();
    }
}

fn main() -> Result<(), slint::PlatformError> {
    logging::install();

    let guard = match single_instance::claim() {
        Some(guard) => guard,
        None => {
            logging::log("another instance is running, asked it to show");
            return Ok(());
        }
    };

    let settings = settings::load_or_import();
    autostart::apply(settings.autostart);

    let ui = AppWindow::new()?;
    ui.set_dark_mode(settings.dark());
    ui.set_status_text(settings.status_line().into());

    let cache_roots = settings.index_roots.clone();
    let entries = index::load_cache(&cache_roots).unwrap_or_default();
    let plugin_dir = if settings.plugins_enabled {
        if settings.plugin_dir.trim().is_empty() {
            paths::flow_plugin_dir()
        } else {
            Some(PathBuf::from(&settings.plugin_dir))
        }
    } else {
        None
    };

    let app = Rc::new(App {
        ui: ui.as_weak(),
        engine: RefCell::new(search::Engine::new(entries)),
        history: RefCell::new(history::load()),
        plugins: plugins::Host::start(plugin_dir),
        current: RefCell::new(Vec::new()),
        plugin_hits: RefCell::new(Vec::new()),
        generation: Cell::new(0),
        limit: settings.max_results.max(3),
    });

    app.refresh();

    // Index in the background so the first paint stays instant.
    let (index_tx, index_rx) = channel::<Vec<index::Entry>>();
    {
        let roots: Vec<PathBuf> = settings.roots();
        let cache_roots = cache_roots.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(500));
            let entries = index::build(&roots);
            index::save_cache(&cache_roots, &entries);
            let _ = index_tx.send(entries);
        });
    }

    ui.on_query_changed({
        let app = app.clone();
        move |text| app.run_query(text.as_str())
    });

    ui.on_accept_selected({
        let app = app.clone();
        move || app.accept()
    });

    ui.on_dismiss({
        let app = app.clone();
        move || {
            if let Some(ui) = app.ui.upgrade() {
                let _ = ui.hide();
            }
        }
    });

    let custom: Vec<(String, String)> = settings
        .custom_query_hotkeys
        .iter()
        .map(|item| (item.hotkey.clone(), item.query.clone()))
        .collect();
    let hotkeys = hotkey::install(&settings.hotkey, &custom);

    let ticker = slint::Timer::default();
    ticker.start(slint::TimerMode::Repeated, Duration::from_millis(40), {
        let app = app.clone();
        let guard = Rc::new(guard);
        let index_rx: Rc<RefCell<Receiver<Vec<index::Entry>>>> = Rc::new(RefCell::new(index_rx));
        move || {
            if let Some(manager) = hotkeys.as_ref() {
                if let Some(binding) = manager.next() {
                    match binding {
                        hotkey::Binding::Toggle => app.toggle(),
                        hotkey::Binding::Query(query) => app.set_query(&query),
                    }
                }
            }

            if guard.take() {
                if let Some(ui) = app.ui.upgrade() {
                    let _ = ui.show();
                }
            }

            let fresh = index_rx.borrow().try_recv().ok();
            if let Some(entries) = fresh {
                app.engine.borrow_mut().set_entries(entries);
                app.refresh();
            }

            if let Some(reply) = app.plugins.poll() {
                if reply.generation == app.generation.get() {
                    let hits: Vec<Row> = reply
                        .hits
                        .into_iter()
                        .map(|hit| {
                            (
                                hit.title,
                                hit.subtitle,
                                launch::Action::Plugin {
                                    plugin: hit.plugin,
                                    params: hit.params,
                                },
                            )
                        })
                        .collect();
                    *app.plugin_hits.borrow_mut() = hits;
                    app.refresh();
                }
            }
        }
    });

    let _keep_alive = ticker;
    ui.run()
}
