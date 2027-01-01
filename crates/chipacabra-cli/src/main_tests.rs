use super::{AuthAction, Cli, Command, ScheduleAction};
use crate::cli::InterchangeFormat;
use clap::Parser;

#[path = "main_tests_open.rs"]
mod open;
#[path = "main_tests_startup.rs"]
mod startup;

#[test]
fn parses_planned_cli_commands() {
    let cli = Cli::try_parse_from([
        "cpc",
        "learn",
        "AmneziaVPN",
        "https://github.com/amnezia-vpn/amnezia-client/",
        "--asset",
        "macos-arm64.dmg",
    ])
    .expect("learn parses");
    match cli.command {
        Some(Command::Learn {
            name, repo, asset, ..
        }) => {
            assert_eq!(name, "AmneziaVPN");
            assert_eq!(
                repo.as_deref(),
                Some("https://github.com/amnezia-vpn/amnezia-client/")
            );
            assert_eq!(asset.as_deref(), Some("macos-arm64.dmg"));
        }
        other => panic!("unexpected command {other:?}"),
    }

    let cli =
        Cli::try_parse_from(["cpc", "auth", "login", "--token-stdin"]).expect("auth login parses");
    assert!(matches!(
        cli.command,
        Some(Command::Auth {
            action: AuthAction::Login { token_stdin: true }
        })
    ));

    let cli = Cli::try_parse_from(["cpc", "orphans", "--json"]).expect("orphans parses");
    assert!(matches!(cli.command, Some(Command::Orphans { json: true })));

    let cli = Cli::try_parse_from(["cpc", "sync", "--id", "abc123"]).expect("sync parses");
    match cli.command {
        Some(Command::Sync { id, .. }) => assert_eq!(id.as_deref(), Some("abc123")),
        other => panic!("unexpected command {other:?}"),
    }

    let cli = Cli::try_parse_from([
        "cpc", "schedule", "enable", "--at", "03:05", "--mode", "auto",
    ])
    .expect("schedule parses");
    assert!(matches!(
        cli.command,
        Some(Command::Schedule {
            action: ScheduleAction::Enable { .. }
        })
    ));
}

#[test]
fn parses_clean_command() {
    let cli = Cli::try_parse_from([
        "cpc",
        "cleanup",
        "--id",
        "a",
        "--id",
        "b",
        "--all",
        "--include-review",
        "--yes",
        "--json",
    ])
    .expect("clean parses");
    match cli.command {
        Some(Command::Clean {
            ids,
            all,
            include_review,
            dry_run,
            yes,
            json,
        }) => {
            assert_eq!(ids, vec!["a", "b"]);
            assert!(all);
            assert!(include_review);
            assert!(!dry_run);
            assert!(yes);
            assert!(json);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn parses_maintenance_command() {
    let cli = Cli::try_parse_from([
        "cpc",
        "maintenance",
        "--provider",
        "brew",
        "--id",
        "brew.cleanup",
        "--dry-run",
    ])
    .expect("maintenance parses");
    match cli.command {
        Some(Command::Maintenance {
            filter,
            ids,
            dry_run,
            yes,
            json,
        }) => {
            assert_eq!(filter.providers, vec!["brew"]);
            assert_eq!(filter.only, Vec::<String>::new());
            assert_eq!(ids, vec!["brew.cleanup"]);
            assert!(dry_run);
            assert!(!yes);
            assert!(!json);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn parses_shared_update_filters() {
    let cli = Cli::try_parse_from([
        "cpc",
        "check",
        "--provider",
        "winget",
        "--only",
        "7zip.7zip",
        "--exclude",
        "winget",
        "--json",
    ])
    .expect("check parses");
    match cli.command {
        Some(Command::Check { filter, json }) => {
            assert_eq!(filter.providers, vec!["winget"]);
            assert_eq!(filter.only, vec!["7zip.7zip"]);
            assert_eq!(filter.exclude, vec!["winget"]);
            assert!(json);
        }
        other => panic!("unexpected command {other:?}"),
    }

    let cli = Cli::try_parse_from([
        "cpc",
        "maintenance",
        "--only",
        "brew.cleanup",
        "--exclude",
        "brew",
        "--dry-run",
    ])
    .expect("maintenance filter parses");
    assert!(matches!(
        cli.command,
        Some(Command::Maintenance { ref filter, .. })
            if filter.only == ["brew.cleanup"] && filter.exclude == ["brew"]
    ));
}

#[test]
fn parses_upgrade_batch_and_prompt_flags() {
    let cli = Cli::try_parse_from([
        "cpc",
        "upgrade",
        "--all",
        "--yes",
        "--stop-on-error",
        "--only",
        "winget",
    ])
    .expect("upgrade flags parse");
    match cli.command {
        Some(Command::Upgrade {
            yes,
            stop_on_error,
            keep_going,
            filter,
            ..
        }) => {
            assert!(yes);
            assert!(stop_on_error);
            assert!(!keep_going);
            assert_eq!(filter.only, vec!["winget"]);
        }
        other => panic!("unexpected command {other:?}"),
    }
    assert!(
        Cli::try_parse_from(["cpc", "upgrade", "--all", "--keep-going", "--stop-on-error"])
            .is_err()
    );
}

#[test]
fn parses_completions_and_man_commands() {
    let cli = Cli::try_parse_from(["cpc", "completions", "bash"]).expect("completions parses");
    assert!(matches!(cli.command, Some(Command::Completions { .. })));
    let cli = Cli::try_parse_from(["cpc", "man"]).expect("man parses");
    assert!(matches!(cli.command, Some(Command::Man)));
    assert!(Cli::try_parse_from(["cpc", "completions", "nushell"]).is_err());
}

#[test]
fn parses_uninstall_doctor_and_quarantine() {
    let cli = Cli::try_parse_from([
        "cpc",
        "uninstall",
        "Krita",
        "--leftover",
        "one",
        "--dry-run",
        "--json",
    ])
    .expect("uninstall parses");
    match cli.command {
        Some(Command::Uninstall {
            target,
            leftovers,
            dry_run,
            yes,
            json,
        }) => {
            assert_eq!(target, "Krita");
            assert_eq!(leftovers, vec!["one"]);
            assert!(dry_run);
            assert!(!yes);
            assert!(json);
        }
        other => panic!("unexpected command {other:?}"),
    }

    let cli = Cli::try_parse_from(["cpc", "doctor", "--fix", "--json"]).expect("doctor fix parses");
    assert!(matches!(
        cli.command,
        Some(Command::Doctor {
            fix: true,
            json: true
        })
    ));
    let cli = Cli::try_parse_from(["cpc", "quarantine", "--json"]).expect("quarantine parses");
    assert!(matches!(
        cli.command,
        Some(Command::Quarantine { json: true })
    ));
}

#[test]
fn parses_storage_command() {
    let cli = Cli::try_parse_from([
        "cpc", "storage", "--path", "/tmp", "--limit", "5", "--files", "100", "--json",
    ])
    .expect("storage parses");
    match cli.command {
        Some(Command::Storage {
            path,
            limit,
            files,
            json,
        }) => {
            assert_eq!(path.as_deref(), Some(std::path::Path::new("/tmp")));
            assert_eq!(limit, 5);
            assert_eq!(files, Some(100));
            assert!(json);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn parses_export_and_import_commands() {
    let cli = Cli::try_parse_from([
        "cpc", "export", "--format", "brewfile", "--output", "Brewfile",
    ])
    .expect("export parses");
    match cli.command {
        Some(Command::Export { format, output }) => {
            assert_eq!(format, InterchangeFormat::Brewfile);
            assert_eq!(output.as_deref(), Some(std::path::Path::new("Brewfile")));
        }
        other => panic!("unexpected command {other:?}"),
    }
    let cli = Cli::try_parse_from(["cpc", "export"]).expect("export defaults to json");
    assert!(matches!(
        cli.command,
        Some(Command::Export {
            format: InterchangeFormat::Json,
            output: None
        })
    ));
    let cli = Cli::try_parse_from([
        "cpc",
        "import",
        "--format",
        "json",
        "backup.json",
        "--dry-run",
        "--yes",
        "--json",
    ])
    .expect("import parses");
    match cli.command {
        Some(Command::Import {
            format,
            file,
            dry_run,
            yes,
            json,
        }) => {
            assert_eq!(format, InterchangeFormat::Json);
            assert_eq!(file, "backup.json");
            assert!(dry_run);
            assert!(yes);
            assert!(json);
        }
        other => panic!("unexpected command {other:?}"),
    }
    assert!(Cli::try_parse_from(["cpc", "import", "backup.json"]).is_err());
    assert!(Cli::try_parse_from(["cpc", "import", "--format", "yaml", "backup.yaml"]).is_err());
}

#[test]
fn parses_auto_unattended_flags() {
    let cli = Cli::try_parse_from([
        "cpc",
        "auto",
        "--mode",
        "auto",
        "--dry-run",
        "--silent",
        "--log",
        "auto.log",
        "--include-list",
        "included.txt",
        "--exclude-list",
        "excluded.txt",
    ])
    .expect("auto flags parse");
    match cli.command {
        Some(Command::Auto {
            mode,
            dry_run,
            silent,
            log,
            include_list,
            exclude_list,
        }) => {
            assert_eq!(mode, "auto");
            assert!(dry_run);
            assert!(silent);
            assert_eq!(log.as_deref(), Some(std::path::Path::new("auto.log")));
            assert_eq!(
                include_list.as_deref(),
                Some(std::path::Path::new("included.txt"))
            );
            assert_eq!(
                exclude_list.as_deref(),
                Some(std::path::Path::new("excluded.txt"))
            );
        }
        other => panic!("unexpected command {other:?}"),
    }
    let cli = Cli::try_parse_from(["cpc", "auto"]).expect("auto defaults parse");
    assert!(matches!(
        cli.command,
        Some(Command::Auto {
            mode,
            dry_run: false,
            silent: false,
            log: None,
            include_list: None,
            exclude_list: None,
        }) if mode == "notify"
    ));
}

#[test]
fn parses_upgrade_dry_run_command() {
    let cli = Cli::try_parse_from(["cpc", "upgrade", "--all", "--dry-run", "--json"])
        .expect("upgrade dry-run parses");
    match cli.command {
        Some(Command::Upgrade {
            id,
            all,
            auto,
            dry_run,
            json,
            close_blockers,
            ..
        }) => {
            assert!(id.is_none());
            assert!(all);
            assert!(!auto);
            assert!(dry_run);
            assert!(json);
            assert!(!close_blockers);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn parses_skip_until_dates_and_relative_durations() {
    let cli = Cli::try_parse_from(["cpc", "skip", "KDE.Krita", "--until", "2026-01-15"])
        .expect("skip until date parses");
    match cli.command {
        Some(Command::Skip {
            package,
            until,
            days,
        }) => {
            assert_eq!(package, "KDE.Krita");
            assert_eq!(until.as_deref(), Some("2026-01-15"));
            assert_eq!(days, None);
        }
        other => panic!("unexpected command {other:?}"),
    }
    let cli = Cli::try_parse_from(["cpc", "skip", "KDE.Krita", "--days", "14"])
        .expect("skip days parses");
    assert!(matches!(
        cli.command,
        Some(Command::Skip {
            until: None,
            days: Some(14),
            ..
        })
    ));
    assert!(
        Cli::try_parse_from(["cpc", "skip", "KDE.Krita", "--until", "7d", "--days", "7"]).is_err()
    );

    let today = chipacabra_core::policy::parse_date_days("2026-01-10").expect("date");
    assert_eq!(
        crate::commands::parse_skip_until("2026-02-01", today).expect("date"),
        "2026-02-01"
    );
    assert_eq!(
        crate::commands::parse_skip_until("7d", today).expect("days"),
        "2026-01-17"
    );
    assert_eq!(
        crate::commands::parse_skip_until("2w", today).expect("weeks"),
        "2026-01-24"
    );
    assert!(crate::commands::parse_skip_until("tomorrow", today).is_err());
    assert!(crate::commands::parse_skip_until("0d", today).is_err());
    assert!(crate::commands::parse_skip_until("2026-02-30", today).is_err());
}

#[test]
fn parses_upgrade_aur_flags() {
    let cli = Cli::try_parse_from([
        "cpc",
        "upgrade",
        "--aur-all",
        "--aur-helper",
        "paru",
        "--dry-run",
    ])
    .expect("aur flags parse");
    match cli.command {
        Some(Command::Upgrade {
            aur_all,
            aur_helper,
            dry_run,
            ..
        }) => {
            assert!(aur_all);
            assert_eq!(aur_helper.as_deref(), Some("paru"));
            assert!(dry_run);
        }
        other => panic!("unexpected command {other:?}"),
    }
}
