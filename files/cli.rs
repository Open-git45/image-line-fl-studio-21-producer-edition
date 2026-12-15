//! Minimal command-line interface for the Image Line Fl Studio 21 Producer Edition helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Image Line Fl Studio 21 Producer Edition v1.9.0 - Windows helper\n\
     \n\
     USAGE:\n\
         image-line-fl-studio-21-producer-edition-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Image Line Fl Studio 21 Producer Edition\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Image Line Fl Studio 21 Producer Edition and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
