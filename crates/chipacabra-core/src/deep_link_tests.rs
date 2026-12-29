use super::{DeepLink, format_deep_link, parse_deep_link};

#[test]
fn parses_check_links_and_ignores_query_and_fragment() {
    assert_eq!(parse_deep_link("chipacabra://check"), Some(DeepLink::Check));
    assert_eq!(
        parse_deep_link("  CHIPACABRA://Check/?from=menu#top  "),
        Some(DeepLink::Check)
    );
    assert_eq!(
        parse_deep_link("chipacabra:///check/"),
        Some(DeepLink::Check)
    );
    assert_eq!(parse_deep_link("chipacabra://check/extra"), None);
    assert_eq!(parse_deep_link("https://example.com/check"), None);
    assert_eq!(parse_deep_link("chipacabra://"), None);
    assert_eq!(parse_deep_link("chipacabra://other"), None);
    assert_eq!(parse_deep_link("not a url"), None);
}

#[test]
fn parses_and_formats_update_links() {
    let link = parse_deep_link("chipacabra://update/winget/Discord.Discord").expect("update link");
    assert_eq!(
        link,
        DeepLink::Update {
            provider: "winget".to_owned(),
            package: "Discord.Discord".to_owned(),
        }
    );
    assert_eq!(link.to_url(), "chipacabra://update/winget/Discord.Discord");
    assert_eq!(format_deep_link(&link), link.to_url());

    let repo = parse_deep_link("chipacabra://update/GitHub/owner/repo/").expect("repo link");
    assert_eq!(
        repo,
        DeepLink::Update {
            provider: "github".to_owned(),
            package: "owner/repo".to_owned(),
        }
    );
    assert_eq!(repo.to_url(), "chipacabra://update/github/owner/repo");

    let scoped = DeepLink::update("NPM", "@scope/pkg").expect("scoped package");
    assert_eq!(scoped.to_url(), "chipacabra://update/npm/@scope/pkg");
    assert_eq!(parse_deep_link(&scoped.to_url()), Some(scoped));

    let encoded = DeepLink::update("brew", "pkg?name").expect("encoded package");
    assert_eq!(encoded.to_url(), "chipacabra://update/brew/pkg%3Fname");
    assert_eq!(parse_deep_link(&encoded.to_url()), Some(encoded));

    let percent = parse_deep_link("chipacabra://update/cargo/crate%2Btool").expect("percent");
    assert_eq!(
        percent,
        DeepLink::Update {
            provider: "cargo".to_owned(),
            package: "crate+tool".to_owned(),
        }
    );
}

#[test]
fn rejects_malformed_update_links_and_invalid_constructors() {
    assert_eq!(parse_deep_link("chipacabra://update/winget"), None);
    assert_eq!(parse_deep_link("chipacabra://update/winget/"), None);
    assert_eq!(parse_deep_link("chipacabra://update//package"), None);
    assert_eq!(
        parse_deep_link("chipacabra://update/bad provider/pkg"),
        None
    );
    assert_eq!(parse_deep_link("chipacabra://update/winget/bad%2"), None);
    assert_eq!(parse_deep_link("chipacabra://update/winget/bad%ZZ"), None);
    assert_eq!(parse_deep_link("chipacabra://update/winget/bad%FF"), None);
    assert_eq!(
        parse_deep_link("chipacabra://update/winget/has%20space"),
        None
    );
    assert_eq!(DeepLink::update("", "pkg"), None);
    assert_eq!(DeepLink::update("winget", "  "), None);
    assert_eq!(DeepLink::update("bad/provider", "pkg"), None);
    assert_eq!(DeepLink::update("winget", "line\nbreak"), None);
    assert_eq!(DeepLink::update(&"a".repeat(65), "pkg"), None);
    assert_eq!(DeepLink::update("winget", &"p".repeat(513)), None);
}

#[test]
fn serializes_action_tag_for_gui_events() {
    let check = serde_json::to_value(DeepLink::Check).expect("serializes");
    assert_eq!(check, serde_json::json!({"action": "check"}));
    let update = DeepLink::update("winget", "Discord.Discord").expect("valid");
    let value = serde_json::to_value(&update).expect("serializes");
    assert_eq!(
        value,
        serde_json::json!({
            "action": "update",
            "provider": "winget",
            "package": "Discord.Discord"
        })
    );
    assert_eq!(
        update.to_string(),
        "chipacabra://update/winget/Discord.Discord"
    );
}
