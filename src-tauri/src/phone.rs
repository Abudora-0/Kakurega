use std::{fs, net::UdpSocket, path::Path};

pub struct Listener {
    pub port: u16,
    /// False when SyncYomi only accepts connections from this PC.
    pub open_to_network: bool,
}

/// Reads host and port from SyncYomi's config.toml.
pub fn sync_listener(syncyomi_dir: &Path) -> Listener {
    let config = fs::read_to_string(syncyomi_dir.join("config.toml")).unwrap_or_default();
    let value = |name: &str| {
        config.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == name).then(|| value.trim().trim_matches('"').to_string())
        })
    };
    let host = value("host").unwrap_or_else(|| "localhost".into());
    Listener {
        port: value("port").and_then(|p| p.parse().ok()).unwrap_or(8282),
        open_to_network: host != "localhost" && host != "127.0.0.1",
    }
}

/// The address of the network card that reaches the internet. Nothing is sent.
pub fn lan_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}
