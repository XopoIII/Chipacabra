//! Provider stage runner and result collection for check orchestration.

use crate::model::InstalledApp;
use crate::providers::{Provider, ProviderCheck};

use super::CheckReport;

/// Reports progress for each provider stage in sequence.
pub(super) struct StageRunner<'a, F: FnMut(&str, u8)> {
    pub(super) progress: &'a mut F,
    pub(super) step: usize,
    pub(super) provider_count: usize,
}

impl<F: FnMut(&str, u8)> StageRunner<'_, F> {
    /// Runs one provider stage with its label and approximate percentage.
    pub(super) fn check<P: Provider + ?Sized>(
        &mut self,
        label: &str,
        provider: &P,
        apps: &[InstalledApp],
        report: &mut CheckReport,
    ) {
        let percent = self.next_percent();
        (self.progress)(label, percent);
        collect(provider, apps, report);
    }

    /// Runs several independent providers through the bounded worker pool.
    ///
    /// Results are merged in the same order as `tasks`. Progress labels are
    /// reported in deterministic order before work starts; shared package
    /// manager locks prevent parallel access to the same manager.
    pub(super) fn check_parallel(
        &mut self,
        tasks: &[StageTask<'_>],
        apps: &[InstalledApp],
        report: &mut CheckReport,
    ) {
        for task in tasks {
            let percent = self.next_percent();
            (self.progress)(task.label, percent);
        }
        let results = crate::providers::parallel::map(tasks, |_, task| {
            let _guard = crate::providers::parallel::lock_provider(task.provider.id());
            task.provider.check(apps)
        });
        for found in results {
            extend(report, found);
        }
    }

    /// Computes and advances the progress percentage for one stage.
    fn next_percent(&mut self) -> u8 {
        let span = 74usize;
        let value = 18 + self.step * span / self.provider_count;
        let percent = u8::try_from(value.min(95)).unwrap_or(95);
        self.step += 1;
        percent
    }
}

/// One labelled provider task for parallel stage execution.
pub(super) struct StageTask<'a> {
    /// Progress label for this stage.
    pub(super) label: &'a str,
    /// Provider implementation to check.
    pub(super) provider: &'a dyn Provider,
}

/// GitHub provider wrapper that runs only host rules.
pub(super) struct GithubHost(pub(super) crate::providers::github::Github);

impl Provider for GithubHost {
    fn id(&self) -> &'static str {
        "github"
    }

    fn check(&self, apps: &[InstalledApp]) -> ProviderCheck {
        self.0.check_host(apps)
    }
}

/// Adds one provider check result to the report.
pub(super) fn extend(report: &mut CheckReport, found: ProviderCheck) {
    report.updates.extend(found.updates);
    report.errors.extend(found.errors);
    report.leftovers.extend(found.leftovers);
    report.hints.extend(found.hints);
}

/// Runs one provider check, recording both its updates and its partial errors.
pub(super) fn collect<P: Provider + ?Sized>(
    provider: &P,
    apps: &[InstalledApp],
    report: &mut CheckReport,
) {
    let _guard = crate::providers::parallel::lock_provider(provider.id());
    extend(report, provider.check(apps));
}
