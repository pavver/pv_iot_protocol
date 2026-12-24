use super::*;
use std::string::ToString;

/// Expected values come from an independent computation (Python's hashlib).
const KNOWN: [([u8; 6], &str); 3] = [
    ([0x08, 0x3a, 0xf2, 0x8e, 0xf7, 0x34], "B78X-5VV8"),
    ([0; 6], "XXTR-X8RY"),
    ([0xff; 6], "MY8A-HE51"),
];

#[test]
fn the_short_id_comes_from_the_mac_as_two_groups_of_four() {
    for (mac, shown) in KNOWN {
        assert_eq!(ShortId::of(Mac(mac)).to_string(), shown);
    }
}

#[test]
fn a_short_id_is_read_back_as_shown() {
    for (mac, shown) in KNOWN {
        assert_eq!(shown.parse(), Ok(ShortId::of(Mac(mac))), "{shown}");
    }
}

#[test]
fn reading_forgives_case_a_missing_dash_and_letters_taken_for_digits() {
    let id: ShortId = "B78X-5VV8".parse().unwrap();
    for text in ["b78x-5vv8", "B78X5VV8", "b78x5vv8"] {
        assert_eq!(text.parse(), Ok(id), "{text}");
    }
    let ones: ShortId = "1010-1010".parse().unwrap();
    for text in ["IOIO-IOIO", "lolo-lolo", "L0i0-1OlO"] {
        assert_eq!(text.parse(), Ok(ones), "{text}");
    }
}

#[test]
fn every_character_of_the_alphabet_reads_back_to_itself() {
    let alphabet = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    for chunk in alphabet.as_bytes().chunks(8) {
        let text = core::str::from_utf8(chunk).unwrap();
        let id: ShortId = text.parse().unwrap();
        let shown = id.to_string();
        assert_eq!(shown.replace('-', ""), text);
    }
}

#[test]
fn anything_else_is_not_a_short_id() {
    let wrong = [
        ("", ParseError::Length),
        ("B78X-5VV", ParseError::Length),
        ("B78X-5VV88", ParseError::Length),
        ("B78X--5VV8", ParseError::Length),
        ("B78X-5VVU", ParseError::Char),
        ("B78X 5VV8", ParseError::Char),
        ("B7-8X5VV8", ParseError::Char),
        ("-B78X5VV8", ParseError::Char),
        ("B78X-5VЖ8", ParseError::Char),
    ];
    for (text, error) in wrong {
        assert_eq!(text.parse::<ShortId>(), Err(error), "{text}");
    }
}
