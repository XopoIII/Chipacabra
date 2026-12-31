//! The Homebrew provider.
//!
//! `brew outdated --json=v2 --greedy` lists outdated formulae and casks in one
//! call. Casks are matched to scanned `.app` bundles by compact name, so an
//! update points at the installed application when one is known.

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::model::{
    AppUpdate, EntryId, InstallInfo, InstallSource, InstalledApp, ReportedVersions, Scope,
};
use crate::progress::{DownloadSample, InstallStage, ProgressEvent, ProgressSink, SpeedTracker};
use crate::providers::process::{ProcessEvent, run, run_observed};
use crate::providers::{Provider, ProviderCheck, ProviderError};
use crate::version::AppVersion;

mod brew_env;
use brew_env::{
    contains_any, directory_size, failed_output, homebrew_cache_dir, prepare_env, program_for,
};
pub use brew_env::{prefix, program};

/// Timeout for read-only queries, including Homebrew's own auto-update.
const CHECK_TIMEOUT: Duration = Duration::from_secs(180);

/// Timeout for one upgrade; casks can be large.
const UPDATE_TIMEOUT: Duration = Duration::from_mins(15);

/// How often the Homebrew download cache is sampled for transfer speed.
const DOWNLOAD_SAMPLE_INTERVAL: Duration = Duration::from_millis(250);

/// Parses output lines from `brew tap` into sorted, unique tap names.
pub fn parse_taps(text: &str) -> Vec<String> {
    let mut taps: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    taps.sort();
    taps.dedup();
    taps
}

/// Whether a tap belongs to the official Homebrew organization.
pub fn is_official_tap(tap: &str) -> bool {
    tap.split('/')
        .next()
        .is_some_and(|owner| owner.eq_ignore_ascii_case("homebrew"))
}

/// Custom (non-`homebrew/*`) taps from `taps`, sorted and deduplicated.
pub fn custom_taps_from(taps: &[String]) -> Vec<String> {
    let mut custom: Vec<String> = taps
        .iter()
        .filter(|tap| !is_official_tap(tap))
        .cloned()
        .collect();
    custom.sort();
    custom.dedup();
    custom
}

/// Names of installed Homebrew taps, sorted and without duplicates.
///
/// A missing or failing `brew` command reports an empty list.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn installed_taps() -> Vec<String> {
    let mut command = Command::new(program());
    command.arg("tap");
    prepare_env(&mut command, false);
    let Ok(output) = run(command, Duration::from_secs(10)) else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_taps(&crate::text::decode_console(&output.stdout))
}

/// Names of installed Homebrew taps, sorted and without duplicates.
///
/// Reports an empty list on platforms without Homebrew support.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn installed_taps() -> Vec<String> {
    Vec::new()
}

/// Installed custom Homebrew taps, sorted and deduplicated.
pub fn installed_custom_taps() -> Vec<String> {
    custom_taps_from(&installed_taps())
}

/// The Homebrew provider.
#[derive(Debug, Clone, Copy, Default)]
pub struct Brew;

impl Provider for Brew {
    fn id(&self) -> &'static str {
        "brew"
    }

    fn check(&self, apps: &[InstalledApp]) -> ProviderCheck {
        let brew = program();
        let mut command = Command::new(&brew);
        command.args(["outdated", "--json=v2", "--greedy"]);
        prepare_env(&mut command, true);
        let output = match run(command, CHECK_TIMEOUT) {
            Ok(output) => output,
            Err(error) => return ProviderCheck::failed(error),
        };
        if !output.status.success() {
            return ProviderCheck::failed(failed_output("brew outdated", &output));
        }
        let text = crate::text::decode_console(&output.stdout);
        match parse_outdated(&text) {
            Ok(outdated) => ProviderCheck {
                updates: build_updates_for(outdated, apps, Some(&brew)),
                errors: Vec::new(),
                leftovers: Vec::new(),
                hints: std::collections::BTreeMap::new(),
            },
            Err(reason) => ProviderCheck::failed(ProviderError::Unavailable(format!(
                "brew outdated: cannot parse JSON: {reason}"
            ))),
        }
    }

    fn update(&self, update: &AppUpdate) -> Result<(), ProviderError> {
        let mut ignore = |_event: ProgressEvent| {};
        upgrade_with_progress(update, &mut ignore)
    }

    fn update_with_progress(
        &self,
        update: &AppUpdate,
        progress: ProgressSink<'_>,
    ) -> Result<(), ProviderError> {
        upgrade_with_progress(update, progress)
    }
}

/// Runs one `brew upgrade`, reporting stages and cache-based download speed.
fn upgrade_with_progress(
    update: &AppUpdate,
    progress: ProgressSink<'_>,
) -> Result<(), ProviderError> {
    let args = upgrade_args(&update.package, update.source.as_deref())?;
    let mut command = Command::new(program_for(update));
    command.args(&args);
    prepare_env(&mut command, false);
    progress(ProgressEvent::stage(InstallStage::Installing));
    let cache_dir = homebrew_cache_dir().map(|dir| dir.join("downloads"));
    let baseline = cache_dir.as_deref().map_or(0, directory_size);
    let mut tracker = SpeedTracker::new(Duration::from_secs(2));
    let started = Instant::now();
    let mut last_sample = Instant::now();
    let mut stage = InstallStage::Installing;
    let mut seen_installing = false;
    let mut line_buffer = String::new();
    let output = run_observed(command, UPDATE_TIMEOUT, |event| match event {
        ProcessEvent::Output { bytes } => {
            let text = String::from_utf8_lossy(bytes);
            line_buffer.push_str(&text);
            while let Some(index) = line_buffer.find(['\n', '\r']) {
                let line = line_buffer[..index].trim().to_owned();
                line_buffer.drain(..=index);
                let lower = line.to_ascii_lowercase();
                let next = if contains_any(&lower, &["downloading", "fetching"]) {
                    Some(InstallStage::Downloading)
                } else if contains_any(&lower, &["pouring", "installing", "upgrading", "linking"]) {
                    Some(InstallStage::Installing)
                } else {
                    None
                };
                if let Some(next) = next
                    && stage != next
                {
                    stage = next;
                    seen_installing = next == InstallStage::Installing;
                    progress(ProgressEvent::stage(next));
                }
            }
            if line_buffer.len() > 4096 {
                line_buffer.clear();
            }
        }
        ProcessEvent::Tick => {
            let Some(dir) = cache_dir.as_deref() else {
                return;
            };
            if seen_installing || last_sample.elapsed() < DOWNLOAD_SAMPLE_INTERVAL {
                return;
            }
            last_sample = Instant::now();
            let downloaded = directory_size(dir).saturating_sub(baseline);
            if downloaded == 0 {
                return;
            }
            let rate = tracker.record(started.elapsed(), downloaded);
            stage = InstallStage::Downloading;
            progress(ProgressEvent::downloading(DownloadSample {
                downloaded,
                total: None,
                bytes_per_second: rate,
            }));
        }
    })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(failed_output("brew upgrade", &output))
    }
}

/// Combines Homebrew's diagnostics from both streams.
///
/// The final `Error:` line is written to stderr while details such as
/// `Possible conflicting files are:` are printed to stdout, so keeping only
/// stderr hides the actual cause of a failed link.
fn failure_detail(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = crate::text::decode_console(stdout).trim().to_owned();
    let stderr = crate::text::decode_console(stderr).trim().to_owned();
    match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stderr}\n{stdout}"),
    }
}

/// Arguments for one `brew upgrade`, chosen by the update's source.
pub(crate) fn upgrade_args<'a>(
    package: &'a str,
    source: Option<&str>,
) -> Result<Vec<&'a str>, ProviderError> {
    match source {
        Some("cask") => Ok(vec!["upgrade", "--cask", package]),
        None | Some("formula") => Ok(vec!["upgrade", package]),
        Some(other) => Err(ProviderError::Unavailable(format!(
            "brew: unknown source {other}"
        ))),
    }
}

/// Parsed `brew outdated --json=v2` document.
#[derive(Debug, Default, Deserialize)]
struct Outdated {
    /// Outdated formulae.
    #[serde(default)]
    formulae: Vec<OutdatedItem>,
    /// Outdated casks.
    #[serde(default)]
    casks: Vec<OutdatedItem>,
}

/// One outdated formula or cask.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct OutdatedItem {
    /// Formula name or cask token.
    name: String,
    /// Installed versions, oldest keg first (Homebrew JSON order).
    #[serde(default)]
    installed_versions: Vec<String>,
    /// Version Homebrew offers.
    current_version: String,
    /// Whether Homebrew pins the package (`brew pin`).
    #[serde(default)]
    pinned: bool,
}

/// Parses the JSON printed by `brew outdated --json=v2`.
fn parse_outdated(text: &str) -> Result<Outdated, serde_json::Error> {
    serde_json::from_str(text)
}

/// What kind of Homebrew package an update comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A macOS app installed through a cask.
    Cask,
    /// A command-line formula.
    Formula,
}

impl Kind {
    /// Identifier stored in [`AppUpdate::source`].
    fn as_str(self) -> &'static str {
        match self {
            Self::Cask => "cask",
            Self::Formula => "formula",
        }
    }
}

/// Turns outdated packages into updates, skipping pinned ones.
#[cfg(test)]
fn build_updates(outdated: Outdated, apps: &[InstalledApp]) -> Vec<AppUpdate> {
    build_updates_for(outdated, apps, None)
}

/// Turns outdated packages into updates, recording the Homebrew executable.
fn build_updates_for(
    outdated: Outdated,
    apps: &[InstalledApp],
    program: Option<&Path>,
) -> Vec<AppUpdate> {
    let casks = outdated
        .casks
        .into_iter()
        .filter(|item| !item.pinned)
        .map(|item| update_for(Kind::Cask, item, apps, program));
    let formulae = outdated
        .formulae
        .into_iter()
        .filter(|item| !item.pinned)
        .map(|item| update_for(Kind::Formula, item, apps, program));
    casks.chain(formulae).collect()
}

/// Builds one update, attaching the scanned app when a cask or formula matches it.
fn update_for(
    kind: Kind,
    item: OutdatedItem,
    apps: &[InstalledApp],
    program: Option<&Path>,
) -> AppUpdate {
    let mut app = match kind {
        Kind::Cask => match_cask(&item.name, apps)
            .cloned()
            .unwrap_or_else(|| synthesized(kind, &item)),
        Kind::Formula => match_formula(&item.name, apps)
            .cloned()
            .unwrap_or_else(|| synthesized(kind, &item)),
    };
    if app.meta.brew_path.is_none() {
        app.meta.brew_path = program.map(Path::to_path_buf);
    }
    AppUpdate {
        app,
        package: item.name,
        available: item.current_version,
        provider: "brew".to_owned(),
        source: Some(kind.as_str().to_owned()),
        current_released: None,
        available_released: None,
        release_notes: None,
        release_url: None,
        scope: Scope::Host,
        devel: false,
    }
}

/// Short formula or cask token without any leading `owner/tap/` prefix.
fn short_token(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// Finds the scanned formula entry matching an outdated Homebrew formula name.
fn match_formula<'a>(name: &str, apps: &'a [InstalledApp]) -> Option<&'a InstalledApp> {
    let short = short_token(name);
    apps.iter().find(|app| {
        app.meta.formula.as_deref().is_some_and(|formula| {
            formula.eq_ignore_ascii_case(name) || formula.eq_ignore_ascii_case(short)
        })
    })
}

/// Finds the scanned `.app` whose name matches a cask token.
fn match_cask<'a>(token: &str, apps: &'a [InstalledApp]) -> Option<&'a InstalledApp> {
    let short = short_token(token);
    if let Some(app) = apps.iter().find(|app| {
        app.meta.cask_token.as_deref().is_some_and(|cask| {
            cask.eq_ignore_ascii_case(token) || cask.eq_ignore_ascii_case(short)
        })
    }) {
        return Some(app);
    }
    let wanted = compact(short);
    if wanted.is_empty() {
        return None;
    }
    apps.iter().find(|app| compact(&app.name) == wanted)
}

/// Lowercase alphanumeric characters only, ignoring punctuation and spacing.
fn compact(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// An entry for a Homebrew package the macOS scanner does not know as an app.
fn synthesized(kind: Kind, item: &OutdatedItem) -> InstalledApp {
    let installed = item.installed_versions.last();
    InstalledApp {
        entry_id: EntryId::new(format!(
            "brew:{}:{}",
            kind.as_str(),
            item.name.to_lowercase()
        )),
        name: item.name.clone(),
        publisher: None,
        version: installed.map(|version| AppVersion::parse(version)),
        reported_versions: ReportedVersions {
            installer: installed.cloned(),
            executable: None,
        },
        source: InstallSource::PackageManager,
        install: InstallInfo::default(),
        uninstall: None,

        meta: crate::model::AppMeta {
            version_source: installed.map(|_| crate::model::VersionSource::ManagerJson),
            ..crate::model::AppMeta::default()
        },
    }
}

#[cfg(test)]
#[path = "brew_tests.rs"]
mod tests;
