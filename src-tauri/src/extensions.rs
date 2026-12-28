//! Finds library series whose extension is outdated, abandoned or gone, and repairs what it can.

use serde::Serialize;
use serde_json::{json, Value};

use crate::api;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    pub id: i64,
    pub title: String,
    pub source_id: String,
}

#[derive(Serialize)]
pub struct Extension {
    pub pkg: String,
    pub name: String,
    pub series: Vec<Series>,
}

/// An installed source the library uses, for the connection test.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub name: String,
    pub pkg: String,
    pub series: Vec<Series>,
}

#[derive(Serialize)]
pub struct Report {
    pub updates: Vec<Extension>,
    pub obsolete: Vec<Extension>,
    /// Series whose extension is not installed at all.
    pub missing: Vec<Series>,
    pub sources: Vec<Source>,
}

const LOCAL_SOURCE: &str = "0";

pub fn report(port: u16) -> Result<Report, String> {
    // refreshes the lists from the extension stores, fine to skip when offline
    let _ = api::slow(
        port,
        "mutation { fetchExtensions(input: {}) { clientMutationId } }",
        Value::Null,
    );
    let data = api::graphql(
        port,
        "{ extensions(condition: { isInstalled: true }) { nodes { pkgName name hasUpdate isObsolete } }
           mangas(condition: { inLibrary: true }) {
             nodes { id title sourceId source { displayName extension { pkgName } } } } }",
    )?;
    Ok(summarize(&data))
}

fn summarize(data: &Value) -> Report {
    let list = |value: &Value| value["nodes"].as_array().cloned().unwrap_or_default();
    let mut sources: Vec<Source> = Vec::new();
    let mut missing = Vec::new();

    for manga in list(&data["mangas"]) {
        let source_id = text(&manga["sourceId"]);
        let series = Series {
            id: manga["id"].as_i64().unwrap_or_default(),
            title: text(&manga["title"]),
            source_id: source_id.clone(),
        };
        if source_id == LOCAL_SOURCE {
            continue;
        }
        let Some(pkg) = manga["source"]["extension"]["pkgName"].as_str() else {
            missing.push(series);
            continue;
        };
        match sources.iter_mut().find(|s| s.id == source_id) {
            Some(source) => source.series.push(series),
            None => sources.push(Source {
                id: source_id,
                name: text(&manga["source"]["displayName"]),
                pkg: pkg.into(),
                series: vec![series],
            }),
        }
    }

    let flagged = |flag: &str| {
        list(&data["extensions"])
            .iter()
            .filter(|e| e[flag] == true)
            .map(|e| {
                let pkg = text(&e["pkgName"]);
                let series = sources
                    .iter()
                    .filter(|s| s.pkg == pkg)
                    .flat_map(|s| &s.series)
                    .map(|s| Series {
                        id: s.id,
                        title: s.title.clone(),
                        source_id: s.source_id.clone(),
                    })
                    .collect();
                Extension {
                    name: text(&e["name"]),
                    pkg,
                    series,
                }
            })
            .collect()
    };

    Report {
        updates: flagged("hasUpdate"),
        obsolete: flagged("isObsolete"),
        missing,
        sources,
    }
}

pub fn update(port: u16, packages: &[String]) -> Result<(), String> {
    api::slow(
        port,
        "mutation($ids: [String!]!) {
            updateExtensions(input: { ids: $ids, patch: { update: true } }) { clientMutationId }
        }",
        json!({ "ids": packages }),
    )
    .map(drop)
}

/// Updates everything that has a newer version.
pub fn update_all(port: u16) -> Result<(), String> {
    let outdated: Vec<String> = report(port)?.updates.into_iter().map(|e| e.pkg).collect();
    if outdated.is_empty() {
        return Ok(());
    }
    update(port, &outdated)
}

pub fn reinstall(port: u16, package: &str) -> Result<(), String> {
    for patch in ["uninstall", "install"] {
        let query = format!(
            "mutation($id: String!) {{
                updateExtension(input: {{ id: $id, patch: {{ {patch}: true }} }}) {{ clientMutationId }}
            }}"
        );
        api::slow(port, &query, json!({ "id": package }))?;
    }
    Ok(())
}

/// Asks the source for its first page, which fails when the site moved or changed.
pub fn check_source(port: u16, source: &str) -> Result<(), String> {
    api::slow(
        port,
        "mutation($source: LongString!) {
            fetchSourceManga(input: { source: $source, type: POPULAR, page: 1 }) { hasNextPage }
        }",
        json!({ "source": source }),
    )
    .map(drop)
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_library_series_by_what_is_wrong() {
        let source = |pkg: &str| json!({ "displayName": pkg, "extension": { "pkgName": pkg } });
        let report = summarize(&json!({
            "extensions": { "nodes": [
                { "pkgName": "old", "name": "Old", "hasUpdate": false, "isObsolete": true },
                { "pkgName": "stale", "name": "Stale", "hasUpdate": true, "isObsolete": false },
            ]},
            "mangas": { "nodes": [
                { "id": 1, "title": "A", "sourceId": "10", "source": source("old") },
                { "id": 2, "title": "B", "sourceId": "10", "source": source("old") },
                { "id": 3, "title": "C", "sourceId": "20", "source": null },
                { "id": 4, "title": "D", "sourceId": "0", "source": source("local") },
            ]},
        }));

        assert_eq!(report.obsolete[0].series.len(), 2);
        assert_eq!(report.updates[0].pkg, "stale");
        assert_eq!(report.missing[0].title, "C");
        assert_eq!(report.sources.len(), 1);
    }
}
