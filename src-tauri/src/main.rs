#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alerts;
mod api;
mod backup;
mod commands;
mod disguise;
mod extensions;
mod library;
mod lock;
mod phone;
mod programs;
mod reading;
mod servers;
mod settings;
mod stats;
mod supervisor;
mod sync;
mod theme;
mod update;

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, RunEvent, Theme, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{
    servers::Servers,
    settings::{Preferences, Store},
    sync::{DesktopSync, PhoneSync},
};

struct Core {
    store: Store,
    /// Preferences the running servers were started with.
    running: Preferences,
    /// Kakurega's own data: the server programs, new libraries, SyncYomi's data.
    home: PathBuf,
    sync_dir: PathBuf,
    servers: Mutex<Servers>,
    live: Mutex<Live>,
    /// Something the supervisor has to stop the reader for.
    request: Mutex<Option<Request>>,
    locked: AtomicBool,
    closing: AtomicBool,
    /// Hidden profiles are listed until the next lock or hide.
    revealed: AtomicBool,
    importing: AtomicBool,
    /// Our own window icons while the disguise is on.
    icons: Mutex<Option<[isize; 2]>>,
}

enum Request {
    Switch(String),
    Backup { to: PathBuf, chapters: bool },
    Update(PathBuf),
}

impl Core {
    fn programs(&self) -> PathBuf {
        self.home.join("programs")
    }
}

/// What changes while the app runs.
#[derive(Default, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Live {
    reader: servers::State,
    sync_server: servers::State,
    desktop_sync: DesktopSync,
    phone_sync: Option<PhoneSync>,
    #[serde(skip)]
    sync_key: String,
    /// What is being downloaded before the servers can start.
    setup: Option<String>,
    /// Something worth telling the user that is not a server error.
    note: Option<String>,
    /// When the profile in use was opened, Unix milliseconds.
    opened_at: u64,
    /// Why the reader is away, shown on the opening screen.
    busy: Option<String>,
    /// A newer Kakurega that can be installed.
    update: Option<String>,
    /// Goes up when series were added, so the reader reloads.
    revision: u32,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProfileInfo {
    id: String,
    name: String,
    phone_app: String,
    has_pin: bool,
    hidden: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Status {
    #[serde(flatten)]
    live: Live,
    has_sync_key: bool,
    locked: bool,
    closing: bool,
    /// Whether locking does anything right now.
    has_pin: bool,
    has_app_pin: bool,
    reader_url: String,
    sync_url: String,
    appearance: String,
    profile: String,
    profiles: Vec<ProfileInfo>,
}

fn snapshot(app: &AppHandle) -> Status {
    let core = app.state::<Core>();
    let live = core.live.lock().unwrap().clone();
    let settings = core.store.get();
    let sync_port = phone::sync_listener(&core.sync_dir).port;
    Status {
        has_sync_key: !live.sync_key.is_empty(),
        live,
        locked: core.locked.load(Ordering::SeqCst),
        closing: core.closing.load(Ordering::SeqCst),
        has_pin: settings.lock_pin().is_some(),
        has_app_pin: settings.pin_hash.is_some(),
        reader_url: format!("http://127.0.0.1:{}", core.running.port),
        sync_url: format!("http://127.0.0.1:{sync_port}"),
        appearance: settings.preferences.appearance.clone(),
        profile: settings.profile().id.clone(),
        profiles: settings
            .profiles
            .iter()
            .filter(|p| {
                !p.hidden || p.id == settings.profile().id || core.revealed.load(Ordering::SeqCst)
            })
            .map(|p| ProfileInfo {
                id: p.id.clone(),
                name: p.name.clone(),
                phone_app: p.phone_app.clone(),
                has_pin: p.pin_hash.is_some(),
                hidden: p.hidden,
            })
            .collect(),
    }
}

fn publish(app: &AppHandle) {
    let _ = app.emit("status", snapshot(app));
}

fn now() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn both_ready(core: &Core) -> bool {
    let live = core.live.lock().unwrap();
    live.reader == servers::State::Ready && live.sync_server == servers::State::Ready
}

fn start_sync(app: &AppHandle) {
    let core = app.state::<Core>();
    let profile = core.store.get().active;
    {
        let mut live = core.live.lock().unwrap();
        if live.sync_key.is_empty() || matches!(live.desktop_sync, DesktopSync::Running) {
            return;
        }
        live.desktop_sync = DesktopSync::Running;
    }
    publish(app);

    let app = app.clone();
    thread::spawn(move || {
        let core = app.state::<Core>();
        let result = sync::run(core.running.port, Duration::from_secs(300));
        // the profile may have changed while we waited
        if core.store.get().active != profile {
            return;
        }
        core.live.lock().unwrap().desktop_sync = match result {
            Ok(()) => DesktopSync::Done(now().as_millis() as u64),
            Err(message) => DesktopSync::Failed(message),
        };
        publish(&app);
    });
}

/// A final sync, then stop the servers. A second close skips straight to stopping.
fn close(app: &AppHandle) {
    let core = app.state::<Core>();
    if core.closing.swap(true, Ordering::SeqCst) {
        app.exit(0);
        return;
    }
    publish(app);

    let app = app.clone();
    thread::spawn(move || {
        let core = app.state::<Core>();
        let has_key = !core.live.lock().unwrap().sync_key.is_empty();
        if has_key && both_ready(&core) {
            let _ = sync::run(core.running.port, Duration::from_secs(30));
        }
        core.servers.lock().unwrap().stop();
        app.exit(0);
    });
}

fn lock_if_pin(app: &AppHandle) {
    let core = app.state::<Core>();
    core.revealed.store(false, Ordering::SeqCst);
    if core.store.get().lock_pin().is_some() {
        core.locked.store(true, Ordering::SeqCst);
    }
    publish(app);
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn toggle_hidden(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(true) {
        lock_if_pin(app);
        let _ = window.hide();
    } else {
        show(app);
    }
}

fn set_window_theme(app: &AppHandle, appearance: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let theme = if appearance == "ink" {
            Theme::Dark
        } else {
            Theme::Light
        };
        let _ = window.set_theme(Some(theme));
    }
}

fn register_panic_key(app: &AppHandle, key: &str) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    shortcuts
        .register(key)
        .map_err(|_| "Another program already uses that key. Pick a different one.".to_string())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_hidden(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::sync_now,
            commands::resume,
            commands::preferences,
            commands::save_preferences,
            commands::set_pin,
            commands::unlock,
            commands::lock_now,
            commands::phone_setup,
            commands::remember_address,
            commands::set_sync_key,
            commands::add_profile,
            commands::edit_profile,
            commands::remove_profile,
            commands::switch_profile,
            commands::extension_report,
            commands::update_extensions,
            commands::reinstall_extension,
            commands::check_source,
            commands::set_profile_pin,
            commands::set_profile_hidden,
            commands::reveal_hidden,
            commands::series_list,
            commands::move_series,
            commands::import_backup,
            commands::make_backup,
            commands::restore_backup,
            commands::reading_stats,
            commands::install_update,
        ])
        .setup(|app| {
            // lets tests run against a throwaway profile
            let test_home = std::env::var_os("KAKUREGA_HOME").map(PathBuf::from);
            let (config, home) = match &test_home {
                Some(test) => (test.clone(), test.clone()),
                None => (
                    app.path().app_config_dir()?,
                    app.path().app_local_data_dir()?,
                ),
            };

            let store = Store::load(config);
            // first run on a PC that already syncs: keep using that data
            if store.is_new() && test_home.is_none() {
                if let Some(existing) = programs::find_existing() {
                    let data = existing.join("Syncyomi").display().to_string();
                    store.update(|s| s.preferences.sync_dir = data)?;
                }
            }
            let settings = store.get();
            let sync_dir = match settings.preferences.sync_dir.as_str() {
                "" => home.join("syncyomi"),
                folder => PathBuf::from(folder),
            };
            app.manage(Core {
                running: settings.preferences.clone(),
                home,
                sync_dir,
                locked: AtomicBool::new(settings.lock_pin().is_some()),
                store,
                servers: Mutex::new(Servers::default()),
                live: Mutex::default(),
                request: Mutex::default(),
                closing: AtomicBool::new(false),
                revealed: AtomicBool::new(false),
                importing: AtomicBool::new(false),
                icons: Mutex::default(),
            });

            // built here so the reader frame gets our script from its first load
            let window = &app.config().app.windows[0];
            WebviewWindowBuilder::from_config(app.handle(), window)?
                .initialization_script_for_all_frames(theme::frame_script())
                .build()?;

            let handle = app.handle().clone();
            set_window_theme(&handle, &settings.preferences.appearance);
            let icons = &handle.state::<Core>().icons;
            disguise::apply(
                &handle,
                settings.preferences.disguise,
                &mut icons.lock().unwrap(),
            );
            if let Err(message) = register_panic_key(&handle, &settings.preferences.panic_key) {
                eprintln!("{message}");
            }
            let may_import = test_home.is_none();
            thread::spawn(move || supervisor::run(handle, may_import));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                close(window.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to start Kakurega");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            app.state::<Core>().servers.lock().unwrap().stop();
        }
    });
}
