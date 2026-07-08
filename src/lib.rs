//! Minimal RLP encoder used by the `rlpenc` command line tool.
//!
//! The text form accepts `0x` byte strings and square bracketed lists.
//! Commas at the top level build an implicit list, which keeps calls like
//! `rlpenc 0x01,0x02,0x03` short.

use std::fmt;
use std::fmt::Write as _;

/// One RLP item: a byte string or a list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

/// Errors returned by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or ended in the middle of a list.
    EmptyInput,
    /// A byte string did not start with `0x`.
    MissingPrefix(usize),
    /// A byte string had an odd number of hex digits.
    OddHexDigits(usize),
    /// A list was opened but never closed.
    UnclosedList(usize),
    /// Something followed a complete item.
    TrailingInput(usize),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyInput => write!(f, "input ended before an item was read"),
            ParseError::MissingPrefix(pos) => write!(f, "item at offset {} needs a 0x prefix", pos),
            ParseError::OddHexDigits(pos) => {
                write!(f, "item at offset {} has an odd number of hex digits", pos)
            }
            ParseError::UnclosedList(pos) => write!(f, "list opened at offset {} is not closed", pos),
            ParseError::TrailingInput(pos) => write!(f, "unexpected input at offset {}", pos),
        }
    }
}

impl std::error::Error for ParseError {}

/// Encode one item into its RLP byte representation.
pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(data) => encode_bytes(data),
        Item::List(children) => {
            let mut payload = Vec::new();
            for child in children {
                payload.extend_from_slice(&encode(child));
            }
            let mut out = length_prefix(payload.len(), 0xc0, 0xf7);
            out.extend_from_slice(&payload);
            out
        }
    }
}

fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    let mut out = length_prefix(data.len(), 0x80, 0xb7);
    out.extend_from_slice(data);
    out
}

fn length_prefix(len: usize, short_base: u8, long_base: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![short_base + len as u8];
    }
    let mut len_bytes = Vec::new();
    let mut value = len;
    while value > 0 {
        len_bytes.insert(0, (value & 0xff) as u8);
        value >>= 8;
    }
    let mut out = Vec::with_capacity(len_bytes.len() + 1);
    out.push(long_base + len_bytes.len() as u8);
    out.extend_from_slice(&len_bytes);
    out
}

/// Format bytes as `0x` followed by lowercase hex.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        let _ = write!(out, "{:02x}", byte);
    }
    out
}

/// Parse the text form into an [`Item`].
pub fn parse(input: &str) -> Result<Item, ParseError> {
    let mut parser = Parser::new(input);
    parser.skip_whitespace();
    if parser.at_end() {
        return Err(ParseError::EmptyInput);
    }
    let mut items = Vec::new();
    loop {
        items.push(parser.item()?);
        parser.skip_whitespace();
        match parser.peek() {
            Some(',') => parser.bump(),
            Some(_) => return Err(ParseError::TrailingInput(parser.offset())),
            None => break,
        }
    }
    if items.len() == 1 {
        Ok(items.remove(0))
    } else {
        Ok(Item::List(items))
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Parser { chars: input.chars().collect(), pos: 0 }
    }

    fn offset(&self) -> usize {
        self.pos
    }

    fn at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn item(&mut self) -> Result<Item, ParseError> {
        self.skip_whitespace();
        match self.peek() {
            Some('[') => self.list(),
            Some(_) => self.bytes(),
            None => Err(ParseError::EmptyInput),
        }
    }

    fn list(&mut self) -> Result<Item, ParseError> {
        let start = self.pos;
        self.bump();
        let mut children = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(']') {
            self.bump();
            return Ok(Item::List(children));
        }
        loop {
            children.push(self.item()?);
            self.skip_whitespace();
            match self.peek() {
                Some(',') => {
                    self.bump();
                    self.skip_whitespace();
                    if self.peek() == Some(']') {
                        self.bump();
                        return Ok(Item::List(children));
                    }
                }
                Some(']') => {
                    self.bump();
                    return Ok(Item::List(children));
                }
                _ => return Err(ParseError::UnclosedList(start)),
            }
        }
    }

    fn bytes(&mut self) -> Result<Item, ParseError> {
        let start = self.pos;
        if self.peek() != Some('0') {
            return Err(ParseError::MissingPrefix(start));
        }
        self.bump();
        if self.peek() != Some('x') {
            return Err(ParseError::MissingPrefix(start));
        }
        self.bump();
        let mut digits = Vec::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_hexdigit() {
                digits.push(c);
                self.bump();
            } else {
                break;
            }
        }
        if digits.len() % 2 != 0 {
            return Err(ParseError::OddHexDigits(start));
        }
        let mut out = Vec::with_capacity(digits.len() / 2);
        for pair in digits.chunks(2) {
            let hi = pair[0].to_digit(16).expect("checked hex digit") as u8;
            let lo = pair[1].to_digit(16).expect("checked hex digit") as u8;
            out.push(hi * 16 + lo);
        }
        Ok(Item::Bytes(out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_low_byte_is_itself() {
        let item = Item::Bytes(vec![0x05]);
        assert_eq!(to_hex(&encode(&item)), "0x05");
    }

    #[test]
    fn top_level_commas_build_a_list() {
        let item = parse("0x01,0x02,0x03").expect("valid input");
        assert_eq!(to_hex(&encode(&item)), "0xc3010203");
    }

    #[test]
    fn odd_hex_digits_are_reported() {
        assert_eq!(parse("0x1"), Err(ParseError::OddHexDigits(0)));
    }
}
