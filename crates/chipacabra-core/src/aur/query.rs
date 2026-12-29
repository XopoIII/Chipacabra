//! Parsing of AUR helper query output.

/// One outdated AUR package reported by a helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AurUpdate {
    /// AUR package name.
    pub package: String,
    /// Installed version, when the helper reports one.
    pub installed: Option<String>,
    /// Version the helper offers.
    pub available: String,
    /// Whether the package is a VCS package and the helper reported a new
    /// revision (the version string may be unchanged).
    pub devel: bool,
}

/// Parses `name oldversion -> newversion` rows from `paru`/`yay`/`pikaur -Qua`.
///
/// Rows with invalid package names or without the arrow separator are skipped.
/// Equal old and new versions are kept: VCS packages report a new commit while
/// keeping the same `pkgver`.
#[must_use]
pub fn parse_query(text: &str) -> Vec<AurUpdate> {
    let mut updates: Vec<AurUpdate> = text
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            // `paru -Qua` still lists packages ignored via pacman.conf and appends
            // an `[ignored]` marker; ignore lists stay authoritative.
            if line.split_whitespace().any(|token| token == "[ignored]") {
                return None;
            }
            let (package, versions) = line.split_once(char::is_whitespace)?;
            if !crate::system::valid_package_name(package) {
                return None;
            }
            let (old, new) = versions.trim().split_once(" -> ")?;
            let old = old.split_whitespace().next().unwrap_or_default();
            let new = new.split_whitespace().next().unwrap_or_default();
            if old.is_empty() || new.is_empty() {
                return None;
            }
            Some(AurUpdate {
                package: package.to_owned(),
                installed: Some(old.to_owned()),
                available: new.to_owned(),
                devel: is_vcs_package(package) || new.eq_ignore_ascii_case("latest-commit"),
            })
        })
        .collect();
    updates.sort_by(|left, right| {
        left.package
            .cmp(&right.package)
            .then_with(|| left.available.cmp(&right.available))
    });
    updates.dedup_by(|later, earlier| later.package == earlier.package);
    updates
}

/// Whether an AUR package name uses a VCS source suffix.
#[must_use]
pub fn is_vcs_package(package: &str) -> bool {
    const SUFFIXES: [&str; 5] = ["-git", "-svn", "-hg", "-bzr", "-cvs"];
    SUFFIXES.iter().any(|suffix| package.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::{AurUpdate, is_vcs_package, parse_query};

    #[test]
    fn parses_helper_rows_and_keeps_equal_versions() {
        assert_eq!(
            parse_query(
                "yay 12.3.1-1 -> 12.4.0-1\nvisual-studio-code-bin 1.99.0-1 -> 1.100.0-1\nfoo-git r10.abc-1 -> r10.abc-1\n-bad 1 -> 2\nnoise\n"
            ),
            vec![
                AurUpdate {
                    package: "foo-git".to_owned(),
                    installed: Some("r10.abc-1".to_owned()),
                    available: "r10.abc-1".to_owned(),
                    devel: true,
                },
                AurUpdate {
                    package: "visual-studio-code-bin".to_owned(),
                    installed: Some("1.99.0-1".to_owned()),
                    available: "1.100.0-1".to_owned(),
                    devel: false,
                },
                AurUpdate {
                    package: "yay".to_owned(),
                    installed: Some("12.3.1-1".to_owned()),
                    available: "12.4.0-1".to_owned(),
                    devel: false,
                },
            ]
        );
    }

    #[test]
    fn detects_vcs_suffixes() {
        assert!(is_vcs_package("neovim-git"));
        assert!(is_vcs_package("foo-hg"));
        assert!(!is_vcs_package("git"));
        assert!(!is_vcs_package("gitui"));
    }

    #[test]
    fn strips_yay_update_age_suffix_and_parses_pikaur_padding() {
        assert_eq!(
            parse_query("hello 0.1-1 -> 2.12.3-1 [64d6h]\n plain 1-1 -> 2-1\n"),
            vec![
                AurUpdate {
                    package: "hello".to_owned(),
                    installed: Some("0.1-1".to_owned()),
                    available: "2.12.3-1".to_owned(),
                    devel: false,
                },
                AurUpdate {
                    package: "plain".to_owned(),
                    installed: Some("1-1".to_owned()),
                    available: "2-1".to_owned(),
                    devel: false,
                },
            ]
        );
        assert_eq!(
            parse_query(" hello                            0.1-1           -> 2.12.3-1\n"),
            vec![AurUpdate {
                package: "hello".to_owned(),
                installed: Some("0.1-1".to_owned()),
                available: "2.12.3-1".to_owned(),
                devel: false,
            }]
        );
        assert_eq!(
            parse_query("hello 0.1-1 -> 2.12.3-1 [ignored]\n"),
            Vec::<AurUpdate>::new()
        );
        assert_eq!(
            parse_query("hello 0.1-1 -> 2.12.3-1 [ignored]\nfoo 1-1 -> 2-1\n"),
            vec![AurUpdate {
                package: "foo".to_owned(),
                installed: Some("1-1".to_owned()),
                available: "2-1".to_owned(),
                devel: false,
            }]
        );
        assert_eq!(
            parse_query("custom-vcs 1.0-1 -> latest-commit\n"),
            vec![AurUpdate {
                package: "custom-vcs".to_owned(),
                installed: Some("1.0-1".to_owned()),
                available: "latest-commit".to_owned(),
                devel: true,
            }]
        );
    }
}
