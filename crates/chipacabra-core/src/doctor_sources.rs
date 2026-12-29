//! Doctor check for custom taps, Scoop buckets and package registries.

use crate::ecosystems::registries::{DiscoveredRegistry, discover_registries};
use crate::providers::brew::installed_custom_taps;

use super::Check;

/// Reports custom package sources discovered on the machine and their support status.
pub(super) fn check_package_sources() -> Check {
    let taps = installed_custom_taps();
    #[cfg(windows)]
    let buckets: Vec<String> = crate::providers::scoop::installed_buckets()
        .into_iter()
        .filter(|bucket| bucket.custom)
        .map(|bucket| bucket.name)
        .collect();
    #[cfg(not(windows))]
    let buckets: Vec<String> = Vec::new();
    let registries = discover_registries();
    check_package_sources_from(&taps, &buckets, &registries)
}

/// Builds the package-sources row from fixture data (testable).
fn check_package_sources_from(
    taps: &[String],
    buckets: &[String],
    registries: &[DiscoveredRegistry],
) -> Check {
    let mut parts = Vec::new();
    let mut unsupported = false;
    for tap in taps {
        parts.push(format!("brew tap {tap} (supported by brew)"));
    }
    for bucket in buckets {
        parts.push(format!("scoop bucket {bucket} (supported by scoop)"));
    }
    for registry in registries {
        let url = registry.url.as_deref().unwrap_or("(unset)");
        if registry.supported {
            parts.push(format!(
                "{} {} = {url} (used by the package manager, from {})",
                registry.ecosystem, registry.name, registry.origin
            ));
        } else {
            unsupported = true;
            parts.push(format!(
                "{} {} = {url} (unsupported for automatic checks, from {}); configure [network] cargo_registry for a crates.io-compatible mirror",
                registry.ecosystem, registry.name, registry.origin
            ));
        }
    }
    if parts.is_empty() {
        return Check::new(
            "sources",
            "Package sources",
            "ok",
            "no custom taps, buckets or registries discovered",
        );
    }
    Check::new(
        "sources",
        "Package sources",
        if unsupported { "warn" } else { "ok" },
        parts.join("; "),
    )
}

#[cfg(test)]
mod tests {
    use super::{DiscoveredRegistry, check_package_sources_from};

    fn registry(
        ecosystem: &str,
        name: &str,
        url: Option<&str>,
        supported: bool,
    ) -> DiscoveredRegistry {
        DiscoveredRegistry {
            ecosystem: ecosystem.to_owned(),
            name: name.to_owned(),
            url: url.map(str::to_owned),
            origin: "fixture".to_owned(),
            supported,
        }
    }

    #[test]
    fn reports_supported_and_unsupported_sources() {
        let ok = check_package_sources_from(
            &["owner/tap".to_owned()],
            &["corporate".to_owned()],
            &[registry(
                "npm",
                "default",
                Some("https://npm.example"),
                true,
            )],
        );
        assert_eq!(ok.status, "ok");
        assert!(ok.detail.contains("brew tap owner/tap (supported by brew)"));
        assert!(
            ok.detail
                .contains("scoop bucket corporate (supported by scoop)")
        );
        assert!(ok.detail.contains("npm default = https://npm.example"));

        let warn = check_package_sources_from(
            &[],
            &[],
            &[registry(
                "cargo",
                "registry:corp",
                Some("sparse+https://cargo.example"),
                false,
            )],
        );
        assert_eq!(warn.status, "warn");
        assert!(warn.detail.contains("unsupported for automatic checks"));
        assert!(warn.detail.contains("[network] cargo_registry"));

        let empty = check_package_sources_from(&[], &[], &[]);
        assert_eq!(empty.status, "ok");
        assert!(empty.detail.contains("no custom taps"));
        let missing_url = check_package_sources_from(
            &[],
            &[],
            &[registry("cargo", "registry:local", None, false)],
        );
        assert!(missing_url.detail.contains("(unset)"));
    }
}
