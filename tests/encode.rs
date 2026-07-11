use rlp_core::{encode, parse, to_hex, Item};

fn encoded(input: &str) -> String {
    to_hex(&encode(&parse(input).expect("valid input")))
}

#[test]
fn spec_examples() {
    assert_eq!(encoded("0x"), "0x80");
    assert_eq!(encoded("[]"), "0xc0");
    assert_eq!(encoded("0x00"), "0x00");
    assert_eq!(encoded("0x0f"), "0x0f");
    assert_eq!(encoded("0x0400"), "0x820400");
    assert_eq!(encoded("0x646f67"), "0x83646f67");
    assert_eq!(encoded("0x64,0x6f,0x67"), "0xc3646f67");
}

#[test]
fn nested_lists_match_the_spec() {
    assert_eq!(encoded("[],[[]],[[],[[]]]"), "0xc7c0c1c0c3c0c1c0");
    assert_eq!(encoded("[[]]"), "0xc1c0");
}

#[test]
fn long_byte_strings_get_a_length_of_length() {
    let item = Item::Bytes(vec![0x61; 56]);
    let out = encode(&item);
    assert_eq!(out[0], 0xb8);
    assert_eq!(out[1], 56);
    assert_eq!(out.len(), 58);
}

#[test]
fn long_lists_get_a_length_of_length() {
    let children = (0..60).map(|_| Item::Bytes(vec![0x01])).collect();
    let out = encode(&Item::List(children));
    assert_eq!(out[0], 0xf8);
    assert_eq!(out[1], 60);
    assert_eq!(out.len(), 62);
}

#[test]
fn missing_prefix_is_an_error() {
    assert!(parse("01").is_err());
}
