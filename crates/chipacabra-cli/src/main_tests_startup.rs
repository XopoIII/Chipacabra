use super::{Cli, Command};
use clap::Parser;

#[test]
fn parses_startup_commands_and_actions() {
    let cli = Cli::try_parse_from(["cpc", "startup", "--advanced", "--detailed", "--json"])
        .expect("startup parses");
    assert!(matches!(
        cli.command,
        Some(Command::Startup {
            action: None,
            advanced: true,
            detailed: true,
            json: true
        })
    ));

    let cli = Cli::try_parse_from([
        "cpc",
        "startup",
        "delete",
        "entry-id",
        "--clean-related",
        "--json",
    ])
    .expect("startup delete parses");
    assert!(matches!(
        cli.command,
        Some(Command::Startup {
            action: Some(crate::cli::StartupSubcommand::Delete {
                id,
                clean_related: true
            }),
            json: true,
            ..
        }) if id == "entry-id"
    ));
}
