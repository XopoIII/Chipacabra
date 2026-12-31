//! Execution and verification previews for installing offered updates.
//!
//! Every frontend (`cpc upgrade --dry-run`, `cpc show`, TUI Inspector and
//! desktop GUI Inspector) uses [`upgrade_plan`] so users can inspect the exact
//! delegated command (or direct-download mechanism) and the trust checks
//! enforced before any installer runs.

use serde::{Deserialize, Serialize};

use crate::config::Profile;
use crate::i18n::TextMessage;
use crate::model::AppUpdate;
use crate::providers::{brew, winget};
use crate::scan::normalize;
#[path = "plan_firstparty.rs"]
mod plan_firstparty;

/// Execution and verification plan for installing one update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradePlan {
    /// Exact external command executed when delegated to a CLI tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Short description of how the update is applied.
    pub mechanism: TextMessage,
    /// Ordered list of verification / trust checks enforced for this update.
    pub verification: Vec<TextMessage>,
    /// Whether installation requests administrator or elevated privileges.
    pub requires_admin: bool,
}

/// Builds a deterministic execution and verification plan for `update`.
#[must_use]
pub fn upgrade_plan(profile: &Profile, update: &AppUpdate) -> UpgradePlan {
    match update.provider.as_str() {
        "winget" => plan_winget(update),
        "msstore" => plan_msstore(update),
        "scoop" => delegated(
            format!("scoop update {}", quote_arg(&update.package)),
            "Scoop",
            false,
        ),
        "chocolatey" => delegated(
            format!(
                "choco upgrade {} -y --no-progress --limit-output",
                quote_arg(&update.package)
            ),
            "Chocolatey",
            true,
        ),
        "brew" => plan_brew(update),
        "macports" => delegated(
            format!("port upgrade {}", quote_arg(&update.package)),
            "MacPorts",
            true,
        ),
        "appstore" => UpgradePlan {
            command: Some(format!("mas update {}", quote_arg(&update.package))),
            mechanism: mechanism_delegated("mas"),
            verification: vec![verify_os_trust("Mac App Store")],
            requires_admin: true,
        },
        "sparkle" => UpgradePlan {
            command: None,
            mechanism: mechanism_direct("Sparkle appcast"),
            verification: vec![
                verify_sparkle_eddsa(),
                verify_codesign_gatekeeper(),
                verify_publisher_continuity(),
            ],
            requires_admin: false,
        },
        "firstparty" => plan_firstparty::plan_firstparty(update),
        "roblox" => UpgradePlan {
            command: None,
            mechanism: mechanism_direct("Roblox CDN"),
            verification: vec![verify_authenticode(), verify_publisher_continuity()],
            requires_admin: false,
        },
        "github" => plan_github(profile, update),
        "cli" => plan_cli_direct(update),
        "linux" => plan_linux_system(update),
        "aur" => super::plan_aur::plan_aur(update),
        "flatpak" | "flatpak-runtime" => delegated(
            format!(
                "flatpak update --noninteractive -y {}",
                quote_arg(&update.package)
            ),
            "Flatpak",
            false,
        ),
        "snap" => delegated(
            format!("snap refresh {}", quote_arg(&update.package)),
            "Snap",
            true,
        ),
        "firmware" => UpgradePlan {
            command: Some(format!(
                "fwupdmgr update -y --no-reboot-check {}",
                quote_arg(&update.package)
            )),
            mechanism: mechanism_delegated("fwupdmgr"),
            verification: vec![verify_os_trust("LVFS / fwupd")],
            requires_admin: true,
        },
        "macos-update" => UpgradePlan {
            command: Some(format!(
                "/usr/sbin/softwareupdate --install {}",
                quote_arg(&update.package)
            )),
            mechanism: mechanism_delegated("softwareupdate"),
            verification: vec![verify_os_trust("Apple Software Update")],
            requires_admin: true,
        },
        "windows-update" | "drivers" => UpgradePlan {
            command: None,
            mechanism: TextMessage::new(
                "plan.mechanism.windowsUpdate",
                "Windows Update Agent (COM API)",
            ),
            verification: vec![verify_os_trust("Windows Update")],
            requires_admin: true,
        },
        "wsl" => plan_wsl(update),
        "npm" | "nvm" | "cargo" | "pip" | "pipx" | "gem" | "go" => {
            plan_ecosystem(&update.provider, update, None)
        }
        other => UpgradePlan {
            command: None,
            mechanism: mechanism_delegated(other),
            verification: vec![verify_manager_trust(other)],
            requires_admin: false,
        },
    }
}

/// Plan for a `winget` update using the exact argument builder.
fn plan_winget(update: &AppUpdate) -> UpgradePlan {
    let args = winget::upgrade_args(update);
    let command = format_command("winget", &args);
    delegated(command, "winget", false)
}

/// Plan for a `msstore` update delegated through `winget --source msstore`.
fn plan_msstore(update: &AppUpdate) -> UpgradePlan {
    let args = [
        "install",
        "--id",
        update.package.as_str(),
        "--exact",
        "--source",
        "msstore",
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
    ];
    let command = format_command("winget", &args);
    delegated(command, "Microsoft Store (winget)", false)
}

/// Plan for a Homebrew update using the exact argument builder.
fn plan_brew(update: &AppUpdate) -> UpgradePlan {
    let args = brew::upgrade_args(&update.package, update.source.as_deref())
        .unwrap_or_else(|_| vec!["upgrade", update.package.as_str()]);
    let command = format_command("brew", &args);
    delegated(command, "Homebrew", false)
}

/// Plan for a direct GitHub Releases update (host or WSL).
fn plan_github(profile: &Profile, update: &AppUpdate) -> UpgradePlan {
    let target_distro = update.scope.wsl_distro();
    let app_key = normalize::name(&update.app.name);
    let has_pinned_sha = profile.apps.iter().any(|rule| {
        rule.provider == "github"
            && rule.distro.as_deref() == target_distro
            && (rule.id.eq_ignore_ascii_case(&update.package)
                || normalize::name(&rule.name) == app_key)
            && rule.sha256.as_deref().is_some_and(|s| !s.trim().is_empty())
    });

    if let Some(distro) = target_distro {
        return UpgradePlan {
            command: None,
            mechanism: TextMessage::new(
                "plan.mechanism.githubWsl",
                format!("Direct download from GitHub Releases into WSL ({distro})"),
            )
            .with_param("distro", distro),
            verification: vec![verify_sha256_mandatory(has_pinned_sha)],
            requires_admin: false,
        };
    }

    let source = format!("GitHub Releases ({})", update.package);
    if update.app.meta.cli {
        return UpgradePlan {
            command: None,
            mechanism: mechanism_direct(&source),
            verification: vec![
                verify_sha256_mandatory(has_pinned_sha),
                verify_atomic_replace(),
            ],
            requires_admin: false,
        };
    }

    let (verification, requires_admin) = if cfg!(windows) {
        (
            vec![
                verify_sha256(has_pinned_sha),
                verify_authenticode(),
                verify_publisher_continuity(),
            ],
            false,
        )
    } else if cfg!(target_os = "macos") {
        (
            vec![
                verify_sha256(has_pinned_sha),
                verify_codesign_gatekeeper(),
                verify_publisher_continuity(),
            ],
            false,
        )
    } else {
        (vec![verify_sha256_mandatory(has_pinned_sha)], false)
    };

    UpgradePlan {
        command: None,
        mechanism: mechanism_direct(&source),
        verification,
        requires_admin,
    }
}

/// Plan for a built-in direct CLI updater (`cli` provider).
fn plan_cli_direct(update: &AppUpdate) -> UpgradePlan {
    let source = if update.package == "agy" {
        "official Antigravity CLI release bucket"
    } else {
        update.package.as_str()
    };
    let verification = if update.package == "agy" {
        vec![
            TextMessage::new(
                "plan.verify.sha512Origin",
                "Official release origin and SHA-512 checksum",
            ),
            verify_atomic_replace(),
        ]
    } else {
        vec![verify_sha256_mandatory(false), verify_atomic_replace()]
    };
    UpgradePlan {
        command: None,
        mechanism: mechanism_direct(source),
        verification,
        requires_admin: false,
    }
}

/// Plan for a host Linux distribution package update.
fn plan_linux_system(update: &AppUpdate) -> UpgradePlan {
    let manager = update.source.as_deref().unwrap_or("linux");
    let command = linux_manager_command(manager, &update.package);
    UpgradePlan {
        command,
        mechanism: mechanism_delegated(manager),
        verification: vec![verify_repo_signatures()],
        requires_admin: true,
    }
}

/// Plan for a WSL2 package or ecosystem update.
fn plan_wsl(update: &AppUpdate) -> UpgradePlan {
    let distro = update.scope.wsl_distro().unwrap_or("WSL");
    let manager = update.source.as_deref().unwrap_or("wsl");
    if let Some(inner) = linux_manager_command(manager, &update.package) {
        return UpgradePlan {
            command: Some(format!("wsl -d {} -u root -- {inner}", quote_arg(distro))),
            mechanism: TextMessage::new(
                "plan.mechanism.wslDelegated",
                format!("Delegated to {manager} in WSL ({distro})"),
            )
            .with_param("tool", manager)
            .with_param("distro", distro),
            verification: vec![verify_repo_signatures()],
            requires_admin: false,
        };
    }
    plan_ecosystem(manager, update, Some(distro))
}

/// Plan for a host or WSL language ecosystem update.
fn plan_ecosystem(ecosystem: &str, update: &AppUpdate, wsl_distro: Option<&str>) -> UpgradePlan {
    let pkg = quote_arg(&update.package);
    let inner = match ecosystem {
        "npm" => Some(format!("npm install -g {}@latest", update.package)),
        "nvm" => {
            if let Some(installed) = update
                .app
                .version
                .as_ref()
                .map(crate::version::AppVersion::as_str)
            {
                if cfg!(windows) && wsl_distro.is_none() {
                    Some(format!("nvm install {}", quote_arg(&update.available)))
                } else {
                    Some(format!(
                        "nvm install --reinstall-packages-from={} {}",
                        quote_arg(installed),
                        quote_arg(&update.available)
                    ))
                }
            } else {
                Some(format!("nvm install {}", quote_arg(&update.available)))
            }
        }
        "cargo" => Some(format!("cargo install --force {pkg}")),
        "pip" => Some(format!("pip install --upgrade {pkg}")),
        "pipx" => Some(format!("pipx upgrade {pkg}")),
        "gem" => Some(format!("gem update --conservative --no-document {pkg}")),
        "go" => Some(format!("go install {}@latest", update.package)),
        _ => None,
    };
    let (command, mechanism) = match (inner, wsl_distro) {
        (Some(cmd), Some(distro)) => (
            Some(format!("wsl -d {} -- {cmd}", quote_arg(distro))),
            TextMessage::new(
                "plan.mechanism.wslDelegated",
                format!("Delegated to {ecosystem} in WSL ({distro})"),
            )
            .with_param("tool", ecosystem)
            .with_param("distro", distro),
        ),
        (cmd, _) => (cmd, mechanism_delegated(ecosystem)),
    };
    UpgradePlan {
        command,
        mechanism,
        verification: vec![verify_manager_trust(ecosystem)],
        requires_admin: false,
    }
}

/// Exact non-interactive upgrade command for a Linux distribution manager.
fn linux_manager_command(manager: &str, package: &str) -> Option<String> {
    let pkg = quote_arg(package);
    match manager {
        "apt" => Some(format!(
            "apt-get -y -o Dpkg::Options::=--force-confdef -o Dpkg::Options::=--force-confold install --only-upgrade {pkg}"
        )),
        "dnf" => Some(format!("dnf -y --color=never upgrade {pkg}")),
        "pacman" => Some("pacman -Syu --noconfirm".to_owned()),
        "zypper" => Some(format!(
            "zypper --non-interactive --auto-agree-with-licenses update {pkg}"
        )),
        "apk" => Some(format!("apk --no-interactive upgrade {pkg}")),
        _ => None,
    }
}

/// Shorthand for a package-manager delegated update plan.
fn delegated(command: String, tool: &str, requires_admin: bool) -> UpgradePlan {
    UpgradePlan {
        command: Some(command),
        mechanism: mechanism_delegated(tool),
        verification: vec![verify_manager_trust(tool)],
        requires_admin,
    }
}

/// Formats `program` followed by shell-safe arguments.
fn format_command(program: &str, args: &[&str]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(program.to_owned());
    for arg in args {
        parts.push(quote_arg(arg));
    }
    parts.join(" ")
}

/// Wraps an argument in double quotes when it contains spaces or shell metacharacters.
fn quote_arg(value: &str) -> String {
    if value.is_empty()
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || matches!(ch, '"' | '\'' | '&' | '|' | ';'))
    {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_owned()
    }
}

pub(super) fn mechanism_delegated(tool: &str) -> TextMessage {
    TextMessage::new("plan.mechanism.delegated", format!("Delegated to {tool}"))
        .with_param("tool", tool)
}

fn mechanism_direct(source: &str) -> TextMessage {
    TextMessage::new(
        "plan.mechanism.directDownload",
        format!("Verified direct download from {source}"),
    )
    .with_param("source", source)
}

fn verify_manager_trust(tool: &str) -> TextMessage {
    TextMessage::new(
        "plan.verify.managerTrust",
        format!("Delegated to {tool} package verification"),
    )
    .with_param("tool", tool)
}

fn verify_os_trust(mechanism: &str) -> TextMessage {
    TextMessage::new(
        "plan.verify.osTrust",
        format!("Verified by OS policy ({mechanism})"),
    )
    .with_param("mechanism", mechanism)
}

fn verify_repo_signatures() -> TextMessage {
    TextMessage::new(
        "plan.verify.repoSignatures",
        "Distribution repository signatures",
    )
}

fn verify_sha256(pinned_in_profile: bool) -> TextMessage {
    if pinned_in_profile {
        TextMessage::new(
            "plan.verify.sha256Pinned",
            "SHA-256 checksum (profile rule)",
        )
    } else {
        TextMessage::new(
            "plan.verify.sha256",
            "SHA-256 checksum (when published by source)",
        )
    }
}

fn verify_sha256_mandatory(pinned_in_profile: bool) -> TextMessage {
    if pinned_in_profile {
        TextMessage::new(
            "plan.verify.sha256MandatoryPinned",
            "Mandatory SHA-256 checksum (profile rule)",
        )
    } else {
        TextMessage::new(
            "plan.verify.sha256Mandatory",
            "Mandatory SHA-256 checksum (profile or GitHub asset digest)",
        )
    }
}

fn verify_authenticode() -> TextMessage {
    TextMessage::new(
        "plan.verify.authenticode",
        "Windows Authenticode signature (WinVerifyTrust)",
    )
}

fn verify_codesign_gatekeeper() -> TextMessage {
    TextMessage::new(
        "plan.verify.codesignGatekeeper",
        "macOS codesign + Gatekeeper (spctl)",
    )
}

fn verify_sparkle_eddsa() -> TextMessage {
    TextMessage::new(
        "plan.verify.sparkleEddsa",
        "Sparkle EdDSA signature (SUPublicEDKey)",
    )
}

fn verify_publisher_continuity() -> TextMessage {
    TextMessage::new(
        "plan.verify.publisherContinuity",
        "Publisher continuity check (trust.json)",
    )
}

fn verify_atomic_replace() -> TextMessage {
    TextMessage::new(
        "plan.verify.atomicReplace",
        "Atomic executable replacement (permissions preserved)",
    )
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
