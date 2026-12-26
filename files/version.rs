//! Static build info for Godot Engine Mono 3 5.

pub const BUILD_VERSION: &str  = "v4.6.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "8342d8fab67a";
pub const BUILD_TIMESTAMP: u64 = 1779286535;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Godot Engine Mono 3 5", BUILD_VERSION, BUILD_CHANNEL)
}
