//! The device's factory MAC: its identity on the server.

use crate::{ParseError, hex};
use core::{fmt, str::FromStr};

/// A factory MAC, shown as 12 lowercase hex digits: `083af28ef734`.
///
/// Parsing also takes capitals and the colon form a sticker shows
/// (`08:3A:F2:8E:F7:34`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mac(pub [u8; 6]);

impl FromStr for Mac {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, ParseError> {
        match text.len() {
            12 => hex::parse(text.as_bytes()).map(Self),
            17 => {
                let mut digits = [0; 12];
                for (i, &c) in text.as_bytes().iter().enumerate() {
                    match (i % 3 == 2, c) {
                        (true, b':') => {}
                        (false, c) => digits[i - i / 3] = c,
                        _ => return Err(ParseError::Char),
                    }
                }
                hex::parse(&digits).map(Self)
            }
            _ => Err(ParseError::Length),
        }
    }
}

impl fmt::Display for Mac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        hex::write(f, &self.0)
    }
}

#[cfg(test)]
mod tests;
