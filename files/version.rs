//! Static build info for Aescripts Plexus 3.

pub const BUILD_VERSION: &str  = "v2.7.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "41d952ba4601";
pub const BUILD_TIMESTAMP: u64 = 1761302173;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Aescripts Plexus 3", BUILD_VERSION, BUILD_CHANNEL)
}
