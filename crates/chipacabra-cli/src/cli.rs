//! Command line argument definitions.

use clap::{Parser, Subcommand, ValueEnum};

/// Personal-first software updater.
#[derive(Debug, Parser)]
#[command(name = "cpc", version, about)]
pub(crate) struct Cli {
    /// Profile file with per-application rules. Defaults to `./apps.toml` when
    /// it exists, otherwise `$XDG_CONFIG_HOME/chipacabra/apps.toml` or
    /// `~/.config/chipacabra/apps.toml`; `apps.d/*.toml` next to it are merged.
    #[arg(long, global = true)]
    pub(crate) profile: Option<std::path::PathBuf>,
    /// Subcommand to run.
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

/// Top level commands.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Lists installed applications.
    #[command(alias = "apps")]
    Scan {
        /// Print machine-readable JSON instead of a table.
        #[arg(long)]
        json: bool,
        /// List only applications no provider or profile rule can update.
        #[arg(long)]
        unmanaged: bool,
    },
    /// Checks configured providers for updates.
    Check {
        #[command(flatten)]
        filter: crate::filters::UpdateFilter,
        /// Print the check result as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Shows release details and notes for an offered update.
    Show {
        /// Package id to show, as printed by `check`.
        package: String,
        /// Print the update as JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Skips the offered version of an update until a newer one appears,
    /// optionally only until a date or for a number of days.
    Skip {
        /// Package id to skip, as printed by `check`.
        package: String,
        /// Skip only until this date (`YYYY-MM-DD`, `Nd` or `Nw`);
        /// the version is offered again on that date.
        #[arg(long)]
        until: Option<String>,
        /// Skip for this many days (shorthand for `--until Nd`).
        #[arg(long, conflicts_with = "until")]
        days: Option<u32>,
    },
    /// Clears skipped versions for a package.
    Unskip {
        /// Package id whose skip list should be cleared.
        package: String,
    },
    /// Installs available updates.
    Upgrade {
        /// Package id to upgrade, as printed by `check`.
        #[arg(long)]
        id: Option<String>,
        /// Upgrade everything that has an update.
        #[arg(long)]
        all: bool,
        /// Upgrade only updates whose profile rule has `auto = true`.
        #[arg(long)]
        auto: bool,
        /// Update every outdated AUR package through the chosen helper (interactive).
        #[arg(long = "aur-all")]
        aur_all: bool,
        /// AUR helper to use for this operation: paru, yay or pikaur.
        #[arg(long = "aur-helper", value_name = "HELPER")]
        aur_helper: Option<String>,
        #[command(flatten)]
        filter: crate::filters::UpdateFilter,
        /// Show the exact execution and verification plan without installing.
        #[arg(long)]
        dry_run: bool,
        /// Print the plan or batch summary as machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Close processes blocking the update and retry once.
        #[arg(long)]
        close_blockers: bool,
        /// Skip confirmation prompts, including closing blocking processes.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Continue upgrading after a failure (default).
        #[arg(long = "keep-going", conflicts_with = "stop_on_error")]
        keep_going: bool,
        /// Stop the batch after the first failed update.
        #[arg(long = "stop-on-error", conflicts_with = "keep_going")]
        stop_on_error: bool,
        /// Confirm an update whose publisher identity changed.
        #[arg(long)]
        allow_publisher_change: bool,
        /// Confirm an update with weaker evidence than the previous release.
        #[arg(long)]
        allow_weaker_evidence: bool,
    },
    /// Generates shell completions for cpc.
    Completions {
        /// Target shell.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Prints the cpc manual page in roff format.
    Man,
    /// Checks for or installs updates of Chipacabra (cpc CLI and desktop GUI).
    SelfUpdate {
        /// Only report whether a newer version is available (exit 10 if yes).
        #[arg(long)]
        check: bool,
        /// Skip the confirmation prompt.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Only update the cpc CLI binary, skipping any installed desktop GUI.
        #[arg(long)]
        cli_only: bool,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Runs a scheduled check: notify or install allowlisted updates.
    Auto {
        /// `notify` (default) only reports updates; `auto` installs allowlisted rules.
        #[arg(long, default_value = "notify")]
        mode: String,
        /// Show effective allow/block lists, auto rules and execution contexts without changes.
        #[arg(long)]
        dry_run: bool,
        /// Suppress notifications and normal output; errors still go to stderr.
        #[arg(long)]
        silent: bool,
        /// Append the unattended run audit log to this path.
        #[arg(long)]
        log: Option<std::path::PathBuf>,
        /// Plain-text allow list (default: `included_apps.txt` next to the profile).
        #[arg(long)]
        include_list: Option<std::path::PathBuf>,
        /// Plain-text block list (default: `excluded_apps.txt` next to the profile).
        #[arg(long)]
        exclude_list: Option<std::path::PathBuf>,
    },
    /// Signs in to GitHub or shows the current GitHub account.
    Auth {
        /// Action to perform.
        #[command(subcommand)]
        action: AuthAction,
    },
    /// Diagnoses provider tools, tokens, cache, last check and scheduler.
    Doctor {
        /// Apply safe automatic fixes for failing or warning checks.
        #[arg(long)]
        fix: bool,
        /// Print the diagnostics as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Lists or controls autostart entries (Run keys, tasks, services, launchd, systemd, ...).
    Startup {
        /// Action to perform on one entry; omit to list entries.
        #[command(subcommand)]
        action: Option<StartupSubcommand>,
        /// Include advanced extension points and OS/vendor-managed entries.
        #[arg(long, global = true)]
        advanced: bool,
        /// Run the detailed scan, which may ask for administrator rights.
        #[arg(long, global = true)]
        detailed: bool,
        /// Print the report as JSON.
        #[arg(long, global = true)]
        json: bool,
    },
    /// Lists cleanup leftovers without running provider checks.
    Leftovers {
        /// Print leftovers as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Lists per-user file associations and dead handler entries (Windows).
    Associations {
        /// Print the report as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Cleans leftovers after showing a plan and confirmation.
    #[command(alias = "cleanup")]
    Clean {
        /// Clean only these leftover ids (repeatable).
        #[arg(long = "id")]
        ids: Vec<String>,
        /// Select every safe leftover.
        #[arg(long)]
        all: bool,
        /// Also select review-risk leftovers when used with --all.
        #[arg(long)]
        include_review: bool,
        /// Show the plan without removing anything.
        #[arg(long)]
        dry_run: bool,
        /// Skip the interactive confirmation prompt.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Previews and runs source cache cleanup actions.
    Maintenance {
        #[command(flatten)]
        filter: crate::filters::UpdateFilter,
        /// Alias for --only: limit to these action ids (repeatable).
        #[arg(long = "id", value_name = "ID")]
        ids: Vec<String>,
        /// Show the plan without removing anything.
        #[arg(long)]
        dry_run: bool,
        /// Skip the interactive confirmation prompt.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Previews and removes one installed application.
    Uninstall {
        /// Application name, package id or update key to remove.
        target: String,
        /// Select specific leftover item ids (macOS).
        #[arg(long = "leftover")]
        leftovers: Vec<String>,
        /// Show the plan without removing anything.
        #[arg(long)]
        dry_run: bool,
        /// Skip the interactive confirmation prompt.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Lists review-only orphaned application data under Library/AppData.
    Orphans {
        /// Print orphaned data candidates as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Lists quarantined cleanup operations.
    Quarantine {
        /// Print quarantined operations as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Restores the latest (or a named) quarantined cleanup operation.
    Undo {
        /// Quarantine operation id; omitted, the newest operation is restored.
        id: Option<String>,
    },
    /// Shows recorded operation history.
    History {
        /// Print the history as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Manages the per-user scheduled check and auto-update run.
    Schedule {
        /// Action to perform.
        #[command(subcommand)]
        action: ScheduleAction,
    },
    /// Shows the largest directories and files under a path.
    Storage {
        /// Directory to scan; defaults to the home directory.
        #[arg(long)]
        path: Option<std::path::PathBuf>,
        /// Number of entries to show.
        #[arg(long, default_value_t = 15)]
        limit: usize,
        /// Also list files at least this many megabytes large.
        #[arg(long)]
        files: Option<u64>,
        /// Print the result as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Exports installed software and profile rules for backup or migration.
    Export {
        /// Output format.
        #[arg(long, value_enum, default_value_t = InterchangeFormat::Json)]
        format: InterchangeFormat,
        /// Write the export to a file instead of standard output.
        #[arg(long)]
        output: Option<std::path::PathBuf>,
    },
    /// Previews and imports installed software or profile rules.
    Import {
        /// Input format.
        #[arg(long, value_enum)]
        format: InterchangeFormat,
        /// File to import, or `-` to read standard input.
        file: String,
        /// Show the preview without changing the profile.
        #[arg(long)]
        dry_run: bool,
        /// Apply the import without asking for confirmation.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Print the preview or result as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Opens the interactive terminal UI.
    Tui,
    /// Synchronises the profile with a shared folder or private GitHub Gist.
    Sync {
        /// Path to the shared `apps.toml`. Defaults to `CHIPACABRA_SYNC_PATH`.
        #[arg(long)]
        remote: Option<std::path::PathBuf>,
        /// Use the private GitHub Gist configured in settings (or find/create one).
        #[arg(long)]
        gist: bool,
        /// Link a specific GitHub Gist id or URL.
        #[arg(long)]
        id: Option<String>,
    },
    /// Remembers how to update one application.
    Learn {
        /// Installed application name, as printed by `scan`.
        name: String,
        /// GitHub repository, owner/name. Omitted, the repository is searched for.
        repo: Option<String>,
        /// Substring of the release asset to install, for example `-setup.exe`.
        #[arg(long)]
        asset: Option<String>,
        /// Arguments for a silent install.
        #[arg(long)]
        silent_args: Option<String>,
    },
    /// Removes a learned host rule from the profile.
    Unlearn {
        /// Installed application name, as used in the rule.
        name: String,
        /// Rule provider to remove.
        #[arg(long, default_value = "github")]
        provider: String,
    },
    /// Opens a Chipacabra deep link in the desktop app.
    Open {
        /// Open the updates view and run a check.
        #[arg(long, conflicts_with_all = ["package", "provider"])]
        check: bool,
        /// Package id to open in the GUI.
        #[arg(long)]
        package: Option<String>,
        /// Provider of the package id, for example `winget` or `brew`.
        #[arg(long, requires = "package")]
        provider: Option<String>,
        /// Print the deep link URL without opening it.
        #[arg(long)]
        print: bool,
        /// Print a versioned JSON envelope instead of opening the URL.
        #[arg(long)]
        json: bool,
    },
}

/// Actions on one autostart entry.
#[derive(Debug, Subcommand)]
pub(crate) enum StartupSubcommand {
    /// Start the stopped entry now.
    Start {
        /// Entry id printed by `cpc startup`.
        id: String,
    },
    /// Stop the running entry now.
    Stop {
        /// Entry id printed by `cpc startup`.
        id: String,
    },
    /// Disable autostart with the native OS switch.
    Disable {
        /// Entry id printed by `cpc startup`.
        id: String,
    },
    /// Enable autostart with the native OS switch.
    Enable {
        /// Entry id printed by `cpc startup`.
        id: String,
    },
    /// Delete the registration (and optionally related leftovers) with a backup.
    Delete {
        /// Entry id printed by `cpc startup`.
        id: String,
        /// Also quarantine leftover files related to the entry.
        #[arg(long)]
        clean_related: bool,
    },
}

/// Subcommands of `cpc auth`.
#[derive(Debug, Subcommand)]
pub(crate) enum AuthAction {
    /// Starts GitHub Device Flow or reads a personal access token from stdin.
    Login {
        /// Read a personal access token from standard input instead of Device Flow.
        #[arg(long)]
        token_stdin: bool,
    },
    /// Shows the signed-in GitHub account and API quota.
    Status,
    /// Removes the stored GitHub token.
    Logout,
}

/// Subcommands of `cpc schedule`.
#[derive(Debug, Subcommand)]
pub(crate) enum ScheduleAction {
    /// Installs the per-user daily scheduled run.
    Enable {
        /// Time of day, HH:MM (24-hour local time).
        #[arg(long)]
        at: String,
        /// `notify` or `auto`.
        #[arg(long, default_value = "notify")]
        mode: String,
    },
    /// Removes the scheduled run.
    Disable,
    /// Shows whether the scheduled run is installed.
    Status,
}

/// Export and import document formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum InterchangeFormat {
    /// Portable Chipacabra JSON document with rules and installed software.
    Json,
    /// Homebrew `brew bundle` compatible Brewfile.
    Brewfile,
    /// `winget export`/`winget import` compatible package list.
    Winget,
}

impl From<InterchangeFormat> for chipacabra_core::portability::Format {
    fn from(format: InterchangeFormat) -> Self {
        match format {
            InterchangeFormat::Json => Self::Json,
            InterchangeFormat::Brewfile => Self::Brewfile,
            InterchangeFormat::Winget => Self::Winget,
        }
    }
}
