//! `brew bundle` compatible Brewfile parsing and rendering.

use crate::model::InstallSource;

use super::{ExportInput, PortabilityError};

/// One supported Brewfile entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrewfileEntry {
    /// A Homebrew tap (`tap "owner/repo"`).
    Tap(String),
    /// A Homebrew formula (`brew "name"`).
    Brew(String),
    /// A Homebrew cask (`cask "token"`).
    Cask(String),
    /// A Mac App Store application (`mas "Name", id: 123`).
    Mas {
        /// Application display name.
        name: String,
        /// App Store ADAM id.
        id: u64,
    },
}

/// Parses a Brewfile into supported entries.
///
/// Comments and blank lines are skipped. Options after a comma are accepted
/// for `tap`, `brew` and `cask`; `mas` requires an `id:` option.
///
/// # Errors
/// Returns [`PortabilityError::Line`] for malformed or unsupported lines.
pub fn parse_brewfile(text: &str) -> Result<Vec<BrewfileEntry>, PortabilityError> {
    let mut entries = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let entry = parse_line(line).map_err(|message| PortabilityError::Line {
            line: index + 1,
            message,
        })?;
        entries.push(entry);
    }
    Ok(entries)
}

/// Renders Brewfile entries in deterministic order with duplicates removed.
pub fn format_brewfile(entries: &[BrewfileEntry]) -> String {
    let mut taps = Vec::new();
    let mut brews = Vec::new();
    let mut casks = Vec::new();
    let mut mas = Vec::new();
    for entry in entries {
        match entry {
            BrewfileEntry::Tap(name) => taps.push(name.clone()),
            BrewfileEntry::Brew(name) => brews.push(name.clone()),
            BrewfileEntry::Cask(name) => casks.push(name.clone()),
            BrewfileEntry::Mas { name, id } => mas.push((name.clone(), *id)),
        }
    }
    for values in [&mut taps, &mut brews, &mut casks] {
        values.sort();
        values.dedup();
        values.retain(|value| !value.trim().is_empty());
    }
    mas.sort();
    mas.dedup();
    let mut lines = Vec::new();
    for name in taps {
        lines.push(format!("tap \"{}\"", escape_quoted(&name)));
    }
    for name in brews {
        lines.push(format!("brew \"{}\"", escape_quoted(&name)));
    }
    for name in casks {
        lines.push(format!("cask \"{}\"", escape_quoted(&name)));
    }
    for (name, id) in mas {
        if !name.trim().is_empty() {
            lines.push(format!("mas \"{}\", id: {id}", escape_quoted(&name)));
        }
    }
    lines.join("\n")
}

/// Collects Brewfile entries from installed apps, profile rules and taps.
pub(super) fn entries_from(input: &ExportInput<'_>) -> Vec<BrewfileEntry> {
    let mut entries = Vec::new();
    for tap in input.brew_taps {
        let tap = tap.trim();
        if !tap.is_empty() {
            entries.push(BrewfileEntry::Tap(tap.to_owned()));
        }
    }
    for app in input.apps {
        if let Some(cask) = app.meta.cask_token.as_deref() {
            entries.push(BrewfileEntry::Cask(cask.to_owned()));
        }
        if let Some(formula) = app.meta.formula.as_deref() {
            entries.push(BrewfileEntry::Brew(formula.to_owned()));
        }
        if app.source == InstallSource::MacAppStore
            && app.meta.cask_token.is_none()
            && let Some(id) = app.meta.adam_id
        {
            entries.push(BrewfileEntry::Mas {
                name: app.name.clone(),
                id,
            });
        }
    }
    for rule in &input.profile.apps {
        if rule.provider == "brew" {
            match rule.source.as_deref() {
                Some("cask") => entries.push(BrewfileEntry::Cask(rule.id.clone())),
                None | Some("formula") => entries.push(BrewfileEntry::Brew(rule.id.clone())),
                Some(_) => {}
            }
        } else if rule.provider == "appstore"
            && let Ok(id) = rule.id.parse::<u64>()
        {
            entries.push(BrewfileEntry::Mas {
                name: rule.name.clone(),
                id,
            });
        }
    }
    entries
}

/// Parses one non-empty Brewfile line.
fn parse_line(line: &str) -> Result<BrewfileEntry, String> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let directive = parts.next().unwrap_or_default();
    let rest = parts.next().unwrap_or_default().trim();
    match directive {
        "tap" => {
            let (name, rest) = parse_quoted(rest)?;
            ensure_options(rest)?;
            non_empty(name, BrewfileEntry::Tap)
        }
        "brew" => {
            let (name, rest) = parse_quoted(rest)?;
            ensure_options(rest)?;
            non_empty(name, BrewfileEntry::Brew)
        }
        "cask" => {
            let (name, rest) = parse_quoted(rest)?;
            ensure_options(rest)?;
            non_empty(name, BrewfileEntry::Cask)
        }
        "mas" => parse_mas(rest),
        other => Err(format!("unsupported Brewfile directive {other:?}")),
    }
}

/// Rejects an empty quoted name.
fn non_empty<F: FnOnce(String) -> BrewfileEntry>(
    value: String,
    wrap: F,
) -> Result<BrewfileEntry, String> {
    if value.trim().is_empty() {
        Err("entry name is empty".to_owned())
    } else {
        Ok(wrap(value))
    }
}

/// Parses `mas "Name", id: 123`.
fn parse_mas(rest: &str) -> Result<BrewfileEntry, String> {
    let (name, rest) = parse_quoted(rest)?;
    if name.trim().is_empty() {
        return Err("entry name is empty".to_owned());
    }
    let rest = rest.trim();
    let Some(options) = rest.strip_prefix(',') else {
        return Err("expected `, id: <number>` after the application name".to_owned());
    };
    let mut id = None;
    for option in options.split(',') {
        let option = option.trim();
        if let Some(value) = option.strip_prefix("id:") {
            let value = value.trim();
            let parsed = value
                .parse::<u64>()
                .map_err(|_| format!("invalid mas id {value:?}"))?;
            id = Some(parsed);
        }
    }
    let id = id.ok_or_else(|| "missing `id:` option for mas entry".to_owned())?;
    Ok(BrewfileEntry::Mas { name, id })
}

/// Requires that trailing text is empty or a comma-separated options list.
fn ensure_options(rest: &str) -> Result<(), String> {
    let rest = rest.trim();
    if rest.is_empty() || rest.starts_with(',') {
        Ok(())
    } else {
        Err(format!("unexpected trailing text {rest:?}"))
    }
}

/// Parses a double-quoted string, returning its value and the remaining text.
fn parse_quoted(input: &str) -> Result<(String, &str), String> {
    let rest = input
        .trim_start()
        .strip_prefix('"')
        .ok_or_else(|| "expected a double-quoted string".to_owned())?;
    let mut value = String::new();
    let mut escaped = false;
    for (index, character) in rest.char_indices() {
        if escaped {
            match character {
                '\\' | '"' => value.push(character),
                other => {
                    value.push('\\');
                    value.push(other);
                }
            }
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = true,
            '"' => return Ok((value, &rest[index + 1..])),
            other => value.push(other),
        }
    }
    Err("unterminated double-quoted string".to_owned())
}

/// Escapes a string for a double-quoted Brewfile value.
fn escape_quoted(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            other => escaped.push(other),
        }
    }
    escaped
}
