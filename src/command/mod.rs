//! Versioned postcard command layer shared by pv IoT devices, server and
//! clients (enabled by the `commands` feature).
//!
//! Large transfers (logs, firmware images) travel as streams of small
//! independently encoded postcard items ([`base::v1::LogLine`],
//! [`base::v1::OtaChunk`]), never as one oversized value.

pub mod base;
pub mod envelope;
mod validate;
mod versions;

use alloc::vec::Vec;
use core::fmt;
use serde::{Serialize, de::DeserializeOwned};

pub use envelope::{
    Event, Failure, FailureCode, Request, Response, decode_event, decode_request, decode_response,
    encode_event, encode_event_to_slice, encode_request, encode_request_to_slice, encode_response,
    encode_response_to_slice,
};
pub use validate::{
    MAX_KIND_LEN, MAX_OTA_CHUNK_LEN, MAX_SSID_LEN, MAX_TEXT_LEN, MAX_TZ_LEN, MAX_WIFI_PASSWORD_LEN,
    MIN_WIFI_PASSWORD_LEN,
};
pub use versions::{Versions, decode_versions, encode_versions, encode_versions_to_slice};

/// Validates decoded protocol data against wire bounds.
pub trait Validate {
    /// Checks all field bounds, returning a static reason on failure.
    fn validate(&self) -> Result<(), &'static str>;
}

/// Why a protocol value could not be encoded to wire bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The provided output slice was too small.
    BufferTooSmall,
    /// The serializer failed to encode the value.
    Serialize,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BufferTooSmall => "output buffer too small",
            Self::Serialize => "failed to serialize value",
        })
    }
}

impl core::error::Error for EncodeError {}

/// Why wire bytes could not be decoded into a valid protocol value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes are not a known command, variant or valid wire encoding.
    Unsupported,
    /// The wire shape matched, but a field violated protocol bounds.
    Invalid(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("unsupported command or wire format"),
            Self::Invalid(reason) => write!(f, "invalid field: {reason}"),
        }
    }
}

impl core::error::Error for DecodeError {}

/// Number of bytes postcard's LEB128 varint uses to encode `n`.
pub const fn varint_len_usize(mut n: usize) -> usize {
    let mut len = 1;
    while n >= 0x80 {
        n >>= 7;
        len += 1;
    }
    len
}

fn map_encode_error(err: postcard::Error) -> EncodeError {
    match err {
        postcard::Error::SerializeBufferFull => EncodeError::BufferTooSmall,
        _ => EncodeError::Serialize,
    }
}

/// Encodes a single protocol item into an allocated postcard byte vector.
pub fn encode_item<T: Serialize>(item: &T) -> Result<Vec<u8>, EncodeError> {
    postcard::to_allocvec(item).map_err(map_encode_error)
}

/// Encodes a single protocol item into `buf` without heap allocation.
pub fn encode_item_to_slice<'a, T: Serialize>(
    item: &T,
    buf: &'a mut [u8],
) -> Result<&'a mut [u8], EncodeError> {
    postcard::to_slice(item, buf).map_err(map_encode_error)
}

/// Decodes a single postcard item, rejecting trailing bytes and checking bounds.
pub fn decode_item<T: DeserializeOwned + Validate>(bytes: &[u8]) -> Result<T, DecodeError> {
    let (value, rest) =
        postcard::take_from_bytes::<T>(bytes).map_err(|_| DecodeError::Unsupported)?;
    if !rest.is_empty() {
        return Err(DecodeError::Unsupported);
    }
    value.validate().map_err(DecodeError::Invalid)?;
    Ok(value)
}

#[cfg(test)]
mod tests;
