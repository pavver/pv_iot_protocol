use super::*;
use std::{format, string::ToString};

const BOARD: Mac = Mac([0x08, 0x3a, 0xf2, 0x8e, 0xf7, 0x34]);

fn nonce() -> Nonce {
    Nonce(core::array::from_fn(|i| i as u8))
}

/// Expected tags come from an independent computation (Python's hmac).
const KEY_256: Key = Key({
    let mut key = [0; 32];
    let mut i = 0;
    while i < 32 {
        key[i] = 100 + i as u8;
        i += 1;
    }
    key
});
const TAG_256: &str = "c6fdc2b455119e765ef9535f0d7620ac307701820def62b27ae6e96cc599bb98";
/// An old device's 128-bit secret, used as its key.
fn key_128() -> Key {
    Key::from([
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ])
}
const TAG_128: &str = "1e8af025111a3900fd430025911662de452856d70ffe25681c76cfa7007f7a4e";

#[test]
fn the_message_is_the_prefix_the_mac_and_the_nonce() {
    let message = message(BOARD, &nonce());
    assert_eq!(&message[..14], b"pv-iot/auth/v1");
    assert_eq!(&message[14..20], &BOARD.0);
    assert_eq!(&message[20..], &nonce().0);
}

#[test]
fn a_key_signs_the_answer_as_hmac_sha256_does() {
    assert_eq!(sign(&KEY_256, BOARD, &nonce()).to_string(), TAG_256);
    assert_eq!(sign(&key_128(), BOARD, &nonce()).to_string(), TAG_128);
}

#[test]
fn the_server_accepts_the_right_answer() {
    let tag = TAG_256.parse().unwrap();
    assert!(verify(&KEY_256, BOARD, &nonce(), &tag));
}

#[test]
fn the_server_refuses_an_answer_from_another_key_mac_or_nonce() {
    let tag = TAG_256.parse().unwrap();
    assert!(!verify(&key_128(), BOARD, &nonce(), &tag));
    assert!(!verify(
        &KEY_256,
        Mac([0x08, 0x3a, 0xf2, 0x8e, 0xf7, 0x35]),
        &nonce(),
        &tag
    ));
    let mut other = nonce();
    other.0[31] ^= 1;
    assert!(!verify(&KEY_256, BOARD, &other, &tag));
    let mut forged = tag;
    forged.0[0] ^= 1;
    assert!(!verify(&KEY_256, BOARD, &nonce(), &forged));
}

#[test]
fn nonces_and_tags_travel_as_64_hex_digits() {
    let shown = nonce().to_string();
    assert_eq!(
        shown,
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert_eq!(shown.parse(), Ok(nonce()));
    assert_eq!(shown.to_uppercase().parse(), Ok(nonce()));
    assert_eq!(shown[..62].parse::<Nonce>(), Err(ParseError::Length));
    assert_eq!(shown.parse::<Tag>().map(|tag| tag.0), Ok(nonce().0));
    let long = format!("{shown}00");
    assert_eq!(
        long.parse::<Tag>().map(|tag| tag.0),
        Err(ParseError::Length)
    );
    let bad = format!("{}zz", &shown[..62]);
    assert_eq!(bad.parse::<Tag>().map(|tag| tag.0), Err(ParseError::Char));
}
