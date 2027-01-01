use std::collections::BTreeMap;
use std::path::Path;

use super::{
    LiveJob, parse_launchctl_list, parse_launchd_plist, parse_print_disabled,
    parse_system_extensions,
};
use crate::autostart::parse_crontab;
use crate::autostart::{StartupScope, StartupSource, StartupState, StartupTrigger};

#[test]
fn parses_launchd_plist_triggers_and_state() {
    let plist = br#"<?xml version="1.0" encoding="UTF-8"?>
        <plist version="1.0"><dict>
          <key>Label</key><string>com.example.agent</string>
          <key>ProgramArguments</key><array>
            <string>/Applications/Example.app/Contents/MacOS/run</string>
            <string>--watch</string>
          </array>
          <key>RunAtLoad</key><true/>
          <key>KeepAlive</key><true/>
          <key>Disabled</key><false/>
        </dict></plist>"#;
    let mut disabled = BTreeMap::new();
    disabled.insert("com.example.agent".to_owned(), true);
    let mut live = BTreeMap::new();
    live.insert(
        "com.example.agent".to_owned(),
        LiveJob {
            pid: Some(123),
            last_exit: Some(0),
        },
    );
    let entry = parse_launchd_plist(
        plist,
        Path::new("/Users/me/Library/LaunchAgents/com.example.agent.plist"),
        StartupScope::User,
        false,
        false,
        Some(&disabled),
        &live,
    )
    .expect("plist parses");
    assert_eq!(entry.name, "com.example.agent");
    assert_eq!(entry.source, StartupSource::LaunchAgent);
    assert_eq!(entry.trigger, StartupTrigger::Login);
    assert_eq!(entry.state, StartupState::Disabled);
    assert_eq!(
        entry.command,
        "/Applications/Example.app/Contents/MacOS/run --watch"
    );
    assert_eq!(entry.live.as_deref(), Some("running (PID 123)"));
}

#[test]
fn reads_launchctl_disabled_and_live_rows() {
    let mut disabled = BTreeMap::new();
    parse_print_disabled(
        "disabled services = {\n\t\"com.example.agent\" => true\n\t\"com.other\" => false\n\t\"com.third\" => disabled\n\t\"com.fourth\" => enabled\n}\n",
        &mut disabled,
    );
    assert_eq!(disabled.get("com.example.agent"), Some(&true));
    assert_eq!(disabled.get("com.other"), Some(&false));
    assert_eq!(disabled.get("com.third"), Some(&true));
    assert_eq!(disabled.get("com.fourth"), Some(&false));

    let mut live = BTreeMap::new();
    parse_launchctl_list("812\t0\tcom.example.agent\n-\t78\tcom.other\n", &mut live);
    assert_eq!(live["com.example.agent"].pid, Some(812));
    assert_eq!(live["com.other"].pid, None);
    assert_eq!(live["com.other"].last_exit, Some(78));
}

#[test]
fn parses_system_extensions() {
    let text = "\
1 extension(s)
--- com.apple.system_extension.network_extension
enabled\tactive\tteamID\tbundleID (version)\tname\t[state]
*\t*\tABCDEFGHIJ\tcom.example.filter (1.2)\tExample Filter\t[activated enabled]
";
    let entries = parse_system_extensions(text);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "Example Filter");
    assert_eq!(entries[0].state, StartupState::Enabled);
}

#[test]
fn parses_cron_reboot_lines() {
    let entries = parse_crontab(
        "# comment\n@reboot /usr/local/bin/start.sh --now\n0 3 * * * /bin/backup\n",
        "/etc/crontab",
        StartupScope::Machine,
    );
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].program.as_deref(),
        Some("/usr/local/bin/start.sh")
    );
    assert_eq!(entries[0].trigger, StartupTrigger::Boot);
}
