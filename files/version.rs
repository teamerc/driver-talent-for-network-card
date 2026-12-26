//! Static build info for Driver Talent For Network Card.

pub const BUILD_VERSION: &str  = "v4.7.21";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6bed51f7dc92";
pub const BUILD_TIMESTAMP: u64 = 1795184877;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Driver Talent For Network Card", BUILD_VERSION, BUILD_CHANNEL)
}
