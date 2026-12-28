//! What this service reads of `server.toml`, the manifest server-manager
//! manages it by: its port.

/// The `port` of `server.toml`. This is not a TOML parser: it reads the one
/// key this service needs, written as the manifest writes it, a `port = N`
/// line of its own.
pub fn port_from_manifest(manifest: &str) -> Option<u16> {
    manifest.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        if key.trim() != "port" {
            return None;
        }
        let value = value.split('#').next()?.trim();
        value.parse().ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_is_read_from_the_manifest() {
        // Red when the port is taken from anywhere but server.toml, or a
        // trailing comment on its line breaks the read.
        let manifest = "[[service]]\nname = \"xr-freed-to-udp\"\nhost = \"0.0.0.0\"  # LAN\nport = 10000  # the page\nhealth_path = \"/health\"\n";
        assert_eq!(port_from_manifest(manifest), Some(10000));
        assert_eq!(port_from_manifest("name = \"x\"\n"), None);
        assert_eq!(port_from_manifest("port = \"ten\"\n"), None);
    }
}
