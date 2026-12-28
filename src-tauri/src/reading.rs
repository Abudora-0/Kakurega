use serde::Serialize;
use serde_json::Value;

use crate::api;

#[derive(Serialize)]
pub struct Resume {
    pub title: String,
    pub detail: String,
    /// Reader page to open, relative to the Suwayomi address.
    pub path: String,
    /// Cover image, relative to the Suwayomi address.
    pub cover: String,
    /// How far into the chapter, 0 to 100.
    pub percent: i64,
}

/// Where to pick up: the unfinished chapter read last, or the one after a finished chapter.
pub fn resume(port: u16) -> Result<Option<Resume>, String> {
    let data = api::graphql(
        port,
        r#"{ chapters(
            filter: { inLibrary: { equalTo: true }, lastReadAt: { greaterThan: "0" } },
            orderBy: LAST_READ_AT, orderByType: DESC, first: 10
        ) { nodes { name sourceOrder lastPageRead pageCount isRead mangaId manga { title thumbnailUrl } } } }"#,
    )?;

    for chapter in data["chapters"]["nodes"].as_array().into_iter().flatten() {
        let manga = chapter["mangaId"].as_i64().unwrap_or_default();
        let order = chapter["sourceOrder"].as_i64().unwrap_or_default();
        let found = |order: i64, detail: String, percent: i64| Resume {
            title: text(&chapter["manga"]["title"]),
            detail,
            path: format!("/manga/{manga}/chapter/{order}"),
            cover: text(&chapter["manga"]["thumbnailUrl"]),
            percent,
        };

        if chapter["isRead"] != true {
            let mut detail = text(&chapter["name"]);
            let page = chapter["lastPageRead"].as_i64().unwrap_or_default();
            let mut percent = 0;
            if page > 0 {
                detail += &format!(", page {}", page + 1);
                if let Some(count) = chapter["pageCount"].as_i64().filter(|&n| n > 0) {
                    detail += &format!(" of {count}");
                    percent = ((page + 1) * 100 / count).min(100);
                }
            }
            return Ok(Some(found(order, detail, percent)));
        }

        if let Some((order, name)) = next_chapter(port, manga, order)? {
            return Ok(Some(found(order, format!("{name} is next"), 0)));
        }
    }
    Ok(None)
}

fn next_chapter(port: u16, manga: i64, after: i64) -> Result<Option<(i64, String)>, String> {
    let data = api::graphql(
        port,
        &format!(
            "{{ chapters(filter: {{ mangaId: {{ equalTo: {manga} }}, sourceOrder: {{ greaterThan: {after} }} }}, \
             orderBy: SOURCE_ORDER, first: 1) {{ nodes {{ name sourceOrder }} }} }}"
        ),
    )?;
    let next = &data["chapters"]["nodes"][0];
    Ok(next["sourceOrder"]
        .as_i64()
        .map(|order| (order, text(&next["name"]))))
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}
