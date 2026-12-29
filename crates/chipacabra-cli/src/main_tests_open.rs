use crate::{Cli, Command};
use clap::Parser;

#[test]
fn parses_open_deep_link_command() {
    let cli = Cli::try_parse_from(["cpc", "open", "--check", "--print"]).expect("open check");
    match cli.command {
        Some(Command::Open {
            check,
            package,
            provider,
            print,
            json,
        }) => {
            assert!(check);
            assert_eq!(package, None);
            assert_eq!(provider, None);
            assert!(print);
            assert!(!json);
        }
        other => panic!("unexpected command {other:?}"),
    }
    let cli = Cli::try_parse_from([
        "cpc",
        "open",
        "--package",
        "Discord.Discord",
        "--provider",
        "winget",
        "--json",
    ])
    .expect("open update");
    assert!(matches!(
        cli.command,
        Some(Command::Open {
            check: false,
            package: Some(ref package),
            provider: Some(ref provider),
            json: true,
            ..
        }) if package == "Discord.Discord" && provider == "winget"
    ));
    assert!(Cli::try_parse_from(["cpc", "open", "--check", "--package", "x"]).is_err());
    assert!(Cli::try_parse_from(["cpc", "open", "--provider", "winget"]).is_err());
}
