//! The device's short id: eight characters a person reads and quotes.

use crate::{Mac, ParseError};
use core::{fmt, str::FromStr};
use sha2::{Digest, Sha256};

/// Crockford's base32: no `I`, `L`, `O` or `U`.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// The characters of a short id, without the dash.
const LEN: usize = 8;
/// Where the dash stands between the two groups.
const DASH_AT: usize = 4;

/// Eight Crockford base32 characters in two groups, `B78X-5VV8`: the first
/// 40 bits of `SHA-256("pv-iot/id/" ‖ MAC)`.
///
/// Two devices may share one (about 1 in 10¹² for a pair, about 1 in
/// 20 000 that any two among 10 000 devices do); the server keys devices by
/// [`Mac`] and computes this from it. Parsing forgives case, a missing
/// dash, `O` for `0` and `I` or `L` for `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShortId([u8; 5]);

impl ShortId {
    /// The short id of the device with factory MAC `mac`.
    pub fn of(mac: Mac) -> Self {
        let hash = Sha256::new()
            .chain_update(b"pv-iot/id/")
            .chain_update(mac.0)
            .finalize();
        let mut bytes = [0; 5];
        bytes.copy_from_slice(&hash[..5]);
        Self(bytes)
    }

    /// The value of each of the eight characters, five bits each, first first.
    fn digits(self) -> [u8; LEN] {
        let bits = self
            .0
            .iter()
            .fold(0u64, |bits, &byte| bits << 8 | u64::from(byte));
        core::array::from_fn(|i| (bits >> (5 * (LEN - 1 - i)) & 31) as u8)
    }

    fn from_digits(digits: [u8; LEN]) -> Self {
        let bits = digits
            .iter()
            .fold(0u64, |bits, &digit| bits << 5 | u64::from(digit));
        let mut bytes = [0; 5];
        bytes.copy_from_slice(&bits.to_be_bytes()[3..]);
        Self(bytes)
    }
}

/// The value of one character, forgiving case and the letters taken for
/// digits: `O` for `0`, `I` and `L` for `1`.
fn digit(c: char) -> Result<u8, ParseError> {
    let c = match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    };
    ALPHABET
        .iter()
        .position(|&a| char::from(a) == c)
        .map(|value| value as u8)
        .ok_or(ParseError::Char)
}

impl FromStr for ShortId {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, ParseError> {
        let count = text.chars().count();
        let dashed = text.chars().nth(DASH_AT) == Some('-');
        match (count, dashed) {
            (9, true) | (8, false) => {}
            (9, false) => return Err(ParseError::Char),
            _ => return Err(ParseError::Length),
        }
        let mut digits = [0; LEN];
        let chars = text
            .chars()
            .enumerate()
            .filter(|&(i, _)| !(dashed && i == DASH_AT));
        for (slot, (_, c)) in digits.iter_mut().zip(chars) {
            *slot = digit(c)?;
        }
        Ok(Self::from_digits(digits))
    }
}

impl fmt::Display for ShortId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, digit) in self.digits().into_iter().enumerate() {
            if i == DASH_AT {
                f.write_str("-")?;
            }
            write!(f, "{}", char::from(ALPHABET[usize::from(digit)]))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
