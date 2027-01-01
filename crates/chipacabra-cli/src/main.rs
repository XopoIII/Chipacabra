//! `chipacabra` command line interface.

mod actions_cmds;
mod auth_cmds;
mod auto_cmd;
mod cli;
mod commands;
mod completion_cmds;
mod elevated_batch;
mod filters;
mod json_output;
mod maintenance_cmd;
mod open_cmd;
mod portability_cmds;
mod profile_cmds;
mod self_update_cmd;
mod startup_cmd;
mod tools;
mod tui;
mod upgrade_aur;
mod upgrade_batch;
mod upgrade_cmd;
mod upgrade_plan;

pub(crate) use cli::{AuthAction, Cli, Command, ScheduleAction};

use anyhow::Result;
use chipacabra_core::config::Profile;
use clap::{CommandFactory, Parser};

/// Applies explicit trust overrides for one manual upgrade process and runs it.
fn run_upgrade(
    profile: &std::path::Path,
    options: upgrade_cmd::UpgradeOptions<'_>,
    allow_publisher_change: bool,
    allow_weaker_evidence: bool,
) -> Result<()> {
    chipacabra_core::trust::set_allow_publisher_change(allow_publisher_change);
    chipacabra_core::trust::set_allow_weaker_evidence(allow_weaker_evidence);
    upgrade_cmd::upgrade(profile, options)
}

#[expect(clippy::too_many_lines, reason = "top-level command dispatch")]
fn main() -> Result<()> {
    if let Some(code) = elevated_batch::maybe_run_helper() {
        if code != 0 {
            std::process::exit(code);
        }
        return Ok(());
    }
    let cli = Cli::parse();
    let resolved = chipacabra_core::config::resolve_profile(cli.profile.as_deref());
    let profile = resolved.path;
    chipacabra_core::cache::migrate_legacy_location();
    chipacabra_core::quarantine::prune_defaults();

    match cli.command {
        Some(Command::Scan { json, unmanaged }) => commands::scan(json, unmanaged, &profile)?,
        Some(Command::Check { filter, json }) => commands::check(&profile, &filter, json)?,
        Some(Command::Show { package, json }) => commands::show(&profile, &package, json)?,
        Some(Command::Skip {
            package,
            until,
            days,
        }) => commands::skip(&profile, &package, until.as_deref(), days)?,
        Some(Command::Unskip { package }) => commands::unskip(&profile, &package)?,
        Some(Command::Upgrade {
            id,
            all,
            auto,
            aur_all,
            aur_helper,
            filter,
            dry_run,
            json,
            close_blockers,
            yes,
            keep_going: _,
            stop_on_error,
            allow_publisher_change,
            allow_weaker_evidence,
        }) => run_upgrade(
            &profile,
            upgrade_cmd::UpgradeOptions {
                id: id.as_deref(),
                all,
                auto,
                aur_all,
                aur_helper: aur_helper.as_deref(),
                dry_run,
                json,
                close_blockers,
                yes,
                stop_on_error,
                filter: &filter,
            },
            allow_publisher_change,
            allow_weaker_evidence,
        )?,
        Some(Command::Completions { shell }) => completion_cmds::completions(shell)?,
        Some(Command::Man) => completion_cmds::man()?,
        Some(Command::SelfUpdate {
            check,
            yes,
            cli_only,
            json,
        }) => self_update_cmd::run(self_update_cmd::SelfUpdateOptions {
            check_only: check,
            yes,
            scope: if cli_only {
                self_update_cmd::UpdateScope::CliOnly
            } else {
                self_update_cmd::UpdateScope::Full
            },
            json,
        })?,
        Some(Command::Auto {
            mode,
            dry_run,
            silent,
            log,
            include_list,
            exclude_list,
        }) => auto_cmd::run(
            &profile,
            auto_cmd::AutoOptions {
                mode,
                dry_run,
                silent,
                log,
                include_list,
                exclude_list,
            },
        )?,
        Some(Command::Auth { action }) => match action {
            AuthAction::Login { token_stdin } => auth_cmds::login(token_stdin)?,
            AuthAction::Status => auth_cmds::status(&profile)?,
            AuthAction::Logout => auth_cmds::logout()?,
        },
        Some(Command::Doctor { fix, json }) => {
            if fix {
                actions_cmds::run_doctor_fix(&profile, json)?;
            } else {
                tools::run_doctor(&profile, json)?;
            }
        }
        Some(Command::Startup {
            action,
            id,
            clean_related,
            advanced,
            detailed,
            json,
        }) => match action {
            Some(action) => {
                let id = id.ok_or_else(|| {
                    anyhow::anyhow!("an entry id is required for startup {action}")
                })?;
                startup_cmd::action(&action, &id, clean_related, json)?;
            }
            None => startup_cmd::run(advanced, detailed, json)?,
        },
        Some(Command::Leftovers { json }) => tools::list_leftovers(json)?,
        Some(Command::Associations { json }) => tools::list_associations(json)?,
        Some(Command::Clean {
            ids,
            all,
            include_review,
            dry_run,
            yes,
            json,
        }) => {
            let selection = if ids.is_empty() {
                if all {
                    actions_cmds::CleanSelection::All { include_review }
                } else {
                    actions_cmds::CleanSelection::None
                }
            } else {
                actions_cmds::CleanSelection::Ids(ids)
            };
            actions_cmds::run_clean(actions_cmds::CleanOptions {
                selection,
                dry_run,
                yes,
                json,
            })?;
        }
        Some(Command::Maintenance {
            mut filter,
            ids,
            dry_run,
            yes,
            json,
        }) => {
            filter.only.extend(ids);
            maintenance_cmd::run_maintenance(&filter, dry_run, yes, json)?;
        }
        Some(Command::Uninstall {
            target,
            leftovers,
            dry_run,
            yes,
            json,
        }) => actions_cmds::run_uninstall(&profile, &target, &leftovers, dry_run, yes, json)?,
        Some(Command::Orphans { json }) => tools::list_orphans(json)?,
        Some(Command::Quarantine { json }) => actions_cmds::run_quarantine(json)?,
        Some(Command::Undo { id }) => tools::run_undo(id)?,
        Some(Command::History { json }) => tools::run_history(json)?,
        Some(Command::Schedule { action }) => tools::schedule(&profile, action)?,
        Some(Command::Storage {
            path,
            limit,
            files,
            json,
        }) => tools::run_storage(path.as_deref(), limit, files, json)?,
        Some(Command::Export { format, output }) => {
            portability_cmds::run_export(format, output.as_deref(), &profile)?;
        }
        Some(Command::Import {
            format,
            file,
            dry_run,
            yes,
            json,
        }) => portability_cmds::run_import(format, &file, dry_run, yes, json, &profile)?,
        Some(Command::Tui) => {
            let sync_error = chipacabra_core::gist_sync::auto_sync(&profile)
                .err()
                .map(|error| error.to_string());
            let loaded = Profile::load_or_default_merged(&profile)?;
            tui::run(&profile, loaded, sync_error)?;
        }
        Some(Command::Sync { remote, gist, id }) => {
            profile_cmds::sync_profile(&profile, remote, gist, id)?;
        }
        Some(Command::Learn {
            name,
            repo,
            asset,
            silent_args,
        }) => profile_cmds::learn(&profile, name, repo, asset, silent_args)?,
        Some(Command::Unlearn { name, provider }) => {
            profile_cmds::unlearn(&profile, name, &provider)?;
        }
        Some(Command::Open {
            check,
            package,
            provider,
            print,
            json,
        }) => open_cmd::run(open_cmd::OpenOptions {
            check,
            package,
            provider,
            print,
            json,
        })?,
        None => {
            tools::print_brand_banner("Personal-first software updater");
            println!();
            Cli::command().print_help()?;
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
