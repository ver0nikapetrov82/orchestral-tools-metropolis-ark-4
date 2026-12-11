//! Static build info for Orchestral Tools Metropolis Ark 4.

pub const BUILD_VERSION: &str  = "v4.1.2";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "4b513e033d1a";
pub const BUILD_TIMESTAMP: u64 = 1740041728;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Orchestral Tools Metropolis Ark 4", BUILD_VERSION, BUILD_CHANNEL)
}
