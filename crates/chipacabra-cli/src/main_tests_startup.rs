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
            id: None,
            advanced: true,
            detailed: true,
            json: true,
            ..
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
            action: Some(ref action),
            id: Some(ref id),
            clean_related: true,
            json: true,
            ..
        }) if action == "delete" && id == "entry-id"
    ));

    let cli = Cli::try_parse_from(["cpc", "startup", "disable", "entry-id"])
        .expect("startup disable parses");
    assert!(matches!(
        cli.command,
        Some(Command::Startup {
            action: Some(ref action),
            id: Some(ref id),
            ..
        }) if action == "disable" && id == "entry-id"
    ));
}
