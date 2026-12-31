use std::path::Path;
use std::process::Command;

use super::super::{CleanupOutcome, UNINSTALL_TIMEOUT};
use super::to_uninstall_error;
use crate::model::InstalledApp;
use crate::providers::process::run;
use crate::uninstall::UninstallError;

/// Runs Homebrew's native uninstall when the app came from a formula/cask.
pub(super) fn remove_native(
    app: &InstalledApp,
    outcome: &mut CleanupOutcome,
) -> Result<(), UninstallError> {
    // Native package-manager removal first. Casks are removed without `--zap`
    // so unchecked preview items are not deleted behind the user's back; zap
    // paths were already added to the preview and are removed below.
    let program = app
        .meta
        .brew_path
        .clone()
        .unwrap_or_else(crate::providers::brew::program);
    if let Some(formula) = app.meta.formula.as_deref() {
        uninstall_brew_package(&program, BrewKind::Formula, formula, outcome)?;
    } else if let Some(token) = app.meta.cask_token.as_deref() {
        uninstall_brew_package(&program, BrewKind::Cask, token, outcome)?;
    }
    Ok(())
}

/// Kind of Homebrew package being removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrewKind {
    /// Command-line formula installed under `Cellar`.
    Formula,
    /// macOS cask installed under `Caskroom`.
    Cask,
}

impl BrewKind {
    /// Flag selecting this package kind for `brew uninstall`.
    fn flag(self) -> &'static str {
        match self {
            Self::Formula => "--formula",
            Self::Cask => "--cask",
        }
    }

    /// Preview text for the uninstall command.
    fn display(self, name: &str) -> String {
        match self {
            Self::Formula => format!("brew uninstall {name}"),
            Self::Cask => format!("brew uninstall --cask {name}"),
        }
    }
}

/// Removes one Homebrew package and verifies that it is really gone.
///
/// Homebrew can exit successfully while leaving an unlinked keg behind (for
/// example after an interrupted cleanup or a concurrent brew process). Retrying
/// with `--force` removes leftover kegs; if the package is still present the
/// uninstall fails loudly instead of silently reappearing on the next check.
fn uninstall_brew_package(
    program: &Path,
    kind: BrewKind,
    name: &str,
    outcome: &mut CleanupOutcome,
) -> Result<(), UninstallError> {
    outcome.command = Some(kind.display(name));
    run_brew(program, &["uninstall", kind.flag(), name])?;
    if !brew_package_present(program, kind, name) {
        return Ok(());
    }
    outcome.command = Some(match kind {
        BrewKind::Formula => format!("brew uninstall --force {name}"),
        BrewKind::Cask => format!("brew uninstall --force --cask {name}"),
    });
    run_brew(program, &["uninstall", "--force", kind.flag(), name])?;
    if brew_package_present(program, kind, name) {
        return Err(UninstallError::CommandFailed {
            program: "brew".to_owned(),
            status: "package is still installed".to_owned(),
            detail: format!(
                ": {name} remained after `brew uninstall --force`; the Homebrew keg is still present"
            ),
        });
    }
    Ok(())
}

/// Whether Homebrew still has a keg or link for this package under its prefix.
fn brew_package_present(program: &Path, kind: BrewKind, name: &str) -> bool {
    if !program.is_absolute() {
        return false;
    }
    let short = name.rsplit('/').next().unwrap_or(name);
    let prefix = crate::providers::brew::prefix(program);
    let root = match kind {
        BrewKind::Formula => prefix.join("Cellar"),
        BrewKind::Cask => prefix.join("Caskroom"),
    };
    let keg = root.join(short);
    if keg.exists() {
        return true;
    }
    // An unlinked formula may only have a dangling `opt` link left behind.
    let opt = prefix.join("opt").join(short);
    std::fs::symlink_metadata(&opt).is_ok()
}

/// Runs the owning `brew` executable with the usual quiet environment.
fn run_brew(program: &Path, args: &[&str]) -> Result<(), UninstallError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("HOMEBREW_NO_AUTO_UPDATE", "1")
        .env("HOMEBREW_NO_ENV_HINTS", "1")
        .env("HOMEBREW_NO_ANALYTICS", "1")
        .env("NONINTERACTIVE", "1");
    let output = run(command, UNINSTALL_TIMEOUT).map_err(to_uninstall_error)?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = crate::text::decode_console(&output.stderr)
            .trim()
            .to_owned();
        Err(UninstallError::CommandFailed {
            program: "brew".to_owned(),
            status: output.status.to_string(),
            detail: if stderr.is_empty() {
                String::new()
            } else {
                format!(": {stderr}")
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{BrewKind, brew_package_present};
    use std::path::PathBuf;

    #[test]
    fn detects_leftover_homebrew_kegs_and_opt_links() {
        let root = std::env::temp_dir().join(format!(
            "chipacabra-brew-present-{}-{}",
            std::process::id(),
            chipacabra_core_marker()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let program = root.join("bin").join("brew");
        std::fs::create_dir_all(program.parent().expect("bin parent")).expect("bin creates");

        assert!(!brew_package_present(&program, BrewKind::Formula, "biome"));
        std::fs::create_dir_all(root.join("Cellar/biome/2.6.11")).expect("keg creates");
        assert!(brew_package_present(&program, BrewKind::Formula, "biome"));
        std::fs::remove_dir_all(root.join("Cellar/biome")).expect("keg removes");
        assert!(!brew_package_present(&program, BrewKind::Formula, "biome"));

        let opt = root.join("opt/biome");
        std::fs::create_dir_all(opt.parent().expect("opt parent")).expect("opt creates");
        std::os::unix::fs::symlink(root.join("missing"), &opt).expect("dangling link creates");
        assert!(brew_package_present(&program, BrewKind::Formula, "biome"));
        std::fs::remove_file(&opt).expect("link removes");
        assert!(!brew_package_present(&program, BrewKind::Formula, "biome"));

        std::fs::create_dir_all(root.join("Caskroom/chrome/1.0")).expect("cask creates");
        // Tap-qualified package names use their short token.
        assert!(brew_package_present(
            &program,
            BrewKind::Cask,
            "owner/tap/chrome"
        ));
        assert!(!brew_package_present(
            PathBuf::from("brew").as_path(),
            BrewKind::Formula,
            "biome"
        ));
        std::fs::remove_dir_all(&root).expect("temp cleans up");
    }

    fn chipacabra_core_marker() -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos() as u64)
    }
}
