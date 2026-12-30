import { invoke } from "@tauri-apps/api/core";
import { message as uiMessage, t } from "../i18n";
import type {
  LearnAppResult,
  LocalizedText,
  PackageCandidate,
  SourceCandidate,
  SourcePreview,
  UnmanagedView,
} from "../types";
import { displayVersion, keyOf, mergeBy, packageKey } from "../utils";
import type { AppContext } from "./context";

export interface SourceLearningApi {
  closeSourceDialog: () => void;
  openSourceDialog: (name: string) => Promise<void>;
  previewSource: (
    provider: string,
    id: string,
    name?: string,
    reportError?: boolean,
  ) => Promise<void>;
  selectSourceCandidate: (candidate: SourceCandidate) => void;
  selectPackageCandidate: (candidate: PackageCandidate) => void;
  addSource: () => Promise<void>;
  removeSourceRule: (name: string, provider: string, keepDialog: boolean) => Promise<void>;
}

type PreviewRequest = {
  provider: string;
  id: string;
  name?: string;
  reportError?: boolean;
};

function closeSourceDialogImpl(ctx: AppContext): void {
  ctx.sourceDialog[1]((previous) => ({ ...previous, open: false }));
}

async function previewSourceImpl(ctx: AppContext, request: PreviewRequest): Promise<void> {
  const input = request.id.trim();
  const name = request.name ?? ctx.sourceDialog[0]().name;
  const reportError = request.reportError ?? true;
  if (!input) {
    ctx.sourceDialog[1]((previous) => ({
      ...previous,
      preview: null,
      error: t("activity.enterRepo"),
    }));
    return;
  }
  ctx.sourcePreviewLoading[1](true);
  ctx.sourceDialog[1]((previous) => ({
    ...previous,
    error: reportError ? null : previous.error,
    preview: null,
  }));
  try {
    const preview = await invoke<SourcePreview>("preview_source", {
      profilePath: null,
      name,
      provider: request.provider,
      id: input,
    });
    const isGithub = preview.provider === "github";
    ctx.sourceDialog[1]((previous) => ({
      ...previous,
      preview,
      asset: "",
      selected: isGithub ? preview.id : null,
      selectedPackage: isGithub
        ? null
        : (previous.selectedPackage ??
          (previous.packages[0] ? packageKey(previous.packages[0]) : null)),
      error: null,
    }));
  } catch (error) {
    const message = String(error);
    ctx.sourceDialog[1]((previous) => ({
      ...previous,
      preview: null,
      error: reportError ? message : (previous.error ?? message),
    }));
  } finally {
    ctx.sourcePreviewLoading[1](false);
  }
}

async function openSourceDialogImpl(ctx: AppContext, name: string): Promise<void> {
  if (ctx.learning[0]() !== null) return;
  ctx.learning[1](name);
  try {
    const [githubResult, packageResult] = await Promise.allSettled([
      invoke<SourceCandidate[]>("search_sources", { name }),
      invoke<PackageCandidate[]>("search_package_sources", { name }),
    ]);
    if (githubResult.status === "rejected" && packageResult.status === "rejected") {
      throw githubResult.reason;
    }
    const candidates = githubResult.status === "fulfilled" ? (githubResult.value ?? []) : [];
    const packages = packageResult.status === "fulfilled" ? packageResult.value : [];
    const selectedPackage = packages[0] ? packageKey(packages[0]) : null;
    const selectedRepo = selectedPackage ? null : (candidates[0]?.fullName ?? null);
    ctx.sourceDialog[1]({
      open: true,
      name,
      candidates,
      packages,
      selected: selectedRepo,
      selectedPackage,
      manualUrl: "",
      asset: "",
      preview: null,
      error:
        githubResult.status === "rejected"
          ? t("activity.githubSearchFailed", { error: String(githubResult.reason) })
          : null,
    });
    const firstPackage = packages[0];
    if (firstPackage) {
      void previewSourceImpl(ctx, {
        provider: firstPackage.source,
        id: firstPackage.id,
        name,
        reportError: false,
      });
    } else if (selectedRepo) {
      void previewSourceImpl(ctx, {
        provider: "github",
        id: selectedRepo,
        name,
        reportError: false,
      });
    }
  } catch (error) {
    const message = String(error);
    ctx.pushActivity({ name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.learning[1](null);
  }
}

function selectSourceCandidateImpl(ctx: AppContext, candidate: SourceCandidate): void {
  ctx.sourceDialog[1]((previous) => ({
    ...previous,
    selected: candidate.fullName,
    selectedPackage: null,
    manualUrl: "",
    preview: null,
  }));
  void previewSourceImpl(ctx, { provider: "github", id: candidate.fullName });
}

function selectPackageCandidateImpl(ctx: AppContext, candidate: PackageCandidate): void {
  ctx.sourceDialog[1]((previous) => ({
    ...previous,
    selected: null,
    selectedPackage: packageKey(candidate),
    manualUrl: "",
    asset: "",
    preview: null,
    error: null,
  }));
  void previewSourceImpl(ctx, { provider: candidate.source, id: candidate.id });
}

function sourceTooltip(name: string, sourceLabel: string, result: LearnAppResult): LocalizedText {
  const update = result.update;
  if (update) {
    return uiMessage("activity.sourceUpdated", {
      name,
      source: sourceLabel,
      from: displayVersion(update.version),
      to: displayVersion(update.available),
    });
  }
  const skipped = result.skipped;
  if (skipped) {
    return uiMessage("activity.sourceSkipped", {
      name,
      source: sourceLabel,
      version: skipped.available,
    });
  }
  return uiMessage("activity.sourceUpToDate", { name, source: sourceLabel });
}

function applyLearnResult(ctx: AppContext, name: string, result: LearnAppResult): void {
  ctx.unmanaged[1]((previous) => previous.filter((item) => item.name !== name));
  ctx.upToDate[1]((previous) => previous.filter((item) => item.name !== name));
  const update = result.update;
  const skipped = result.skipped;
  const upToDate = result.upToDate;
  if (update) {
    ctx.updates[1]((previous) => mergeBy(previous, [update], keyOf));
  } else if (skipped) {
    ctx.skipped[1]((previous) => mergeBy(previous, [skipped], keyOf));
  } else if (upToDate) {
    ctx.upToDate[1]((previous) => mergeBy(previous, [upToDate], (app) => app.name));
  }
}

async function addSourceImpl(ctx: AppContext): Promise<void> {
  const dialog = ctx.sourceDialog[0]();
  const selectedPackage = dialog.packages.find(
    (candidate) => packageKey(candidate) === dialog.selectedPackage,
  );
  const preview = dialog.preview;
  if (!selectedPackage && !preview) return;
  ctx.sourceAdding[1](true);
  try {
    let result: LearnAppResult;
    if (selectedPackage) {
      result = await invoke<LearnAppResult>("learn_package_app", {
        profilePath: null,
        name: dialog.name,
        provider: selectedPackage.source,
        id: selectedPackage.id,
      });
    } else {
      const repo = preview ? (preview.repo?.fullName ?? preview.id) : dialog.name;
      result = await invoke<LearnAppResult>("learn_app", {
        profilePath: null,
        name: dialog.name,
        repo,
        asset: dialog.asset || null,
      });
    }
    const sourceLabel = selectedPackage
      ? `${selectedPackage.source} ${result.repo}`
      : t("activity.sourceGithub", { repo: result.repo });
    closeSourceDialogImpl(ctx);
    applyLearnResult(ctx, dialog.name, result);
    ctx.pushActivity({
      name: dialog.name,
      ok: true,
      detail: uiMessage("activity.foundSource", { repo: result.repo }),
      tooltip: sourceTooltip(dialog.name, sourceLabel, result),
    });
    if (result.checkError) {
      ctx.pushActivity({
        name: dialog.name,
        ok: false,
        detail: uiMessage("activity.sourceCheckFailed"),
        tooltip: result.checkError,
      });
    }
  } catch (error) {
    const message = String(error);
    ctx.sourceDialog[1]((previous) => ({ ...previous, error: message }));
    ctx.pushActivity({ name: dialog.name, ok: false, detail: message, tooltip: message });
  } finally {
    ctx.sourceAdding[1](false);
  }
}

async function removeSourceRuleImpl(
  ctx: AppContext,
  name: string,
  provider: string,
  keepDialog: boolean,
): Promise<void> {
  if (ctx.sourceAdding[0]()) return;
  ctx.sourceAdding[1](true);
  try {
    const unmanagedView = await invoke<UnmanagedView | null>("remove_source_rule", {
      profilePath: null,
      name,
      provider,
    });
    ctx.updates[1]((previous) =>
      previous.filter((update) => !(update.provider === provider && update.name === name)),
    );
    ctx.skipped[1]((previous) =>
      previous.filter((update) => !(update.provider === provider && update.name === name)),
    );
    ctx.upToDate[1]((previous) =>
      previous.filter((app) => !(app.provider === provider && app.name === name)),
    );
    if (unmanagedView) {
      ctx.unmanaged[1]((previous) => mergeBy(previous, [unmanagedView], (item) => item.name));
    }
    const detail = uiMessage("activity.sourceRemoved", { name, provider });
    ctx.pushActivity({ name, ok: true, detail, tooltip: detail });
    const preview = ctx.sourceDialog[0]().preview;
    if (keepDialog && preview) {
      void previewSourceImpl(ctx, { provider: preview.provider, id: preview.id, name });
    } else {
      closeSourceDialogImpl(ctx);
    }
  } catch (error) {
    const message = String(error);
    ctx.pushActivity({ name, ok: false, detail: message, tooltip: message });
    if (ctx.sourceDialog[0]().open) {
      ctx.sourceDialog[1]((previous) => ({ ...previous, error: message }));
    }
  } finally {
    ctx.sourceAdding[1](false);
  }
}

export function createSourceLearningActions(ctx: AppContext): SourceLearningApi {
  return {
    closeSourceDialog: () => closeSourceDialogImpl(ctx),
    openSourceDialog: (name) => openSourceDialogImpl(ctx, name),
    previewSource: (provider, id, name, reportError) =>
      previewSourceImpl(ctx, { provider, id, name, reportError }),
    selectSourceCandidate: (candidate) => selectSourceCandidateImpl(ctx, candidate),
    selectPackageCandidate: (candidate) => selectPackageCandidateImpl(ctx, candidate),
    addSource: () => addSourceImpl(ctx),
    removeSourceRule: (name, provider, keepDialog) =>
      removeSourceRuleImpl(ctx, name, provider, keepDialog),
  };
}
