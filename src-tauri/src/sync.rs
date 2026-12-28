use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::json;

use crate::api;

#[derive(Serialize, Clone, Default)]
#[serde(tag = "kind", content = "detail", rename_all = "lowercase")]
pub enum DesktopSync {
    #[default]
    Idle,
    Running,
    /// Unix time in milliseconds.
    Done(u64),
    Failed(String),
}

#[derive(Serialize, Clone, PartialEq)]
pub struct PhoneSync {
    pub device: String,
    /// As SyncYomi stores it, e.g. "2026-12-25 01:52:00.639 +0000 UTC".
    pub at: String,
}

/// Starts a Suwayomi sync and waits until it finishes.
pub fn run(port: u16, limit: Duration) -> Result<(), String> {
    let previous = status(port)?.map(|(_, started, _)| started);
    let data = api::graphql(port, "mutation { startSync(input: {}) { result } }")?;
    let joined = match data["startSync"]["result"].as_str() {
        Some("SUCCESS") => false,
        Some("SYNC_IN_PROGRESS") => true,
        _ => return Err("Sync is off in Suwayomi. Turn SyncYomi on in its settings.".into()),
    };

    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        thread::sleep(Duration::from_millis(700));
        let Some((state, started, error)) = status(port)? else {
            continue;
        };
        // an older finished run still shows until the new one registers
        if !joined && Some(&started) == previous.as_ref() {
            continue;
        }
        match state.as_str() {
            "SUCCESS" => return Ok(()),
            "ERROR" => return Err(failure(error)),
            _ => {}
        }
    }
    Err("Sync is taking too long.".into())
}

// Suwayomi sends "full.java.ClassName: what went wrong"
fn failure(error: Option<String>) -> String {
    let message = error.unwrap_or_default();
    match message.rsplit_once("Exception: ") {
        Some((_, reason)) => format!("Sync failed: {reason}"),
        None => "Sync failed. Suwayomi's log has the reason.".into(),
    }
}

/// The sync key Suwayomi has, empty when syncing is off.
pub fn key(port: u16) -> Result<String, String> {
    let data = api::graphql(port, "{ settings { syncYomiEnabled syncYomiApiKey } }")?;
    let settings = &data["settings"];
    Ok(match settings["syncYomiEnabled"].as_bool() {
        Some(true) => settings["syncYomiApiKey"]
            .as_str()
            .unwrap_or_default()
            .into(),
        _ => String::new(),
    })
}

/// Points Suwayomi at our SyncYomi with the given key.
pub fn set_key(port: u16, sync_port: u16, key: &str) -> Result<(), String> {
    api::mutate(
        port,
        "mutation($host: String!, $key: String!, $on: Boolean!) {
            setSettings(input: { settings: {
                syncYomiEnabled: $on, syncYomiHost: $host, syncYomiApiKey: $key
            } }) { clientMutationId }
        }",
        json!({ "host": format!("http://127.0.0.1:{sync_port}"), "key": key, "on": !key.is_empty() }),
    )
    .map(drop)
}

type Status = (String, String, Option<String>);

fn status(port: u16) -> Result<Option<Status>, String> {
    let data = api::graphql(port, "{ lastSyncStatus { state startDate errorMessage } }")?;
    let last = &data["lastSyncStatus"];
    Ok(last["state"].as_str().map(|state| {
        (
            state.to_string(),
            last["startDate"].to_string(),
            last["errorMessage"].as_str().map(str::to_string),
        )
    }))
}

/// The last successful sync with this key by anything other than this PC, from SyncYomi's database.
pub fn last_phone_sync(syncyomi_dir: &Path, key: &str) -> Option<PhoneSync> {
    let database = Connection::open_with_flags(
        syncyomi_dir.join("syncyomi.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .ok()?;
    database
        .query_row(
            // one row per device; sync_status only keeps the latest, which is soon this PC
            "SELECT device_name, CAST(last_seen AS TEXT) FROM sync_device
             WHERE user_api_key = ?1
               AND device_name NOT IN ('', 'Suwayomi Server') AND last_status = 'success'
             ORDER BY last_seen DESC LIMIT 1",
            [key],
            |row| {
                Ok(PhoneSync {
                    device: row.get(0)?,
                    at: row.get(1)?,
                })
            },
        )
        .ok()
}
