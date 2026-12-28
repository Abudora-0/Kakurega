use std::time::Duration;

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
    let mut body: Value = agent(limit)
        .post(&url)
        .send_json(json!({ "query": query, "variables": variables }))
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|e| format!("Suwayomi did not answer: {e}"))?;

    if let Some(message) = body["errors"][0]["message"].as_str() {
        return Err(message.to_string());
    }
    Ok(body["data"].take())
}
