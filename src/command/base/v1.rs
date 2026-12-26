//! Base device command set v1 (frozen once shipped).

use crate::command::{Validate, validate};
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// Base commands common to every pv IoT device (v1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BaseRequest {
    /// Query device identity, hardware, firmware version and capabilities.
    Info,
    /// Query runtime memory, uptime, reset reason and last crash.
    System,
    /// Query current Wi-Fi connection status.
    WifiStatus,
    /// Configure Wi-Fi credentials.
    WifiSet {
        /// Network SSID (up to 32 bytes).
        ssid: String,
        /// Network password (empty for open networks, or 8..=64 bytes).
        password: String,
    },
    /// Scan and return visible Wi-Fi networks.
    Networks,
    /// Set or change the local panel password.
    PasswordSet {
        /// New panel password (up to 200 bytes).
        new: String,
    },
    /// Disable the local panel password.
    PasswordOff,
    /// Reboot the device.
    Reboot,
    /// Read the device clock and timezone.
    ClockGet,
    /// Set the device clock and timezone.
    ClockSet {
        /// Current UTC time in seconds since the Unix epoch.
        unix_seconds: u64,
        /// Timezone string (up to 64 bytes).
        tz: String,
    },
    /// Subscribe to device state and log events.
    Subscribe,
    /// Unsubscribe from device state and log events.
    Unsubscribe,
    /// Stream device log entries starting at `from_seq`.
    LogRead {
        /// First sequence number to read.
        from_seq: u32,
    },
    /// Begin an OTA firmware upload whose body streams [`OtaChunk`] items.
    OtaBegin {
        /// Total firmware image size in bytes.
        size: u32,
        /// Expected SHA-256 digest of the firmware image.
        sha256: [u8; 32],
    },
}

impl Validate for BaseRequest {
    fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::WifiSet { ssid, password } => {
                validate::check_ssid(ssid)?;
                validate::check_wifi_password(password)
            }
            Self::PasswordSet { new } => validate::check_text(new, "password too long"),
            Self::ClockSet { tz, .. } => validate::check_tz(tz),
            Self::Info
            | Self::System
            | Self::WifiStatus
            | Self::Networks
            | Self::PasswordOff
            | Self::Reboot
            | Self::ClockGet
            | Self::Subscribe
            | Self::Unsubscribe
            | Self::LogRead { .. }
            | Self::OtaBegin { .. } => Ok(()),
        }
    }
}

/// Static identity and capability summary returned by [`BaseRequest::Info`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Info {
    /// Device kind identifier (up to 32 ASCII `[a-z0-9-]` chars).
    pub kind: String,
    /// Board or hardware revision (up to 200 bytes).
    pub hw: String,
    /// Firmware version string (up to 200 bytes).
    pub version: String,
    /// Device-specific API version number.
    pub api: u16,
    /// Enabled build capabilities (each up to 200 bytes).
    pub caps: Vec<String>,
    /// User-visible device name (up to 200 bytes).
    pub name: String,
}

impl Validate for Info {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_kind(&self.kind)?;
        validate::check_text(&self.hw, "hw too long")?;
        validate::check_text(&self.version, "version too long")?;
        for cap in &self.caps {
            validate::check_text(cap, "capability too long")?;
        }
        validate::check_text(&self.name, "name too long")
    }
}

/// Runtime health snapshot returned by [`BaseRequest::System`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct System {
    /// Currently free heap in bytes.
    pub free_heap: u32,
    /// Lowest free heap recorded since boot in bytes.
    pub min_free_heap: u32,
    /// Seconds elapsed since boot.
    pub uptime_s: u32,
    /// Cause of the most recent boot (up to 200 bytes).
    pub reset_reason: String,
    /// Summary of the last crash, if any (up to 200 bytes).
    pub last_crash: Option<String>,
}

impl Validate for System {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_text(&self.reset_reason, "reset_reason too long")?;
        if let Some(crash) = &self.last_crash {
            validate::check_text(crash, "last_crash too long")?;
        }
        Ok(())
    }
}

/// Current Wi-Fi connection status returned by [`BaseRequest::WifiStatus`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WifiStatus {
    /// Whether the device is connected to an access point.
    pub connected: bool,
    /// Connected or configured SSID (up to 32 bytes).
    pub ssid: String,
    /// Received signal strength in dBm when connected.
    pub rssi: Option<i8>,
    /// Assigned IP address text when connected (up to 200 bytes).
    pub ip: Option<String>,
}

impl Validate for WifiStatus {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_ssid(&self.ssid)?;
        if let Some(ip) = &self.ip {
            validate::check_text(ip, "ip too long")?;
        }
        Ok(())
    }
}

/// One Wi-Fi access point reported by [`BaseRequest::Networks`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// Network SSID (up to 32 bytes).
    pub ssid: String,
    /// Received signal strength in dBm.
    pub rssi: i8,
    /// Whether the network requires authentication.
    pub secure: bool,
}

impl Validate for Network {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_ssid(&self.ssid)
    }
}

/// Device clock reading and timezone returned by [`BaseRequest::ClockGet`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// Current UTC time in seconds since the Unix epoch, if synced.
    pub unix_seconds: Option<u64>,
    /// Configured timezone string (up to 64 bytes).
    pub tz: String,
}

impl Validate for Clock {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_tz(&self.tz)
    }
}

/// Base command responses (v1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BaseResponse {
    /// Response to [`BaseRequest::Info`].
    Info(Info),
    /// Response to [`BaseRequest::System`].
    System(System),
    /// Response to [`BaseRequest::WifiStatus`].
    WifiStatus(WifiStatus),
    /// Response to [`BaseRequest::Networks`].
    Networks(Vec<Network>),
    /// Response to [`BaseRequest::ClockGet`].
    Clock(Clock),
    /// Acknowledgement for commands with no payload.
    Ok,
}

impl Validate for BaseResponse {
    fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Info(info) => info.validate(),
            Self::System(sys) => sys.validate(),
            Self::WifiStatus(status) => status.validate(),
            Self::Networks(list) => {
                for net in list {
                    net.validate()?;
                }
                Ok(())
            }
            Self::Clock(clock) => clock.validate(),
            Self::Ok => Ok(()),
        }
    }
}

/// Severity level of a device [`LogLine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    /// Error condition.
    Error,
    /// Warning condition.
    Warn,
    /// Normal operational message.
    Info,
    /// Verbose diagnostic message.
    Debug,
}

/// One line of device log, carried as an event or a `LogRead` stream item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogLine {
    /// Monotonic sequence number assigned by the device.
    pub seq: u32,
    /// Milliseconds since boot.
    pub uptime_ms: u32,
    /// Log severity level.
    pub level: Level,
    /// Log message text (up to 200 bytes).
    pub text: String,
}

impl LogLine {
    /// Worst-case postcard encoded length of a valid [`LogLine`]:
    /// two `u32` varints + 1-byte level + length varint + `MAX_TEXT_LEN` bytes.
    pub const MAX_ENCODED_LEN: usize = crate::command::varint_len_usize(u32::MAX as usize) * 2
        + 1
        + crate::command::varint_len_usize(validate::MAX_TEXT_LEN)
        + validate::MAX_TEXT_LEN;
}

impl Validate for LogLine {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_text(&self.text, "log text too long")
    }
}

/// One chunk of an OTA firmware upload stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtaChunk {
    /// Byte offset of this chunk in the firmware image.
    pub offset: u32,
    /// Chunk payload bytes (up to 4096 bytes).
    pub bytes: Vec<u8>,
}

impl OtaChunk {
    /// Worst-case postcard encoded length of a valid [`OtaChunk`]:
    /// `u32` varint + length varint + `MAX_OTA_CHUNK_LEN` bytes.
    pub const MAX_ENCODED_LEN: usize = crate::command::varint_len_usize(u32::MAX as usize)
        + crate::command::varint_len_usize(validate::MAX_OTA_CHUNK_LEN)
        + validate::MAX_OTA_CHUNK_LEN;
}

impl Validate for OtaChunk {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_len(
            self.bytes.len(),
            validate::MAX_OTA_CHUNK_LEN,
            "ota chunk too large",
        )
    }
}
