//! Alpine `apk` package updates.

use std::collections::BTreeSet;

use crate::providers::ProviderError;

use super::super::Target;
use super::super::exec;
use super::super::exec::{CHECK_TIMEOUT, UPDATE_TIMEOUT};
use super::{
    InstalledSystemPackage, PackageResidual, PackageUpdate, command_label, split_apk_token,
};

/// Lists packages `apk version` reports as upgradable.
pub(super) fn check(target: &Target) -> Result<Vec<PackageUpdate>, ProviderError> {
    let output = exec::run(
        target,
        false,
        &[],
        "apk",
        &["version", "-l", "<"],
        CHECK_TIMEOUT,
    )?;
    if !output.status.success() {
        return Err(command_label("apk version -l '<'", &output));
    }
    Ok(parse_upgradable(&crate::text::decode_console(
        &output.stdout,
    )))
}

/// Upgrades one installed package non-interactively.
pub(super) fn update_with_progress(
    target: &Target,
    package: &str,
    progress: crate::progress::ProgressSink<'_>,
) -> Result<(), ProviderError> {
    let command = format!(
        "apk --no-interactive upgrade {}",
        crate::ecosystems::command::shell_quote(package)
    );
    let script = super::super::progress::monitored_script("\"/var/cache/apk\"", &command);
    let mut observer = super::super::progress::UpdateObserver::new(progress);
    let output = exec::run_observed_script(target, "sh", &script, UPDATE_TIMEOUT, &mut observer)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_label("apk upgrade", &output))
    }
}

/// Removes one package without interactive prompts.
pub(super) fn uninstall(target: &Target, package: &str) -> Result<(), ProviderError> {
    let output = exec::run(
        target,
        true,
        &[],
        "apk",
        &["--no-interactive", "del", package],
        UPDATE_TIMEOUT,
    )?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_label("apk del", &output))
    }
}

/// Lists installed packages via `apk info -v`.
pub(super) fn installed(target: &Target) -> Result<Vec<InstalledSystemPackage>, ProviderError> {
    let output = exec::run(target, false, &[], "apk", &["info", "-v"], CHECK_TIMEOUT)?;
    if !output.status.success() {
        return Err(command_label("apk info -v", &output));
    }
    Ok(parse_installed(&crate::text::decode_console(
        &output.stdout,
    )))
}

/// Removes one leftover package non-interactively.
pub(super) fn clean_residual(target: &Target, package: &str) -> Result<(), ProviderError> {
    uninstall(target, package)
}

/// Alpine does not keep residual configuration states or mark orphaned packages
/// separately in a way comparable to the other managers.
pub(super) fn residuals(_target: &Target) -> Result<Vec<PackageResidual>, ProviderError> {
    Ok(Vec::new())
}

/// Parses `apk info -v` lines (`name-version-rN`).
fn parse_installed(text: &str) -> Vec<InstalledSystemPackage> {
    let mut seen = BTreeSet::new();
    let mut packages: Vec<InstalledSystemPackage> = text
        .lines()
        .filter_map(|line| {
            let (package, version) = split_apk_token(line.trim())?;
            if !super::valid_package_name(package) {
                return None;
            }
            seen.insert(package.to_owned())
                .then(|| InstalledSystemPackage {
                    package: package.to_owned(),
                    version: version.to_owned(),
                })
        })
        .collect();
    packages.sort_by(|left, right| left.package.cmp(&right.package));
    packages
}

/// Parses `apk version -l '<'` rows.
fn parse_upgradable(text: &str) -> Vec<PackageUpdate> {
    let mut seen = BTreeSet::new();
    let mut updates: Vec<PackageUpdate> = text
        .lines()
        .filter_map(parse_version_line)
        .filter(|update| seen.insert(update.package.clone()))
        .collect();
    updates.sort_by(|left, right| left.package.cmp(&right.package));
    updates
}

/// Parses one `name-version-rN < available` row.
fn parse_version_line(line: &str) -> Option<PackageUpdate> {
    let mut parts = line.split_whitespace();
    let installed_token = parts.next()?;
    let operand = parts.next()?;
    let available = parts.next()?;
    if operand != "<" {
        return None;
    }
    let (package, installed) = split_apk_token(installed_token)?;
    if !super::valid_package_name(package) || available.is_empty() {
        return None;
    }
    Some(PackageUpdate {
        package: package.to_owned(),
        installed: Some(installed.to_owned()),
        available: available.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::{InstalledSystemPackage, PackageUpdate, parse_installed, parse_upgradable};

    #[test]
    fn parses_installed_apk_packages() {
        let items = parse_installed(
            "libapk-3.0.12-r0\n\
             alpine-baselayout-data-3.8.0-r0\n\
             ca-certificates-bundle-20261020-r0\n\
             libssl3-3.5.9-r0\n\
             bad line\n\
             libapk-3.0.12-r0\n",
        );
        assert_eq!(
            items,
            vec![
                InstalledSystemPackage {
                    package: "alpine-baselayout-data".to_owned(),
                    version: "3.8.0-r0".to_owned(),
                },
                InstalledSystemPackage {
                    package: "ca-certificates-bundle".to_owned(),
                    version: "20261020-r0".to_owned(),
                },
                InstalledSystemPackage {
                    package: "libapk".to_owned(),
                    version: "3.0.12-r0".to_owned(),
                },
                InstalledSystemPackage {
                    package: "libssl3".to_owned(),
                    version: "3.5.9-r0".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn parses_apk_version_rows() {
        let text = "\
Installed:                                Available:
apk-tools-3.0.12-r0                     < 3.0.15-r0 
busybox-1.38.0-r9                       < 1.38.0-r13 
libcrypto3-3.5.9-r0                     < 3.5.10-r0 
broken row
";
        assert_eq!(
            parse_upgradable(text),
            vec![
                PackageUpdate {
                    package: "apk-tools".to_owned(),
                    installed: Some("3.0.12-r0".to_owned()),
                    available: "3.0.15-r0".to_owned(),
                },
                PackageUpdate {
                    package: "busybox".to_owned(),
                    installed: Some("1.38.0-r9".to_owned()),
                    available: "1.38.0-r13".to_owned(),
                },
                PackageUpdate {
                    package: "libcrypto3".to_owned(),
                    installed: Some("3.5.9-r0".to_owned()),
                    available: "3.5.10-r0".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn ignores_apk_version_rows_without_limit_operand() {
        assert_eq!(
            parse_upgradable(
                "Installed: Available:\nbusybox-1.38.0-r9 > 1.38.0-r13\nbusybox-1.38.0-r9 = 1.38.0-r9\n"
            ),
            Vec::<PackageUpdate>::new()
        );
    }
}
