use super::*;
use std::string::ToString;

const BOARD: Mac = Mac([0x08, 0x3a, 0xf2, 0x8e, 0xf7, 0x34]);

#[test]
fn a_mac_is_shown_as_twelve_lowercase_hex_digits() {
    assert_eq!(BOARD.to_string(), "083af28ef734");
}

#[test]
fn a_mac_is_read_back_from_hex_in_either_case_or_from_the_colon_form() {
    for text in [
        "083af28ef734",
        "083AF28EF734",
        "08:3A:F2:8E:F7:34",
        "08:3a:f2:8e:f7:34",
    ] {
        assert_eq!(text.parse(), Ok(BOARD), "{text}");
    }
}

#[test]
fn anything_else_is_not_a_mac() {
    let wrong = [
        ("", ParseError::Length),
        ("083af28ef7", ParseError::Length),
        ("083af28ef73400", ParseError::Length),
        ("083af28ef73g", ParseError::Char),
        ("08:3a:f2:8e:f7:3", ParseError::Length),
        ("08-3a-f2-8e-f7-34", ParseError::Char),
        ("083a:f28e:f734", ParseError::Length),
        ("08:3af2:8e:f7:34:", ParseError::Char),
        ("+83af28ef734", ParseError::Char),
    ];
    for (text, error) in wrong {
        assert_eq!(text.parse::<Mac>(), Err(error), "{text}");
    }
}
