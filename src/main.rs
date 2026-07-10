use std::process::ExitCode;

use rlp_core::{encode, parse, to_hex};

const USAGE: &str = "\
usage: rlpenc [--no-prefix] <items>

Items are comma separated 0x byte strings and square bracketed lists.
Top level commas build a single list.

examples:
  rlpenc 0x01,0x02,0x03
  rlpenc \"[[0x63,0x61,0x74],[0x64,0x6f,0x67]]\"

options:
  --no-prefix   print hex without the 0x prefix
  -h, --help    print this message";

fn main() -> ExitCode {
    let mut no_prefix = false;
    let mut input: Option<String> = None;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{}", USAGE);
                return ExitCode::SUCCESS;
            }
            "--no-prefix" => no_prefix = true,
            value if value.starts_with('-') => {
                eprintln!("unknown option: {}\n\n{}", value, USAGE);
                return ExitCode::from(2);
            }
            value => {
                if input.is_some() {
                    eprintln!("only one item expression is accepted\n\n{}", USAGE);
                    return ExitCode::from(2);
                }
                input = Some(value.to_string());
            }
        }
    }

    let Some(input) = input else {
        eprintln!("missing item expression\n\n{}", USAGE);
        return ExitCode::from(2);
    };

    match parse(&input) {
        Ok(item) => {
            let hex = to_hex(&encode(&item));
            if no_prefix {
                println!("{}", &hex[2..]);
            } else {
                println!("{}", hex);
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("parse error: {}", err);
            ExitCode::from(1)
        }
    }
}
