use super::{
    apple_script_escape, clean_osascript_error, clean_pty_output, has_touch_id_line,
    is_osascript_cancelled, run_sudo_pty, shell_quote, touch_id_terminal_command,
};
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn stops_when_sudo_falls_back_to_a_password_prompt() {
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "printf CHIPACABRA_PASSWORD:; exec /bin/sleep 5"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (output, prompted) =
        run_sudo_pty(command, Duration::from_secs(2)).expect("pty runner completes");
    assert!(prompted);
    assert!(!output.status.success());
}

#[test]
fn cleans_terminal_control_characters() {
    assert_eq!(
        clean_pty_output(b"^\x04\x08\x08failed\r\nline\rnext\x1b[0m"),
        b"^failed\nline\nnext[0m"
    );
}

#[test]
fn cleans_osascript_error_wrapper() {
    assert_eq!(
        clean_osascript_error(
            "0:550: execution error: cat: /etc/pam.d/sudo_local: Permission denied (1)\n"
        ),
        "cat: /etc/pam.d/sudo_local: Permission denied"
    );
    let localized = "\u{041e}\u{0442}\u{043c}\u{0435}\u{043d}\u{0435}\u{043d}\u{043e} \u{043f}\u{043e}\u{043b}\u{044c}\u{0437}\u{043e}\u{0432}\u{0430}\u{0442}\u{0435}\u{043b}\u{0435}\u{043c}.";
    assert_eq!(
        clean_osascript_error(&format!("0:270: execution error: {localized} (-128)\n")),
        localized
    );
    assert_eq!(clean_osascript_error("plain failure"), "plain failure");
}

#[test]
fn detects_osascript_cancellation() {
    let localized = "\u{041e}\u{0442}\u{043c}\u{0435}\u{043d}\u{0435}\u{043d}\u{043e} \u{043f}\u{043e}\u{043b}\u{044c}\u{0437}\u{043e}\u{0432}\u{0430}\u{0442}\u{0435}\u{043b}\u{0435}\u{043c}.";
    assert!(is_osascript_cancelled(&format!(
        "0:270: execution error: {localized} (-128)\n"
    )));
    assert!(is_osascript_cancelled(
        "0:85: execution error: User canceled. (-128)"
    ));
    assert!(!is_osascript_cancelled(
        "0:154: execution error: rm: Operation not permitted (1)"
    ));
}

#[test]
fn terminal_command_targets_sudo_local() {
    let cmd = touch_id_terminal_command();
    assert!(cmd.contains("/etc/pam.d/sudo_local"));
    assert!(cmd.contains("pam_tid.so"));
}

#[test]
fn detects_active_touch_id_pam_line() {
    assert!(has_touch_id_line(
        "# comment\n# auth sufficient pam_tid.so\nauth sufficient pam_tid.so\n"
    ));
    assert!(!has_touch_id_line(
        "#auth sufficient pam_tid.so\naccount required pam_opendirectory.so\n"
    ));
}

#[test]
fn quotes_shell_arguments_with_spaces_and_quotes() {
    assert_eq!(
        shell_quote("/Applications/My App.app"),
        "'/Applications/My App.app'"
    );
    assert_eq!(shell_quote("it's"), "'it'\\''s'");
}

#[test]
fn escapes_applescript_string_literals() {
    assert_eq!(
        apple_script_escape(r#"/bin/sh "/tmp/a b" 'x'"#),
        r#"/bin/sh \"/tmp/a b\" 'x'"#
    );
    assert_eq!(apple_script_escape("a\\b\nc"), "a\\\\b\\nc");
}
