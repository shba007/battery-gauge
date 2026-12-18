//! Build-time configuration injected from `.env` by build.rs (see `.env.example`).
//! Nothing secret lives in this file, so it is safe to commit.

pub const WIFI_SSID: &str = env!("WIFI_SSID");
pub const WIFI_PASS: &str = env!("WIFI_PASSWORD");
