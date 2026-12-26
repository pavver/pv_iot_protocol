//! The protocol shared by pv IoT devices and their server: who a device is
//! and how it proves it.
//!
//! - [`Mac`]: the device's factory MAC, its identity on the server.
//! - [`ShortId`]: the eight characters a person reads from the device and
//!   quotes to support, computed from the MAC.
//! - [`auth`]: the challenge and answer by which a device proves it holds
//!   its key, without the key ever leaving it.
//! - `command` (feature `commands`): versioned postcard command layer shared
//!   by devices, server and clients.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "commands")]
extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod auth;
#[cfg(feature = "commands")]
pub mod command;
mod hex;
mod mac;
mod short_id;

pub use mac::Mac;
pub use short_id::ShortId;

/// Why a string is not the value it should be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Too few or too many characters.
    Length,
    /// A character the format does not allow.
    Char,
}

impl core::fmt::Display for ParseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Length => "wrong length",
            Self::Char => "character not allowed",
        })
    }
}

impl core::error::Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn a_parse_error_says_what_is_wrong() {
        assert_eq!(ParseError::Length.to_string(), "wrong length");
        assert_eq!(ParseError::Char.to_string(), "character not allowed");
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
