//! What has been read lately, and what was left behind.

use serde::Serialize;
use serde_json::Value;

use crate::api;

const WEEK: u64 = 7 * 24 * 60 * 60;
const WEEKS: usize = 12;
const STALLED_AFTER_WEEKS: u64 = 4;

#[derive(Serialize, Debug, PartialEq)]
pub struct Stats {
    /// Chapters read in each of the last twelve weeks, oldest first.
    pub weeks: [u32; WEEKS],
    /// Chapters with a reading date.
    pub read: u32,
    pub series: u32,
    pub finished: u32,
    /// Started, unread chapters left, and untouched for a month.
    pub stalled: Vec<Stalled>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Stalled {
    pub id: i64,
    pub title: String,
    pub unread: u64,
    pub weeks: u64,
}

pub fn report(port: u16, now: u64) -> Result<Stats, String> {
    let data = api::graphql(
        port,
        "{ mangas(condition: { inLibrary: true }) {
             nodes { id title unreadCount lastReadChapter { lastReadAt } } }
           chapters(filter: { lastReadAt: { greaterThan: \"0\" } }) { nodes { lastReadAt isRead } } }",
    )?;
    Ok(summarize(&data, now))
}

// times are Unix seconds, sent as strings
fn summarize(data: &Value, now: u64) -> Stats {
    let time = |value: &Value| value.as_str().and_then(|t| t.parse::<u64>().ok());
    let list = |value: &Value| value["nodes"].as_array().cloned().unwrap_or_default();

    let mut weeks = [0; WEEKS];
    let mut read = 0;
    for chapter in list(&data["chapters"]) {
        let Some(at) = time(&chapter["lastReadAt"]).filter(|_| chapter["isRead"] == true) else {
            continue;
        };
        read += 1;
        let ago = (now.saturating_sub(at) / WEEK) as usize;
        if ago < WEEKS {
            weeks[WEEKS - 1 - ago] += 1;
        }
    }

    let library = list(&data["mangas"]);
    let mut finished = 0;
    let mut stalled = Vec::new();
    for manga in &library {
        let unread = manga["unreadCount"].as_u64().unwrap_or_default();
        let Some(last) = time(&manga["lastReadChapter"]["lastReadAt"]).filter(|&at| at > 0) else {
            continue;
        };
        if unread == 0 {
            finished += 1;
            continue;
        }
        let ago = now.saturating_sub(last) / WEEK;
        if ago >= STALLED_AFTER_WEEKS {
            stalled.push(Stalled {
                id: manga["id"].as_i64().unwrap_or_default(),
                title: manga["title"].as_str().unwrap_or_default().into(),
                unread,
                weeks: ago,
            });
        }
    }
    stalled.sort_by_key(|series| series.weeks);

    Stats {
        weeks,
        read,
        series: library.len() as u32,
        finished,
        stalled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn counts_weeks_finished_and_stalled() {
        let now = 100 * WEEK;
        let at = |weeks: u64| (now - weeks * WEEK).to_string();
        let data = json!({
            "chapters": { "nodes": [
                { "lastReadAt": at(0), "isRead": true },
                { "lastReadAt": at(2), "isRead": true },
                { "lastReadAt": at(40), "isRead": true },
                { "lastReadAt": at(0), "isRead": false },
            ] },
            "mangas": { "nodes": [
                { "id": 1, "title": "Done", "unreadCount": 0, "lastReadChapter": { "lastReadAt": at(9) } },
                { "id": 2, "title": "Left", "unreadCount": 3, "lastReadChapter": { "lastReadAt": at(6) } },
                { "id": 3, "title": "Current", "unreadCount": 3, "lastReadChapter": { "lastReadAt": at(1) } },
                { "id": 4, "title": "New", "unreadCount": 8, "lastReadChapter": null },
            ] },
        });

        let stats = summarize(&data, now);

        assert_eq!(stats.weeks[11], 1);
        assert_eq!(stats.weeks[9], 1);
        assert_eq!(stats.weeks.iter().sum::<u32>(), 2);
        assert_eq!((stats.read, stats.series, stats.finished), (3, 4, 1));
        assert_eq!(stats.stalled.len(), 1);
        assert_eq!(
            (stats.stalled[0].title.as_str(), stats.stalled[0].weeks),
            ("Left", 6)
        );
    }
}
