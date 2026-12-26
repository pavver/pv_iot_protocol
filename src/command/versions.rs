//! Per-connection protocol version announcement.

use super::{
    DecodeError, EncodeError, Validate, decode_item, encode_item, encode_item_to_slice, validate,
};
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// Protocol versions announced once per connection during setup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Versions {
    /// Version of the base command set (`1` for [`super::base::v1`]).
    pub base: u16,
    /// Device kind identifier, up to 32 ASCII `[a-z0-9-]` characters.
    pub kind: String,
    /// Version of the device-specific command set.
    pub device: u16,
}

impl Versions {
    /// Worst-case postcard encoded length of a valid [`Versions`] value:
    /// two `u16` varints + length varint + `MAX_KIND_LEN` bytes.
    pub const MAX_ENCODED_LEN: usize = super::varint_len_usize(u16::MAX as usize)
        + super::varint_len_usize(validate::MAX_KIND_LEN)
        + validate::MAX_KIND_LEN
        + super::varint_len_usize(u16::MAX as usize);
}

impl Validate for Versions {
    fn validate(&self) -> Result<(), &'static str> {
        validate::check_kind(&self.kind)
    }
}

/// Encodes [`Versions`] into a new byte vector.
pub fn encode_versions(versions: &Versions) -> Result<Vec<u8>, EncodeError> {
    encode_item(versions)
}

/// Encodes [`Versions`] into `buf` without heap allocation.
pub fn encode_versions_to_slice<'a>(
    versions: &Versions,
    buf: &'a mut [u8],
) -> Result<&'a mut [u8], EncodeError> {
    encode_item_to_slice(versions, buf)
}

/// Decodes and validates [`Versions`] from postcard bytes.
pub fn decode_versions(bytes: &[u8]) -> Result<Versions, DecodeError> {
    decode_item(bytes)
}
