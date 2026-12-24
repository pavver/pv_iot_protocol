//! How a device proves it holds its key: the server sends a [`Nonce`], the
//! device answers with a [`Tag`], an HMAC-SHA256 over [`message`]. The key
//! never travels. On a chip with an HMAC peripheral the firmware hands it
//! [`message`]; elsewhere [`sign`] computes the tag in software.

use crate::{Mac, ParseError, hex};
use core::{fmt, str::FromStr};
use hmac::{Hmac, KeyInit, Mac as _};
use sha2::Sha256;

/// What every signed message starts with, so a tag made to log in is good
/// for nothing else.
pub const PREFIX: &[u8; 14] = b"pv-iot/auth/v1";

/// The bytes a device signs: [`PREFIX`], its MAC and the server's nonce.
pub const MESSAGE_LEN: usize = 14 + 6 + 32;

/// The server's one-time challenge: 32 random bytes, as 64 hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nonce(pub [u8; 32]);

/// A device's answer to a nonce: 32 bytes, as 64 hex digits. It has no
/// `==`: check one with [`verify`], which takes the same time wherever two
/// tags differ.
#[derive(Debug, Clone, Copy)]
pub struct Tag(pub [u8; 32]);

/// A device's key: 256 bits the server made for it. No `Debug`, so it
/// stays out of logs.
#[derive(Clone)]
pub struct Key(pub [u8; 32]);

/// An old device's 128-bit secret as its key. HMAC pads a short key with
/// zeros, so the padded key signs exactly as the secret alone would.
impl From<[u8; 16]> for Key {
    fn from(secret: [u8; 16]) -> Self {
        let mut key = [0; 32];
        key[..16].copy_from_slice(&secret);
        Self(key)
    }
}

/// The message the device with `mac` signs to answer `nonce`.
pub fn message(mac: Mac, nonce: &Nonce) -> [u8; MESSAGE_LEN] {
    let mut message = [0; MESSAGE_LEN];
    let (prefix, rest) = message.split_at_mut(PREFIX.len());
    let (mac_part, nonce_part) = rest.split_at_mut(mac.0.len());
    prefix.copy_from_slice(PREFIX);
    mac_part.copy_from_slice(&mac.0);
    nonce_part.copy_from_slice(&nonce.0);
    message
}

fn hmac(key: &Key, mac: Mac, nonce: &Nonce) -> Hmac<Sha256> {
    let mut hmac = Hmac::<Sha256>::new_from_slice(&key.0).expect("HMAC takes a key of any length");
    hmac.update(&message(mac, nonce));
    hmac
}

/// The tag `key` gives for `mac` answering `nonce`: the device's software
/// signer, and what the server checks against.
pub fn sign(key: &Key, mac: Mac, nonce: &Nonce) -> Tag {
    Tag(hmac(key, mac, nonce).finalize().into_bytes().into())
}

/// True when `tag` is what `key` gives for `mac` answering `nonce`; the
/// comparison takes the same time wherever the tags differ.
pub fn verify(key: &Key, mac: Mac, nonce: &Nonce, tag: &Tag) -> bool {
    hmac(key, mac, nonce).verify_slice(&tag.0).is_ok()
}

macro_rules! hex_bytes {
    ($name:ident) => {
        impl FromStr for $name {
            type Err = ParseError;

            fn from_str(text: &str) -> Result<Self, ParseError> {
                hex::parse(text.as_bytes()).map(Self)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                hex::write(f, &self.0)
            }
        }
    };
}
hex_bytes!(Nonce);
hex_bytes!(Tag);

#[cfg(test)]
mod tests;
