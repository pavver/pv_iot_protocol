//! Wire bound constants and validation helpers shared across command modules.

/// Maximum length in bytes of a device `kind` identifier.
pub const MAX_KIND_LEN: usize = 32;
/// Maximum length in bytes of a Wi-Fi SSID.
pub const MAX_SSID_LEN: usize = 32;
/// Minimum length in bytes of a non-empty Wi-Fi password.
pub const MIN_WIFI_PASSWORD_LEN: usize = 8;
/// Maximum length in bytes of a Wi-Fi password.
pub const MAX_WIFI_PASSWORD_LEN: usize = 64;
/// Maximum length in bytes of a timezone string.
pub const MAX_TZ_LEN: usize = 64;
/// Maximum length in bytes of general text fields.
pub const MAX_TEXT_LEN: usize = 200;
/// Maximum payload length in bytes of one OTA upload chunk.
pub const MAX_OTA_CHUNK_LEN: usize = 4096;

pub(crate) fn check_len(len: usize, max: usize, msg: &'static str) -> Result<(), &'static str> {
    if len <= max { Ok(()) } else { Err(msg) }
}

pub(crate) fn check_text(s: &str, msg: &'static str) -> Result<(), &'static str> {
    check_len(s.len(), MAX_TEXT_LEN, msg)
}

pub(crate) fn check_ssid(s: &str) -> Result<(), &'static str> {
    check_len(s.len(), MAX_SSID_LEN, "ssid too long")
}

pub(crate) fn check_tz(s: &str) -> Result<(), &'static str> {
    check_len(s.len(), MAX_TZ_LEN, "timezone too long")
}

pub(crate) fn check_kind(s: &str) -> Result<(), &'static str> {
    check_len(s.len(), MAX_KIND_LEN, "kind too long")?;
    if s.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        Ok(())
    } else {
        Err("kind has invalid character")
    }
}

pub(crate) fn check_wifi_password(s: &str) -> Result<(), &'static str> {
    let len = s.len();
    if len == 0 || (MIN_WIFI_PASSWORD_LEN..=MAX_WIFI_PASSWORD_LEN).contains(&len) {
        Ok(())
    } else {
        Err("wifi password must be empty or 8..=64 bytes")
    }
}
