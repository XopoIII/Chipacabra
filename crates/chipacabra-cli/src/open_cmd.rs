//! `cpc open` deep-link helper for automation recipes.

use anyhow::{Result, anyhow, bail};
use chipacabra_core::deep_link::DeepLink;

/// Options for `cpc open`.
pub(crate) struct OpenOptions {
    /// Open a check deep link.
    pub(crate) check: bool,
    /// Update package id to focus.
    pub(crate) package: Option<String>,
    /// Provider of the update package id.
    pub(crate) provider: Option<String>,
    /// Print the URL instead of launching the desktop app.
    pub(crate) print: bool,
    /// Print a versioned JSON envelope instead of launching the desktop app.
    pub(crate) json: bool,
}

/// Builds the deep link, prints it or opens it through the OS URL handler.
pub(crate) fn run(options: OpenOptions) -> Result<()> {
    let link = build_link(&options)?;
    let url = link.to_url();
    if options.json {
        crate::json_output::print_json("open", &json_data(&link, &url))?;
        return Ok(());
    }
    if options.print {
        println!("{url}");
        return Ok(());
    }
    launch_url(&url)?;
    println!("{url}");
    Ok(())
}

/// Validates CLI arguments and constructs the requested deep link.
fn build_link(options: &OpenOptions) -> Result<DeepLink> {
    if options.check {
        return Ok(DeepLink::Check);
    }
    let Some(package) = options.package.as_deref() else {
        bail!("pass --check or --package <id> --provider <provider>");
    };
    let Some(provider) = options.provider.as_deref() else {
        bail!("--package requires --provider");
    };
    DeepLink::update(provider, package)
        .ok_or_else(|| anyhow!("invalid provider or package id for a Chipacabra deep link"))
}

/// JSON payload for `cpc open --json`.
fn json_data(link: &DeepLink, url: &str) -> serde_json::Value {
    match link {
        DeepLink::Check => serde_json::json!({
            "url": url,
            "action": "check",
        }),
        DeepLink::Update { provider, package } => serde_json::json!({
            "url": url,
            "action": "update",
            "provider": provider,
            "package": package,
        }),
    }
}

/// Opens a deep link through the platform URL handler.
fn launch_url(url: &str) -> Result<()> {
    let (program, args) = opener_command(url);
    std::process::Command::new(program)
        .args(&args)
        .spawn()
        .map(|_| ())
        .map_err(|error| anyhow!("cannot open {url}: {error}"))
}

/// Platform command used to hand a deep link URL to the registered handler.
fn opener_command(url: &str) -> (&'static str, Vec<String>) {
    if cfg!(windows) {
        (
            "cmd",
            vec![
                "/C".to_owned(),
                "start".to_owned(),
                String::new(),
                url.to_owned(),
            ],
        )
    } else if cfg!(target_os = "macos") {
        ("open", vec![url.to_owned()])
    } else {
        ("xdg-open", vec![url.to_owned()])
    }
}

#[cfg(test)]
mod tests {
    use super::{OpenOptions, build_link, json_data, opener_command};
    use chipacabra_core::deep_link::DeepLink;

    fn options(check: bool, package: Option<&str>, provider: Option<&str>) -> OpenOptions {
        OpenOptions {
            check,
            package: package.map(str::to_owned),
            provider: provider.map(str::to_owned),
            print: true,
            json: false,
        }
    }

    #[test]
    fn builds_validated_check_and_update_links() {
        assert_eq!(
            build_link(&options(true, None, None)).expect("check link"),
            DeepLink::Check
        );
        let update = build_link(&options(false, Some("Discord.Discord"), Some("WINGET")))
            .expect("update link");
        assert_eq!(
            update.to_url(),
            "chipacabra://update/winget/Discord.Discord"
        );
        assert!(build_link(&options(false, None, None)).is_err());
        assert!(build_link(&options(false, Some("Discord.Discord"), None)).is_err());
        assert!(build_link(&options(false, Some("bad package"), Some("winget"))).is_err());
        assert!(build_link(&options(false, Some("pkg"), Some("bad provider"))).is_err());
    }

    #[test]
    fn builds_json_payload_for_both_actions() {
        let check = DeepLink::Check;
        assert_eq!(
            json_data(&check, "chipacabra://check"),
            serde_json::json!({"url": "chipacabra://check", "action": "check"})
        );
        let update = DeepLink::update("winget", "Discord.Discord").expect("link");
        assert_eq!(
            json_data(&update, &update.to_url()),
            serde_json::json!({
                "url": "chipacabra://update/winget/Discord.Discord",
                "action": "update",
                "provider": "winget",
                "package": "Discord.Discord"
            })
        );
    }

    #[test]
    fn selects_the_platform_url_opener() {
        let url = "chipacabra://check";
        let (program, args) = opener_command(url);
        if cfg!(windows) {
            assert_eq!(program, "cmd");
            assert_eq!(args, ["/C", "start", "", url]);
        } else if cfg!(target_os = "macos") {
            assert_eq!(program, "open");
            assert_eq!(args, [url]);
        } else {
            assert_eq!(program, "xdg-open");
            assert_eq!(args, [url]);
        }
    }
}
