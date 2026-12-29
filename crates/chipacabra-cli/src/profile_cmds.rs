//! Profile sync and GitHub rule learning commands.

use std::path::Path;

use anyhow::{Result, anyhow, bail};
use chipacabra_core::config::Profile;
use chipacabra_core::ops;

/// Pulls a configured Gist before a check, reporting non-fatal sync errors.
pub(crate) fn auto_sync(profile_path: &Path) {
    if let Some(error) = chipacabra_app::profile::auto_sync(profile_path) {
        eprintln!("warning: profile sync failed: {error}");
    }
}

/// Merges the local profile with a shared folder or private GitHub Gist.
pub(crate) fn sync_profile(
    profile_path: &Path,
    remote: Option<std::path::PathBuf>,
    gist: bool,
    id: Option<String>,
) -> Result<()> {
    if let Some(remote) =
        remote.or_else(|| std::env::var_os("CHIPACABRA_SYNC_PATH").map(std::path::PathBuf::from))
    {
        let report = chipacabra_app::settings::sync_folder(profile_path, &remote)
            .map_err(|error| anyhow!(error.to_string()))?;
        println!(
            "synced {} ({} added, {} updated, {} removed, {} rules){}",
            remote.display(),
            report.added,
            report.updated,
            report.removed,
            report.rules,
            if report.remote_created {
                " [created shared profile]"
            } else {
                ""
            }
        );
        return Ok(());
    }
    let configured = chipacabra_app::settings::sync_info().gist_id;
    if !gist && id.is_none() && configured.is_none() {
        bail!("pass --remote <path>, --gist, or --id <gist-id> (or set CHIPACABRA_SYNC_PATH)");
    }
    let report = chipacabra_app::settings::sync_gist(profile_path, id.as_deref())
        .map_err(|error| anyhow!(error.to_string()))?;
    println!(
        "synced Gist {} ({} added, {} updated, {} removed, {} rules){}",
        report.gist_id,
        report.added,
        report.updated,
        report.removed,
        report.rules,
        if report.created { " [created]" } else { "" }
    );
    Ok(())
}

/// Remembers an application-to-repository mapping in the profile.
pub(crate) fn learn(
    profile_path: &Path,
    name: String,
    repo: Option<String>,
    asset: Option<String>,
    silent_args: Option<String>,
) -> Result<()> {
    learn_with_sync(profile_path, name, repo, asset, silent_args, true)
}

/// Implements [`learn`] with optional Gist push for tests.
fn learn_with_sync(
    profile_path: &Path,
    name: String,
    repo: Option<String>,
    asset: Option<String>,
    silent_args: Option<String>,
    sync_profile: bool,
) -> Result<()> {
    let merged = Profile::load_or_default_merged(profile_path)?;
    let mut profile = Profile::load_or_default(profile_path)?;
    let apps = chipacabra_core::scan::installed_apps();
    match ops::learn_github_with_network(
        &mut profile,
        &merged.network,
        &apps,
        &name,
        repo.as_deref(),
        asset.as_deref(),
        silent_args.as_deref(),
    ) {
        Ok(result) => {
            profile.save(profile_path)?;
            if sync_profile {
                auto_sync(profile_path);
            }
            if result.from_metadata {
                println!("found {} from the app's update metadata", result.repo);
            } else if result.matched {
                println!("matched {} -> {}", name, result.repo);
            }
            println!("learned: {name} -> github {}", result.repo);
            Ok(())
        }
        Err(ops::LearnError::Ambiguous(matches)) => {
            println!("ambiguous match for \"{name}\"; pass a GitHub URL or owner/repo explicitly:");
            for (index, matched) in matches.iter().take(5).enumerate() {
                let candidate = &matched.candidate;
                println!(
                    "  {}. {:>3}  {}  ★ {}  {}",
                    index + 1,
                    matched.score,
                    candidate.full_name,
                    candidate.stars,
                    candidate.language.as_deref().unwrap_or("unknown")
                );
                if let Some(description) = &candidate.description {
                    println!("       {description}");
                }
                if let Some(pushed) = &candidate.pushed_at {
                    println!("       updated {pushed}");
                }
            }
            bail!("cannot pick a repository for \"{name}\" automatically")
        }
        Err(ops::LearnError::NoMatch) => {
            bail!(
                "no GitHub repository looks like \"{name}\"; pass https://github.com/owner/repo or owner/repo"
            )
        }
        Err(ops::LearnError::Provider(error)) => Err(error.into()),
        Err(ops::LearnError::InvalidRepo(raw)) => {
            bail!("invalid GitHub repository {raw:?}; use owner/repo or a GitHub URL")
        }
    }
}

/// Removes a learned host rule for `name` and `provider` from the main profile.
pub(crate) fn unlearn(profile_path: &Path, name: String, provider: &str) -> Result<()> {
    unlearn_with_sync(profile_path, &name, provider, true)
}

/// Implements [`unlearn`] with optional Gist push for tests.
fn unlearn_with_sync(
    profile_path: &Path,
    name: &str,
    provider: &str,
    sync_profile: bool,
) -> Result<()> {
    if !matches!(provider, "github" | "winget" | "msstore") {
        bail!("unsupported provider {provider:?}; use github, winget or msstore");
    }
    let mut profile = Profile::load_or_default(profile_path)?;
    if !profile.remove_rule(name, provider) {
        bail!("no {provider} rule for {name:?}");
    }
    profile.save(profile_path)?;
    if sync_profile {
        auto_sync(profile_path);
    }
    println!("removed: {name} -> {provider}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{learn_with_sync, unlearn_with_sync};
    use chipacabra_core::config::Profile;

    #[test]
    fn learn_accepts_urls_and_stores_assets_for_the_current_platform() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "chipacabra-cli-learn-{}-{stamp}.toml",
            std::process::id()
        ));
        learn_with_sync(
            &path,
            "AmneziaVPN".to_owned(),
            Some("https://github.com/amnezia-vpn/amnezia-client/".to_owned()),
            Some("macos-arm64.dmg".to_owned()),
            None,
            false,
        )
        .expect("learns");
        let profile = Profile::load(&path).expect("profile loads");
        assert_eq!(profile.apps.len(), 1);
        assert_eq!(profile.apps[0].id, "amnezia-vpn/amnezia-client");
        assert_eq!(profile.apps[0].asset, None);
        assert_eq!(
            profile.apps[0]
                .assets
                .get(&chipacabra_core::config::platform_key())
                .map(String::as_str),
            Some("macos-arm64.dmg")
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn learn_saves_main_profile_without_copying_dropin_rules() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "chipacabra-cli-learn-dropin-{}-{stamp}",
            std::process::id()
        ));
        let path = dir.join("apps.toml");
        let dropin = dir.join("apps.d").join("10-extra.toml");
        std::fs::create_dir_all(dropin.parent().expect("dropin parent")).expect("dir");
        std::fs::write(
            &path,
            "[network]\ngithub_api = \"https://github.example.com/api/v3\"\n",
        )
        .expect("main writes");
        std::fs::write(
            &dropin,
            "[[apps]]\nname = \"DropInApp\"\nprovider = \"github\"\nid = \"org/dropin\"\n",
        )
        .expect("dropin writes");
        learn_with_sync(
            &path,
            "MainApp".to_owned(),
            Some("org/main".to_owned()),
            None,
            None,
            false,
        )
        .expect("learns");
        let main = Profile::load(&path).expect("main loads");
        assert_eq!(main.apps.len(), 1);
        assert_eq!(main.apps[0].name, "MainApp");
        assert_eq!(
            main.network.github_api.as_deref(),
            Some("https://github.example.com/api/v3")
        );
        let (merged, diagnostics) = Profile::load_with_diagnostics(&path).expect("merged loads");
        assert_eq!(merged.apps.len(), 2);
        assert_eq!(diagnostics.conflicts, Vec::new());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn unlearn_removes_the_rule_and_validates_provider() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "chipacabra-cli-unlearn-{}-{stamp}.toml",
            std::process::id()
        ));
        learn_with_sync(
            &path,
            "Demo".to_owned(),
            Some("org/demo".to_owned()),
            None,
            None,
            false,
        )
        .expect("learns");
        unlearn_with_sync(&path, "Demo", "github", false).expect("unlearns");
        let profile = Profile::load(&path).expect("profile loads");
        assert_eq!(profile.apps.len(), 0);
        assert!(unlearn_with_sync(&path, "Demo", "github", false).is_err());
        assert!(unlearn_with_sync(&path, "Demo", "unknown", false).is_err());
        let _ = std::fs::remove_file(path);
    }
}
