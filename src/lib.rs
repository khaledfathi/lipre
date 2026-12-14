pub mod converter;
pub mod cli {
    use crate::converter::{ConverterType, Permission};
    use clap::{
        ArgAction, Parser,
        builder::{
            StyledStr,
            styling::{Effects, Style},
        },
    };

    /// lipre - Linux Permissions Converter between Text/Octet format.
    #[derive(Parser, Debug)]
    #[command(version , about , long_about=None, disable_version_flag=true, after_help=add_example_section())]
    struct Args {
        #[arg(help = "permissions in 'Text' or 'Octet' format , [check Examples]")]
        permission: String,

        #[arg(short = 'v', long, action = ArgAction::Version  , help="Print version")]
        version: (),
    }

    /// add example section with styling bold and underline
    fn add_example_section() -> StyledStr {
        let header_style = Style::new().effects(Effects::BOLD | Effects::UNDERLINE);

        let mut example_text = StyledStr::new();
        let _ = std::fmt::write(
            &mut example_text,
            format_args!("{header_style}Examples:{header_style:#}"),
        );
        example_text.push_str("\n  lipre 766\n  lipre rwx--x-wx");
        example_text
    }

    pub fn run() -> Result<Permission, String> {
        //add_example_section();
        let args = Args::parse();
        match args.permission.len() {
            3 => Permission::convert(&args.permission, ConverterType::ToText),
            9 => Permission::convert(&args.permission, ConverterType::ToNumber),
            _ => Err("Invalid Argumet , use -h , --help ".to_string()),
        }
    }
}
