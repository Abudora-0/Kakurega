//! Installs the servers, runs them for the profile in use and watches them while the app is open.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

use serde_json::json;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::{
    alerts, api, both_ready, extensions, now,
    programs::{self, SUWAYOMI, SYNCYOMI},
    publish,
    servers::{self, Reader},
    start_sync, sync, theme, Core, Live,
};

const CHAPTER_CHECK_EVERY: Duration = Duration::from_secs(5 * 60);
const LIBRARY_REFRESH_AFTER_SECS: u64 = 6 * 60 * 60;

pub fn run(app: AppHandle, may_import: bool) {
    let core = app.state::<Core>();
    let logs = app.path().app_log_dir().unwrap_or_else(|_| "logs".into());
    let _ = fs::create_dir_all(&logs);

    if let Err(message) = prepare(&app, may_import) {
        let mut live = core.live.lock().unwrap();
        live.setup = None;
        live.reader = servers::State::Failed(message);
        drop(live);
        publish(&app);
        return;
    }
    core.servers.lock().unwrap().start_sync_server(
        &SYNCYOMI.dir(&core.programs()),
        &core.sync_dir,
        &logs.join("syncyomi.log"),
    );

    let mut servers_checked = false;
    while !core.closing.load(Ordering::SeqCst) {
        run_profile(&app, &logs, &mut servers_checked);
        let next = core.switch.lock().unwrap().take();
        if let Some(id) = next {
            leave_profile(&app, id);
        }
    }
}

/// Makes sure both programs are on disk, applying updates downloaded last time.
fn prepare(app: &AppHandle, may_import: bool) -> Result<(), String> {
    let core = app.state::<Core>();
    let root = core.programs();
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    fs::create_dir_all(&core.sync_dir).map_err(|e| e.to_string())?;
    let setup = |message: String| {
        core.live.lock().unwrap().setup = Some(message);
        publish(app);
    };

    if SUWAYOMI.has_pending(&root) {
        back_up_libraries(&core);
    }
    // a failed swap keeps the old copy, which still works
    for program in [SUWAYOMI, SYNCYOMI] {
        if let Err(message) = program.promote(&root) {
            eprintln!("{} update not applied: {message}", program.name);
        }
    }

    if !SYNCYOMI.installed(&root) {
        SYNCYOMI.install(&root, |p| setup(format!("Downloading SyncYomi, {p}%")))?;
    }
    if !SUWAYOMI.installed(&root) {
        let existing = may_import.then(programs::find_existing).flatten();
        setup("Setting up Suwayomi".into());
        let imported = existing.is_some_and(|folder| {
            SUWAYOMI
                .import(&root, &folder.join("Suwayomi"))
                .inspect_err(|message| eprintln!("Import skipped: {message}"))
                .is_ok()
        });
        if !imported {
            SUWAYOMI.install(&root, |p| setup(format!("Downloading Suwayomi, {p}%")))?;
        }
    }

    let config = core.sync_dir.join("config.toml");
    if !config.exists() {
        // SyncYomi fills in the rest; the open host is what lets the phone reach it
        fs::write(config, "host = \"0.0.0.0\"\nport = 8282\n").map_err(|e| e.to_string())?;
    }
    core.live.lock().unwrap().setup = None;
    Ok(())
}

fn back_up_libraries(core: &Core) {
    let default = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Tachidesk"));
    for profile in core.store.get().profiles {
        let folder = match profile.data_dir.as_str() {
            "" => default.clone(),
            folder => Some(folder.into()),
        };
        let Some(folder) = folder else { continue };
        let database = folder.join("database.mv.db");
        if database.is_file() {
            let backups = folder.join("backups");
            let _ = fs::create_dir_all(&backups);
            let _ = fs::copy(database, backups.join("kakurega-before-update.mv.db"));
        }
    }
}

/// Returns when the app is closing or another profile was asked for.
fn run_profile(app: &AppHandle, logs: &Path, servers_checked: &mut bool) {
    let core = app.state::<Core>();
    let settings = core.store.get();
    let port = core.running.port;
    {
        let mut live = core.live.lock().unwrap();
        *live = Live {
            sync_server: live.sync_server.clone(),
            note: live.note.take(),
            opened_at: now().as_millis() as u64,
            ..Live::default()
        };
    }
    core.servers.lock().unwrap().start_reader(
        &Reader {
            program: SUWAYOMI.dir(&core.programs()),
            data_dir: &settings.profile().data_dir,
            port,
            share_on_network: core.running.share_on_network,
        },
        &logs.join("suwayomi.log"),
    );

    let mut opened = false;
    let mut configured = false;
    let mut next_check = Instant::now();

    while !core.closing.load(Ordering::SeqCst) && core.switch.lock().unwrap().is_none() {
        let reader_up = servers::reader_healthy(port);
        let sync_up = servers::sync_server_healthy(&core.sync_dir);

        // before the reader is shown, so it never flashes the old theme
        if reader_up && !configured {
            configured = true;
            configure(&core);
        }

        let shown = reader_up && servers::pages_ready(port);
        let states = core.servers.lock().unwrap().states(shown, sync_up);
        let key = {
            let mut live = core.live.lock().unwrap();
            (live.reader, live.sync_server) = states;
            live.sync_key.clone()
        };

        if reader_up && sync_up && !opened {
            opened = true;
            start_sync(app);
            update_in_background(app, !*servers_checked);
            *servers_checked = true;
        }

        // the phone just synced, so pull what it sent
        if !key.is_empty() {
            let latest = sync::last_phone_sync(&core.sync_dir, &key);
            let changed = {
                let mut live = core.live.lock().unwrap();
                let changed = latest.is_some() && latest != live.phone_sync;
                if changed {
                    live.phone_sync = latest;
                }
                changed
            };
            if changed && opened && both_ready(&core) {
                start_sync(app);
            }
        }

        if reader_up && Instant::now() >= next_check {
            if opened {
                refresh_stale_library(&core);
            }
            check_chapters(app);
            next_check = Instant::now() + CHAPTER_CHECK_EVERY;
        }

        publish(app);
        thread::sleep(Duration::from_secs(2));
    }
}

/// One-time setup of a Suwayomi that just came up.
fn configure(core: &Core) {
    let settings = core.store.get();
    let profile = settings.profile();
    let port = core.running.port;

    for store in &profile.new_stores {
        let added = api::slow(
            port,
            "mutation($url: String!) { addExtensionStore(input: { indexUrl: $url }) { clientMutationId } }",
            json!({ "url": store }),
        );
        if let Err(message) = added {
            eprintln!("Extension store not added: {message}");
        }
    }

    match theme::apply(
        port,
        &settings.preferences.appearance,
        !profile.theme_chosen,
    ) {
        Ok(()) => {
            let _ = core.store.update(|s| {
                let profile = s.profile_mut();
                profile.theme_chosen = true;
                profile.new_stores.clear();
            });
        }
        Err(message) => eprintln!("Theme not applied: {message}"),
    }

    let key = sync::key(port).unwrap_or_default();
    let phone = sync::last_phone_sync(&core.sync_dir, &key);
    let mut live = core.live.lock().unwrap();
    live.sync_key = key;
    live.phone_sync = phone;
}

/// Syncs what was read and stops Suwayomi, so `run_profile` can start it for the other library.
fn leave_profile(app: &AppHandle, id: String) {
    let core = app.state::<Core>();
    let has_key = {
        let mut live = core.live.lock().unwrap();
        live.switching = true;
        live.note = None;
        !live.sync_key.is_empty()
    };
    publish(app);

    if has_key && both_ready(&core) {
        let _ = sync::run(core.running.port, Duration::from_secs(30));
    }
    core.servers.lock().unwrap().stop_reader();
    if servers::reader_healthy(core.running.port) {
        core.live.lock().unwrap().note =
            Some("Suwayomi was started outside Kakurega. Close it to switch profiles.".into());
        return;
    }
    if let Err(message) = core.store.update(|s| s.active = id) {
        eprintln!("{message}");
    }
}

fn update_in_background(app: &AppHandle, servers_too: bool) {
    let app = app.clone();
    thread::spawn(move || {
        let core = app.state::<Core>();
        let preferences = core.store.get().preferences;
        let port = core.running.port;

        if preferences.update_extensions {
            if let Err(message) = extensions::update_all(port) {
                eprintln!("Extensions not updated: {message}");
            }
        }
        if !servers_too || !preferences.auto_update {
            return;
        }
        let running = api::graphql(port, "{ aboutServer { version } }")
            .ok()
            .and_then(|data| data["aboutServer"]["version"].as_str().map(str::to_string));
        let root = core.programs();
        let ready: Vec<&str> = [(SUWAYOMI, running), (SYNCYOMI, None)]
            .into_iter()
            .filter(|(program, running)| {
                program
                    .update(&root, running.clone())
                    .inspect_err(|message| eprintln!("{message}"))
                    .unwrap_or(false)
            })
            .map(|(program, _)| program.name)
            .collect();
        if !ready.is_empty() {
            core.live.lock().unwrap().note = Some(format!(
                "A {} update is ready. It applies the next time you open Kakurega.",
                ready.join(" and ")
            ));
            publish(&app);
        }
    });
}

fn check_chapters(app: &AppHandle) {
    let core = app.state::<Core>();
    let settings = core.store.get();
    if !settings.preferences.notify_new_chapters {
        return;
    }
    let Ok(fresh) = alerts::check(core.running.port, settings.profile().seen_chapter) else {
        return;
    };
    let _ = core
        .store
        .update(|s| s.profile_mut().seen_chapter = Some(fresh.newest));
    if fresh.titles.is_empty() {
        return;
    }

    // titles stay off the desktop unless asked for, and never while locked
    let named = settings.preferences.show_titles && !core.locked.load(Ordering::SeqCst);
    let body = match fresh.titles.len() {
        _ if named => fresh.titles.join(", "),
        1 => "1 series has new chapters".into(),
        count => format!("{count} series have new chapters"),
    };
    let _ = app
        .notification()
        .builder()
        .title("Kakurega")
        .body(body)
        .show();
}

fn refresh_stale_library(core: &Core) {
    let settings = core.store.get();
    let time = now().as_secs();
    if settings.preferences.notify_new_chapters
        && time.saturating_sub(settings.profile().library_checked_at) > LIBRARY_REFRESH_AFTER_SECS
        && alerts::refresh_library(core.running.port).is_ok()
    {
        let _ = core
            .store
            .update(|s| s.profile_mut().library_checked_at = time);
    }
}
