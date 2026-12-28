use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Map, Value};

use crate::api;

macro_rules! font {
    ($file:literal) => {
        include_bytes!(concat!("../../ui/fonts/", $file)).as_slice()
    };
}

/// The script Tauri adds to the reader frame: fonts, extra styling and path reporting.
pub fn frame_script() -> String {
    let faces: String = [
        (
            "Kakurega Mincho",
            500,
            font!("shippori-mincho-latin-500-normal.woff2"),
        ),
        (
            "Kakurega Mincho",
            800,
            font!("shippori-mincho-latin-800-normal.woff2"),
        ),
        (
            "Kakurega Gothic",
            400,
            font!("zen-kaku-gothic-new-latin-400-normal.woff2"),
        ),
        (
            "Kakurega Gothic",
            500,
            font!("zen-kaku-gothic-new-latin-500-normal.woff2"),
        ),
    ]
    .iter()
    .map(|(family, weight, bytes)| {
        format!(
            "@font-face{{font-family:'{family}';font-weight:{weight};\
             src:url(data:font/woff2;base64,{})}}",
            STANDARD.encode(bytes)
        )
    })
    .collect();

    let css = Value::String(faces + include_str!("washi/frame.css")).to_string();
    include_str!("washi/frame.js").replace("__CSS__", &css)
}

/// Saves the Washi theme in Suwayomi beside the user's own themes.
/// With `activate` it also becomes the theme in use.
pub fn apply(port: u16, appearance: &str, activate: bool) -> Result<(), String> {
    let data = api::graphql(port, "{ metas { nodes { key value } } }")?;
    let meta = |key: &str| {
        data["metas"]["nodes"]
            .as_array()?
            .iter()
            .find(|n| n["key"] == key)?["value"]
            .as_str()
    };
    let mut themes: Map<String, Value> = meta("webUI_customThemes")
        .and_then(|value| serde_json::from_str(value).ok())
        .unwrap_or_default();
    let in_use = meta("webUI_appTheme") == Some("Washi");

    let theme: Value =
        serde_json::from_str(include_str!("washi/theme.json")).map_err(|e| e.to_string())?;
    themes.insert(
        "Washi".into(),
        json!({ "id": "Washi", "isCustom": true, "muiTheme": theme }),
    );
    set_meta(
        port,
        "webUI_customThemes",
        &Value::Object(themes).to_string(),
    )?;

    if activate {
        set_meta(port, "webUI_appTheme", "Washi")?;
    }
    // day or night follows the app for as long as Washi is the theme
    if activate || in_use {
        let mode = if appearance == "ink" { "dark" } else { "light" };
        set_meta(port, "webUI_themeMode", mode)?;
    }
    Ok(())
}

fn set_meta(port: u16, key: &str, value: &str) -> Result<(), String> {
    api::mutate(
        port,
        "mutation($key: String!, $value: String!) {
            setGlobalMeta(input: { meta: { key: $key, value: $value } }) { meta { key } }
        }",
        json!({ "key": key, "value": value }),
    )
    .map(drop)
}
