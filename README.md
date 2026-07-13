# rlpenc-cli

Written while working through the RLP spec. The binary takes byte strings
and nested lists from the command line, encodes them with Recursive Length
Prefix, and prints the hex result. Rust std only, no dependencies.

## What it does

- reads `0x` byte strings such as `0x0400` or `0x646f67`
- square brackets build nested lists: `[0x01,[0x02,0x03]]`
- top level commas build one list, so `0x01,0x02,0x03` is a three item list
- a single byte below `0x80` encodes as itself
- strings and lists up to 55 bytes use one prefix byte
- longer payloads use `0xb7` or `0xf7` plus the length of the length
- `--no-prefix` prints the hex without the leading `0x`
- `-h` and `--help` print usage

## Edge cases worth knowing

- `0x` is the empty byte string and encodes to `0x80`
- `[]` is the empty list and encodes to `0xc0`
- odd digit counts are rejected, so `0x1` is an error rather than `0x01`
- a list that is never closed stops parsing with an error
- exit code 1 means a parse error, exit code 2 means bad usage

## Usage

```console
$ rlpenc 0x01,0x02,0x03
0xc3010203

$ rlpenc "[[0x63,0x61,0x74],[0x64,0x6f,0x67]]"
0xc88363617483646f67

$ rlpenc --no-prefix 0x646f67
83646f67
```

## Tests

```console
$ cargo test
```

The integration tests in `tests/encode.rs` follow the examples from the
Ethereum wiki, including the nested list case and a 56 byte string that
needs a two byte length prefix.

## Limits

- byte strings and lists only, no integers or typed structs
- everything is built in memory, there is no streaming encoder
- input comes from one argument, stdin is not read

Source: https://github.com/enmenwas8/rlpenc-cli
