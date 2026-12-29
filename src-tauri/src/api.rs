use std::{io::Read, time::Duration};

use serde_json::{json, Value};

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}

pub fn responds(url: &str) -> bool {
    agent(Duration::from_millis(800)).get(url).call().is_ok()
}

/// Runs a query against Suwayomi and returns its `data` object.
pub fn graphql(port: u16, query: &str) -> Result<Value, String> {
    mutate(port, query, Value::Null)
}

/// Like `graphql`, for requests that carry variables.
pub fn mutate(port: u16, query: &str, variables: Value) -> Result<Value, String> {
    request(port, query, variables, Duration::from_secs(15))
}

/// For requests that make Suwayomi go out to the internet.
pub fn slow(port: u16, query: &str, variables: Value) -> Result<Value, String> {
    request(port, query, variables, Duration::from_secs(60))
}

fn request(port: u16, query: &str, variables: Value, limit: Duration) -> Result<Value, String> {
    let url = format!("http://127.0.0.1:{port}/api/graphql");
    let answer = agent(limit)
        .post(&url)
        .send_json(json!({ "query": query, "variables": variables }))
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|e| format!("Suwayomi did not answer: {e}"))?;
    data(answer)
}

fn data(mut answer: Value) -> Result<Value, String> {
    if let Some(message) = answer["errors"][0]["message"].as_str() {
        return Err(message.to_string());
    }
    Ok(answer["data"].take())
}

/// Fetches a file Suwayomi made, such as a backup.
pub fn download(port: u16, path: &str) -> Result<Vec<u8>, String> {
    let url = format!("http://127.0.0.1:{port}{path}");
    let mut bytes = Vec::new();
    agent(Duration::from_secs(60))
        .get(&url)
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Like `graphql`, for a query whose `$backup` variable is a file.
pub fn upload(port: u16, query: &str, file: &[u8]) -> Result<Value, String> {
    const EDGE: &str = "kakurega-7f3a9c1e5b";
    let part = |name: &str| format!("--{EDGE}\r\nContent-Disposition: form-data; name=\"{name}\"");
    let operations = json!({ "query": query, "variables": { "backup": null } });
    let mut body = format!(
        "{}\r\n\r\n{operations}\r\n{}\r\n\r\n{}\r\n{}; filename=\"backup.tachibk\"\r\n\
         Content-Type: application/octet-stream\r\n\r\n",
        part("operations"),
        part("map"),
        json!({ "0": ["variables.backup"] }),
        part("0"),
    )
    .into_bytes();
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{EDGE}--\r\n").as_bytes());

    let url = format!("http://127.0.0.1:{port}/api/graphql");
    let answer = agent(Duration::from_secs(120))
        .post(&url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={EDGE}"),
        )
        .send(&body[..])
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|e| format!("Suwayomi did not answer: {e}"))?;
    data(answer)
}
