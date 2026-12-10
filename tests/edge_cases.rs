use rlp_core::{encode, parse, to_hex};

fn encoded(input: &str) -> String {
    to_hex(&encode(&parse(input).expect("valid input")))
}

#[test]
fn empty_items_round_trip() {
    assert_eq!(encoded("0x"), "0x80");
    assert_eq!(encoded("[]"), "0xc0");
    assert_eq!(encoded("0x,[]"), "0xc280c0");
}

#[test]
fn whitespace_between_items_is_ignored() {
    assert_eq!(encoded(" 0x01 , 0x02 "), "0xc20102");
}

#[test]
fn trailing_comma_inside_a_list_is_allowed() {
    assert_eq!(encoded("[0x01,0x02,]"), "0xc20102");
}

#[test]
fn unclosed_list_reports_an_error() {
    assert!(parse("[0x01,0x02").is_err());
}

#[test]
fn odd_digits_are_rejected() {
    assert!(parse("0x1").is_err());
}
