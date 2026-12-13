use std::process::exit;

use crate::calc::{ConverterType, PermissionFormat};

pub static EXIT_SUCCESS_CODE: i32 = 0;
pub static EXIT_FAIL_CODE: i32 = 1;

pub fn show_help_menu() -> String {
    format!(
        r#"lipre{version} - linux permissions conversion 

convert from 'letter format' to number and vice versa 

USAGE : 
    {name} <VALUE> 

OPTIONS : 
    -h , --help     Show this help menu 
    -v , --version  Show version

EXMAPLE : 
    {name} rwxrwx---
    {name}  770 
"#,
        version = env!("CARGO_PKG_NAME"),
        name = env!("CARGO_PKG_NAME")
    )
}

pub fn show_version() -> String {
    format!(
        "{} - version {} ",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    )
    .to_string()
}

fn validate_args_count(args: &Vec<String>) -> bool {
    if args.len() < 2 || args.len() > 2 {
        false
    } else {
        true
    }
}

fn parse_args(args: &Vec<String>) -> Result<&String, String> {
    if !validate_args_count(&args) {
        Err("invalid argument , use -h or --help".to_string())
    } else {
        Ok(&args[1])
    }
}

pub fn run(args: &Vec<String>) -> Result<PermissionFormat, String> {
    let arg = parse_args(args)?;
    if arg == "-h" || arg == "--help" {
        println!("{}", show_help_menu());
        exit(EXIT_SUCCESS_CODE);
    } else if arg == "-v" || arg == "--version" {
        println!("{}", show_version());
        exit(EXIT_SUCCESS_CODE);
    }
    match arg.len() {
        3 => PermissionFormat::convert(&arg, ConverterType::ToText),
        9 => PermissionFormat::convert(&arg, ConverterType::ToNumber),
        _ => Err(
            "Fail to convert , number or text permission is not matched to linux rules".to_string(),
        ),
    }
}
