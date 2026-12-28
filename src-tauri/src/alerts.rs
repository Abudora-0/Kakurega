use std::collections::BTreeSet;

use serde_json::Value;

use crate::api;

pub struct Fresh {
    pub titles: Vec<String>,
    /// Newest fetch time seen, to pass as `since` next time.
    pub newest: i64,
}

/// Unread library chapters fetched after `since`. With no `since` this only records where we are.
pub fn check(port: u16, since: Option<i64>) -> Result<Fresh, String> {
    let filter = format!(
        r#"inLibrary: {{ equalTo: true }}, isRead: {{ equalTo: false }}, fetchedAt: {{ greaterThan: "{}" }}"#,
        since.unwrap_or(0)
    );
    let query = format!(
        "{{ chapters(filter: {{ {filter} }}, orderBy: FETCHED_AT, orderByType: DESC, first: 300) \
         {{ nodes {{ fetchedAt manga {{ title inLibraryAt }} }} }} }}"
    );
    let data = api::graphql(port, &query)?;
    let nodes = data["chapters"]["nodes"]
        .as_array()
        .cloned()
        .unwrap_or_default();

    let newest = nodes
        .iter()
        .map(|node| number(&node["fetchedAt"]))
        .max()
        .unwrap_or(0)
        .max(since.unwrap_or(0));

    let titles: BTreeSet<String> = nodes
        .iter()
        .filter(|_| since.is_some())
        // chapters that arrived with a newly added series are not news
        .filter(|node| number(&node["fetchedAt"]) > number(&node["manga"]["inLibraryAt"]) + 60)
        .filter_map(|node| node["manga"]["title"].as_str().map(str::to_string))
        .collect();

    Ok(Fresh {
        titles: titles.into_iter().collect(),
        newest,
    })
}

pub fn refresh_library(port: u16) -> Result<(), String> {
    api::graphql(
        port,
        "mutation { updateLibrary(input: {}) { updateStatus { jobsInfo { isRunning } } } }",
    )
    .map(drop)
}

fn number(value: &Value) -> i64 {
    value
        .as_str()
        .and_then(|text| text.parse().ok())
        .or_else(|| value.as_i64())
        .unwrap_or(0)
}
