use std::{
    fs,
    net::{IpAddr, Ipv4Addr, UdpSocket},
    path::Path,
};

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
    address_towards("192.0.2.1:9").map(|ip| ip.to_string())
}

pub fn tailscale_installed() -> bool {
    std::env::var_os("ProgramFiles")
        .is_some_and(|dir| Path::new(&dir).join(r"Tailscale\tailscale.exe").is_file())
}

/// This PC's address on Tailscale while it is connected.
pub fn tailscale_ip() -> Option<String> {
    // Tailscale answers DNS here, so only its own adapter routes to it
    address_towards("100.100.100.100:53")
        .filter(|ip| on_tailnet(*ip))
        .map(|ip| ip.to_string())
}

fn address_towards(target: &str) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect(target).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

// 100.64.0.0/10
fn on_tailnet(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();
    first == 100 && (64..128).contains(&second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_tailscale_address() {
        assert!(on_tailnet(Ipv4Addr::new(100, 101, 2, 3)));
        assert!(!on_tailnet(Ipv4Addr::new(100, 20, 2, 3)));
        assert!(!on_tailnet(Ipv4Addr::new(192, 168, 1, 5)));
    }
}
