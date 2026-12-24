//! Whatever is shown reads back as the same value, no text makes a parser
//! panic, and whatever text is accepted shows in a form that reads back to
//! it: the server parses what devices and people send it.

use pv_iot_protocol::{
    Mac, ShortId,
    auth::{Nonce, Tag},
};

/// A small, fixed pseudo-random sequence: the same values on every run.
fn bytes(seed: u64) -> impl Iterator<Item = u8> {
    let mut state = seed;
    core::iter::from_fn(move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        Some((state >> 56) as u8)
    })
}

#[test]
fn macs_short_ids_nonces_and_tags_read_back_as_shown() {
    for seed in 0..5000 {
        let mut random = bytes(seed);
        let mac = Mac(core::array::from_fn(|_| random.next().unwrap()));
        assert_eq!(mac.to_string().parse(), Ok(mac));
        let id = ShortId::of(mac);
        assert_eq!(id.to_string().parse(), Ok(id));
        let nonce = Nonce(core::array::from_fn(|_| random.next().unwrap()));
        assert_eq!(nonce.to_string().parse(), Ok(nonce));
        let tag = Tag(core::array::from_fn(|_| random.next().unwrap()));
        assert_eq!(tag.to_string().parse::<Tag>().map(|t| t.0), Ok(tag.0));
    }
}

#[test]
fn no_text_makes_a_parser_panic() {
    let pieces = [
        "", "0", "a", "Z", "-", ":", "Ж", "é", " ", "ff", "08:3a:", "B78X-", "\0",
    ];
    for seed in 0..20000 {
        let mut random = bytes(seed);
        let len = random.next().unwrap() % 24;
        let text: String = (0..len)
            .map(|_| pieces[usize::from(random.next().unwrap()) % pieces.len()])
            .collect();
        if let Ok(mac) = text.parse::<Mac>() {
            assert_eq!(mac.to_string().parse(), Ok(mac));
        }
        if let Ok(id) = text.parse::<ShortId>() {
            assert_eq!(id.to_string().parse(), Ok(id));
        }
        if let Ok(nonce) = text.parse::<Nonce>() {
            assert_eq!(nonce.to_string().parse(), Ok(nonce));
        }
        if let Ok(tag) = text.parse::<Tag>() {
            assert_eq!(tag.to_string().parse::<Tag>().map(|t| t.0), Ok(tag.0));
        }
    }
}
