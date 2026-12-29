import { For, Show, createSignal } from "solid-js";
import ArrowRight from "lucide-solid/icons/arrow-right";
import Check from "lucide-solid/icons/check";
import Copy from "lucide-solid/icons/copy";
import ExternalLink from "lucide-solid/icons/external-link";
import FolderOpen from "lucide-solid/icons/folder-open";
import Trash from "lucide-solid/icons/trash";
import X from "lucide-solid/icons/x";
import { t, type TranslationKey } from "../i18n";
import type {
  Activity,
  BlockerView,
  LeftoverView,
  ProfileRule,
  UnmanagedView,
  UpToDateView,
  UpdateView,
} from "../types";
import {
  activityTooltip,
  cliCommandForUpdate,
  displayVersion,
  formatBytes,
  formatDateOnly,
  isPendingReboot,
  isSystemUpdate,
  keyOf,
  leftoverKindLabel,
  leftoverRiskLabel,
  providerChipClass,
  providerLabel,
  requiresRestart,
  resolveText,
  sourceLabel,
  upToDateKeyOf,
  versionBump,
} from "../utils";
import { AppTile } from "./AppTile";
import { ReleaseNotes } from "./ReleaseNotes";

export type ResolvedInspector =
  | { kind: "update"; item: UpdateView }
  | { kind: "skipped"; item: UpdateView }
  | { kind: "upToDate"; item: UpToDateView }
  | { kind: "unmanaged"; item: UnmanagedView }
  | { kind: "leftover"; item: LeftoverView }
  | { kind: "activity"; item: Activity }
  | null;

export function Inspector(props: {
  resolved: ResolvedInspector;
  openMobile: boolean;
  onCloseMobile: () => void;
  busy: boolean;
  blockers: BlockerView[];
  onCloseBlockers: (update: UpdateView) => void;
  uninstallBlocked?: boolean;
  cleanBlocked?: boolean;
  learning: string | null;
  updatesCount: number;
  upToDateCount: number;
  unmanagedCount: number;
  leftoversCount: number;
  leftoverBytes: number;
  providers: Array<[string, number]>;
  onInstallOne: (update: UpdateView) => void;
  onSkip: (update: UpdateView) => void;
  onRestoreSkipped: (update: UpdateView) => void;
  onUninstallKey: (key: string, name: string) => void;
  onFindSource: (name: string) => void;
  onRemoveRule: (rule: ProfileRule) => void;
  onCleanLeftover: (item: LeftoverView) => void;
  onRevealPath: (path: string) => void;
  onOpenUrl: (url: string) => void;
}) {
  const [copiedKey, setCopiedKey] = createSignal<string | null>(null);

  function copyValue(id: string, value: string) {
    void navigator.clipboard?.writeText(value);
    setCopiedKey(id);
    setTimeout(() => {
      if (copiedKey() === id) setCopiedKey(null);
    }, 1400);
  }

  const kicker = () => {
    const item = props.resolved;
    if (!item) return t("inspector.kicker.overview");
    switch (item.kind) {
      case "update":
        return t("inspector.kicker.update");
      case "skipped":
        return t("inspector.kicker.skipped");
      case "upToDate":
        return t("inspector.kicker.upToDate");
      case "unmanaged":
        return t("inspector.kicker.unmanaged");
      case "leftover":
        return t("inspector.kicker.leftover");
      case "activity":
        return t("inspector.kicker.activity");
    }
  };

  const bumpLabel = (bump: "major" | "minor" | "patch") =>
    t(`update.bump.${bump}` as TranslationKey);

  return (
    <aside
      class={`inspector${props.openMobile ? " open" : ""}`}
      aria-label={t("inspector.aria")}
    >
      <div class="inspector-head">
        <span class="inspector-kicker">{kicker()}</span>
        <button
          class="icon-btn inspector-close"
          type="button"
          aria-label={t("inspector.close")}
          onClick={props.onCloseMobile}
        >
          <X class="icon-svg" aria-hidden="true" />
        </button>
      </div>

      <div class="inspector-scroll">
        <Show
          when={props.resolved}
          keyed
          fallback={
            <>
              <div class="overview-grid">
                <div class="stat-card">
                  <span class={`stat-value${props.updatesCount > 0 ? " accent" : " fresh"}`}>
                    {props.updatesCount}
                  </span>
                  <span class="stat-label">{t("inspector.stat.pending")}</span>
                </div>
                <div class="stat-card">
                  <span class="stat-value fresh">{props.upToDateCount}</span>
                  <span class="stat-label">{t("inspector.stat.upToDate")}</span>
                </div>
                <div class="stat-card">
                  <span class="stat-value">
                    {props.leftoverBytes > 0
                      ? formatBytes(props.leftoverBytes)
                      : props.leftoversCount}
                  </span>
                  <span class="stat-label">{t("inspector.stat.reclaimable")}</span>
                </div>
                <div class="stat-card">
                  <span class="stat-value">{props.unmanagedCount}</span>
                  <span class="stat-label">{t("inspector.stat.noSource")}</span>
                </div>
              </div>
              <Show when={props.providers.length > 0}>
                <div class="meta-section">
                  <span class="meta-heading">{t("inspector.activeProviders")}</span>
                  <div class="inspector-chips">
                    <For each={props.providers}>
                      {([provider, count]) => (
                        <span class={providerChipClass(provider)}>
                          {provider} · {count}
                        </span>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </>
          }
        >
          {(current) => {
            if (current.kind === "update" || current.kind === "skipped") {
              const update = current.item;
              const isSkipped = current.kind === "skipped";
              const isSystem = isSystemUpdate(update);
              const pendingReboot = isPendingReboot(update);
              const restartRequired = requiresRestart(update);
              const bump = versionBump(update.version, update.available);
              const cli = cliCommandForUpdate(update);
              const key = keyOf(update);
              const hasRawDiff =
                (update.version && displayVersion(update.version) !== update.version) ||
                displayVersion(update.available) !== update.available;

              return (
                <>
                  <div class="inspector-hero">
                    <AppTile name={update.name} icon={update.icon} size="lg" />
                    <div class="inspector-hero-text">
                      <span class="inspector-title">{update.name}</span>
                      <Show when={update.publisher}>
                        {(pub) => <span class="inspector-publisher">{pub()}</span>}
                      </Show>
                      <div class="inspector-chips">
                        <span class={providerChipClass(update.provider)}>
                          {providerLabel(update)}
                        </span>
                        <Show when={bump}>
                          {(kind) => (
                            <span class={`chip${kind() === "major" ? " warn" : " accent"}`}>
                              {bumpLabel(kind())}
                            </span>
                          )}
                        </Show>
                        <Show when={pendingReboot}>
                          <span class="chip warn">{t("update.restartPending")}</span>
                        </Show>
                        <Show when={restartRequired}>
                          <span class="chip">{t("update.restartRequired")}</span>
                        </Show>
                      </div>
                    </div>
                  </div>

                  <div class="version-card">
                    <div class="version-card-row">
                      <div class="version-card-block">
                        <span class="version-card-label">{t("inspector.installed")}</span>
                        <span class="version-card-value" title={update.version ?? undefined}>
                          {displayVersion(update.version)}
                        </span>
                        <Show when={update.currentReleased}>
                          {(date) => <span class="ver-date">{date()}</span>}
                        </Show>
                      </div>
                      <span class="ver-arrow">
                        <ArrowRight class="icon-svg" aria-hidden="true" />
                      </span>
                      <div class="version-card-block right">
                        <span class="version-card-label">{t("inspector.available")}</span>
                        <span
                          class={`version-card-value${bump === "major" ? " major" : " accent"}`}
                          title={update.available}
                        >
                          {displayVersion(update.available)}
                        </span>
                        <Show when={update.availableReleased}>
                          {(date) => <span class="ver-date">{date()}</span>}
                        </Show>
                      </div>
                    </div>
                  </div>

                  <Show when={pendingReboot}>
                    <div class="notes-card warn">
                      <span class="notes-content">{t("inspector.restartPendingNote")}</span>
                    </div>
                  </Show>
                  <Show when={restartRequired}>
                    <div class="notes-card">
                      <span class="notes-content">{t("inspector.restartRequiredNote")}</span>
                    </div>
                  </Show>
                  <Show when={update.requiredBy && update.requiredBy.length > 0}>
                    <div class="notes-card">
                      <span class="notes-content">
                        {t("inspector.dependencyOf", {
                          names: (update.requiredBy ?? []).join(", "),
                        })}
                      </span>
                    </div>
                  </Show>

                  <Show when={props.blockers.length > 0}>
                    <div class="meta-section">
                      <span class="meta-heading">{t("inspector.blockers")}</span>
                      <div class="notes-card warn blocker-card">
                        <span class="notes-content">
                          {props.blockers
                            .map((blocker) =>
                              t("banner.blockerPid", { name: blocker.name, pid: blocker.pid }),
                            )
                            .join(", ")}
                        </span>
                        <span class="settings-line muted">{t("inspector.blockersHint")}</span>
                        <button
                          class="btn btn-sm"
                          type="button"
                          disabled={props.busy}
                          onClick={() => props.onCloseBlockers(update)}
                        >
                          {t("banner.closeRetry")}
                        </button>
                      </div>
                    </div>
                  </Show>

                  <Show when={update.releaseNotes || update.releaseUrl}>
                    <div class="meta-section">
                      <span class="meta-heading">{t("inspector.releaseNotes")}</span>
                      <div class="notes-card">
                        <Show
                          when={update.releaseNotes}
                          fallback={
                            <span class="settings-line muted">
                              {t("inspector.noInlineNotes")}
                            </span>
                          }
                        >
                          {(notes) => (
                            <ReleaseNotes text={notes()} onOpenUrl={props.onOpenUrl} />
                          )}
                        </Show>
                        <Show when={update.releaseUrl}>
                          {(url) => (
                            <button
                              class="btn btn-sm"
                              type="button"
                              onClick={() => props.onOpenUrl(url())}
                            >
                              <span class="btn-icon">
                                <ExternalLink class="icon-svg" aria-hidden="true" />
                              </span>
                              {t("inspector.openReleasePage")}
                            </button>
                          )}
                        </Show>
                      </div>
                    </div>
                  </Show>

                  <div class="inspector-actions">
                    <Show
                      when={isSkipped}
                      fallback={
                        <>
                          <button
                            class="btn btn-primary"
                            type="button"
                            disabled={props.busy || pendingReboot}
                            onClick={() => props.onInstallOne(update)}
                          >
                            {pendingReboot ? t("update.restartPending") : t("inspector.updateNow")}
                          </button>
                          <Show when={!isSystem}>
                            <button
                              class="btn"
                              type="button"
                              disabled={props.busy}
                              onClick={() => props.onSkip(update)}
                            >
                              {t("update.skip")}
                            </button>
                          </Show>
                        </>
                      }
                    >
                      <button
                        class="btn btn-primary"
                        type="button"
                        disabled={props.busy}
                        onClick={() => props.onRestoreSkipped(update)}
                      >
                        {t("inspector.restoreUpdate")}
                      </button>
                    </Show>
                    <Show when={update.profileRule}>
                      {(rule) => (
                        <button
                          class="btn"
                          type="button"
                          disabled={props.busy}
                          onClick={() => props.onRemoveRule(rule())}
                        >
                          {t("inspector.removeSourceRule")}
                        </button>
                      )}
                    </Show>
                    <Show when={!isSystem}>
                      <button
                        class="btn btn-danger-ghost"
                        type="button"
                        aria-label={t("inspector.uninstallAria", { name: update.name })}
                        disabled={props.uninstallBlocked ?? props.busy}
                        title={
                          (props.uninstallBlocked ?? props.busy)
                            ? t("operation.blocked")
                            : undefined
                        }
                        onClick={() => props.onUninstallKey(key, update.name)}
                      >
                        <span class="btn-icon">
                          <Trash class="icon-svg" aria-hidden="true" />
                        </span>
                        {t("inspector.uninstall")}
                      </button>
                    </Show>
                  </div>

                  <div class="meta-section">
                    <span class="meta-heading">{t("inspector.packageMetadata")}</span>
                    <div class="meta-table">
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.packageId")}</span>
                        <span class="meta-val mono">
                          {update.package}
                          <button
                            class="meta-link-btn"
                            type="button"
                            aria-label={t("inspector.copyPackageId")}
                            onClick={() => copyValue("pkg", update.package)}
                          >
                            <span class="btn-icon">
                              <Show when={copiedKey() === "pkg"} fallback={<Copy class="icon-svg" />}>
                                <Check class="icon-svg" />
                              </Show>
                            </span>
                          </button>
                        </span>
                      </div>
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.source")}</span>
                        <span class="meta-val">
                          {providerLabel(update)}
                          {sourceLabel(update) ? ` · ${sourceLabel(update)}` : ""}
                        </span>
                      </div>
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.installedDate")}</span>
                        <span class="meta-val">{update.installDate ?? t("inspector.unknown")}</span>
                      </div>
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.lastUpdated")}</span>
                        <span class="meta-val">
                          {update.lastUpdated != null
                            ? formatDateOnly(update.lastUpdated)
                            : t("inspector.unknown")}
                        </span>
                      </div>
                      <Show when={update.installSource}>
                        {(src) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.discovered")}</span>
                            <span class="meta-val">{src()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={update.bundleId}>
                        {(bid) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.bundleId")}</span>
                            <span class="meta-val mono">{bid()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={update.installPath}>
                        {(path) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.location")}</span>
                            <span class="meta-val mono">
                              {path()}
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.revealInFileManager")}
                                onClick={() => props.onRevealPath(path())}
                              >
                                <span class="btn-icon">
                                  <FolderOpen class="icon-svg" aria-hidden="true" />
                                </span>
                              </button>
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.copyLocation")}
                                onClick={() => copyValue("location", path())}
                              >
                                <span class="btn-icon">
                                  <Show
                                    when={copiedKey() === "location"}
                                    fallback={<Copy class="icon-svg" />}
                                  >
                                    <Check class="icon-svg" />
                                  </Show>
                                </span>
                              </button>
                            </span>
                          </div>
                        )}
                      </Show>
                      <Show when={hasRawDiff}>
                        <div class="meta-row">
                          <span class="meta-key">{t("inspector.rawVersions")}</span>
                          <span class="meta-val mono">
                            {update.version ?? "—"} → {update.available}
                          </span>
                        </div>
                      </Show>
                      <Show when={update.versionEvidence}>
                        {(evidence) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.versionEvidence")}</span>
                            <span class="meta-val mono">
                              {`${evidence().installedSource ?? "unknown"} -> ${evidence().offeredSource}`}
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.copyVersionEvidence")}
                                onClick={() =>
                                  copyValue(
                                    "evidence",
                                    `${evidence().installedSource ?? "unknown"} -> ${evidence().offeredSource}`,
                                  )
                                }
                              >
                                <span class="btn-icon">
                                  <Show
                                    when={copiedKey() === "evidence"}
                                    fallback={<Copy class="icon-svg" />}
                                  >
                                    <Check class="icon-svg" />
                                  </Show>
                                </span>
                              </button>
                            </span>
                          </div>
                        )}
                      </Show>
                    </div>
                  </div>

                  <Show when={update.plan}>
                    {(plan) => (
                      <div class="meta-section">
                        <span class="meta-heading">{t("inspector.execution")}</span>
                        <Show
                          when={plan().command}
                          fallback={
                            <div class="notes-card">
                              <span class="notes-content">
                                {resolveText(plan().mechanism, plan().mechanism.fallback)}
                              </span>
                            </div>
                          }
                        >
                          {(cmd) => (
                            <div class="cli-box">
                              <span class="cli-code" title={cmd()}>
                                {cmd()}
                              </span>
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.copyCommand")}
                                onClick={() => copyValue("underlying", cmd())}
                              >
                                <span class="btn-icon">
                                  <Show
                                    when={copiedKey() === "underlying"}
                                    fallback={<Copy class="icon-svg" />}
                                  >
                                    <Check class="icon-svg" />
                                  </Show>
                                </span>
                                {copiedKey() === "underlying"
                                  ? t("common.copied")
                                  : t("common.copy")}
                              </button>
                            </div>
                          )}
                        </Show>
                        <Show when={plan().requiresAdmin || plan().verification.length > 0}>
                          <div class="meta-table">
                            <Show when={plan().requiresAdmin}>
                              <div class="meta-row">
                                <span class="meta-key">{t("inspector.elevation")}</span>
                                <span class="meta-val">
                                  <span class="chip warn">{t("inspector.adminRequired")}</span>
                                </span>
                              </div>
                            </Show>
                            <Show when={plan().verification.length > 0}>
                              <div class="meta-row">
                                <span class="meta-key">{t("inspector.verification")}</span>
                                <span class="meta-val">
                                  {plan()
                                    .verification.map((item) => resolveText(item, item.fallback))
                                    .join(" · ")}
                                </span>
                              </div>
                            </Show>
                          </div>
                        </Show>
                      </div>
                    )}
                  </Show>

                  <div class="meta-section">
                    <span class="meta-heading">{t("inspector.cliEquivalent")}</span>
                    <div class="cli-box">
                      <span class="cli-code" title={cli}>
                        {cli}
                      </span>
                      <button
                        class="meta-link-btn"
                        type="button"
                        aria-label={t("inspector.copyCli")}
                        onClick={() => copyValue("cli", cli)}
                      >
                        <span class="btn-icon">
                          <Show when={copiedKey() === "cli"} fallback={<Copy class="icon-svg" />}>
                            <Check class="icon-svg" />
                          </Show>
                        </span>
                        {copiedKey() === "cli" ? t("common.copied") : t("common.copy")}
                      </button>
                    </div>
                  </div>


                </>
              );
            }

            if (current.kind === "upToDate") {
              const app = current.item;
              const key = upToDateKeyOf(app);
              return (
                <>
                  <div class="inspector-hero">
                    <AppTile name={app.name} icon={app.icon} size="lg" />
                    <div class="inspector-hero-text">
                      <span class="inspector-title">{app.name}</span>
                      <Show when={app.publisher}>
                        {(pub) => <span class="inspector-publisher">{pub()}</span>}
                      </Show>
                      <div class="inspector-chips">
                        <span class={providerChipClass(app.provider)}>{app.provider}</span>
                        <span class="chip fresh">{t("inspector.upToDateChip")}</span>
                      </div>
                    </div>
                  </div>

                  <div class="inspector-actions">
                    <Show when={app.profileRule}>
                      {(rule) => (
                        <button
                          class="btn"
                          type="button"
                          disabled={props.busy}
                          onClick={() => props.onRemoveRule(rule())}
                        >
                          {t("inspector.removeSourceRule")}
                        </button>
                      )}
                    </Show>
                    <button
                      class="btn btn-danger-ghost"
                      type="button"
                      aria-label={t("inspector.uninstallAria", { name: app.name })}
                      disabled={props.uninstallBlocked ?? props.busy}
                      title={
                        (props.uninstallBlocked ?? props.busy)
                          ? t("operation.blocked")
                          : undefined
                      }
                      onClick={() => props.onUninstallKey(key, app.name)}
                    >
                      <span class="btn-icon">
                        <Trash class="icon-svg" aria-hidden="true" />
                      </span>
                      {t("inspector.uninstall")}
                    </button>
                  </div>

                  <div class="meta-section">
                    <span class="meta-heading">{t("inspector.details")}</span>
                    <div class="meta-table">
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.version")}</span>
                        <span class="meta-val mono">{displayVersion(app.version)}</span>
                      </div>
                      <Show when={app.versionSource}>
                        {(source) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.versionSource")}</span>
                            <span class="meta-val mono">{source()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={app.source}>
                        {(src) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.source")}</span>
                            <span class="meta-val mono">{src()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={app.installSource}>
                        {(src) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.discovered")}</span>
                            <span class="meta-val">{src()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={app.bundleId}>
                        {(bid) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.bundleId")}</span>
                            <span class="meta-val mono">{bid()}</span>
                          </div>
                        )}
                      </Show>
                      <Show when={app.installPath}>
                        {(path) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.location")}</span>
                            <span class="meta-val mono">
                              {path()}
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.revealInFileManager")}
                                onClick={() => props.onRevealPath(path())}
                              >
                                <span class="btn-icon">
                                  <FolderOpen class="icon-svg" aria-hidden="true" />
                                </span>
                              </button>
                            </span>
                          </div>
                        )}
                      </Show>
                    </div>
                  </div>
                </>
              );
            }

            if (current.kind === "unmanaged") {
              const app = current.item;
              return (
                <>
                  <div class="inspector-hero">
                    <AppTile name={app.name} icon={app.icon} size="lg" />
                    <div class="inspector-hero-text">
                      <span class="inspector-title">{app.name}</span>
                      <Show when={app.publisher}>
                        {(pub) => <span class="inspector-publisher">{pub()}</span>}
                      </Show>
                      <div class="inspector-chips">
                        <span class="chip warn">{t("inspector.noSourceChip")}</span>
                      </div>
                    </div>
                  </div>

                  <div class="inspector-actions">
                    <button
                      class="btn btn-primary"
                      type="button"
                      disabled={props.learning !== null || props.busy}
                      onClick={() => props.onFindSource(app.name)}
                    >
                      {props.learning === app.name
                        ? t("apps.searching")
                        : t("inspector.findUpdateSource")}
                    </button>
                    <Show when={app.uninstallable}>
                      <button
                        class="btn btn-danger-ghost"
                        type="button"
                        aria-label={t("inspector.uninstallAria", { name: app.name })}
                        disabled={props.uninstallBlocked ?? props.busy}
                        title={
                          (props.uninstallBlocked ?? props.busy)
                            ? t("operation.blocked")
                            : undefined
                        }
                        onClick={() => props.onUninstallKey(app.key ?? "", app.name)}
                      >
                        <span class="btn-icon">
                          <Trash class="icon-svg" aria-hidden="true" />
                        </span>
                        {t("inspector.uninstall")}
                      </button>
                    </Show>
                  </div>

                  <div class="meta-section">
                    <span class="meta-heading">{t("inspector.whyUnmanaged")}</span>
                    <div class="notes-card">
                      <span class="settings-line muted">
                        {resolveText(app.reasonMessage, app.reason)}
                      </span>
                    </div>
                  </div>

                  <Show when={app.version || app.installPath}>
                    <div class="meta-section">
                      <span class="meta-heading">{t("inspector.installation")}</span>
                      <div class="meta-table">
                        <Show when={app.version}>
                          {(ver) => (
                            <div class="meta-row">
                              <span class="meta-key">{t("inspector.version")}</span>
                              <span class="meta-val mono">{displayVersion(ver())}</span>
                            </div>
                          )}
                        </Show>
                        <Show when={app.installPath}>
                          {(path) => (
                            <div class="meta-row">
                              <span class="meta-key">{t("inspector.location")}</span>
                              <span class="meta-val mono">
                                {path()}
                                <button
                                  class="meta-link-btn"
                                  type="button"
                                  aria-label={t("inspector.revealInFileManager")}
                                  onClick={() => props.onRevealPath(path())}
                                >
                                  <span class="btn-icon">
                                    <FolderOpen class="icon-svg" aria-hidden="true" />
                                  </span>
                                </button>
                              </span>
                            </div>
                          )}
                        </Show>
                      </div>
                    </div>
                  </Show>
                </>
              );
            }

            if (current.kind === "leftover") {
              const item = current.item;
              return (
                <>
                  <div class="inspector-hero">
                    <AppTile name={item.name} size="lg" />
                    <div class="inspector-hero-text">
                      <span class="inspector-title">{item.name}</span>
                      <div class="inspector-chips">
                        <span class="chip">{leftoverKindLabel(item.kind)}</span>
                        <Show when={item.risk && item.risk !== "safe"}>
                          <span class="chip warn">{leftoverRiskLabel(item.risk ?? "")}</span>
                        </Show>
                      </div>
                    </div>
                  </div>

                  <div class="inspector-actions">
                    <button
                      class="btn btn-danger"
                      type="button"
                      disabled={props.cleanBlocked ?? props.busy}
                      title={
                        (props.cleanBlocked ?? props.busy) ? t("operation.blocked") : undefined
                      }
                      onClick={() => props.onCleanLeftover(item)}
                    >
                      {t("inspector.cleanLeftover")}
                    </button>
                  </div>

                  <div class="meta-section">
                    <span class="meta-heading">{t("inspector.evidence")}</span>
                    <div class="meta-table">
                      <Show when={item.sizeBytes}>
                        {(size) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.size")}</span>
                            <span class="meta-val mono">{formatBytes(size())}</span>
                          </div>
                        )}
                      </Show>
                      <div class="meta-row">
                        <span class="meta-key">{t("inspector.detail")}</span>
                        <span class="meta-val">
                          {resolveText(item.detailMessage, item.detail)}
                        </span>
                      </div>
                      <Show when={item.reason}>
                        {(reason) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.reason")}</span>
                            <span class="meta-val">
                              {resolveText(item.reasonMessage, reason())}
                            </span>
                          </div>
                        )}
                      </Show>
                      <Show when={item.path}>
                        {(path) => (
                          <div class="meta-row">
                            <span class="meta-key">{t("inspector.path")}</span>
                            <span class="meta-val mono">
                              {path()}
                              <button
                                class="meta-link-btn"
                                type="button"
                                aria-label={t("inspector.revealInFileManager")}
                                onClick={() => props.onRevealPath(path())}
                              >
                                <span class="btn-icon">
                                  <FolderOpen class="icon-svg" aria-hidden="true" />
                                </span>
                              </button>
                            </span>
                          </div>
                        )}
                      </Show>
                    </div>
                  </div>
                </>
              );
            }

            const item = current.item;
            return (
              <>
                <div class="inspector-hero">
                  <AppTile name={item.name} size="lg" />
                  <div class="inspector-hero-text">
                    <span class="inspector-title">{item.name}</span>
                    <div class="inspector-chips">
                      <span class={`chip ${item.ok ? "fresh" : "danger"}`}>
                        {item.ok ? t("inspector.succeeded") : t("inspector.failed")}
                      </span>
                    </div>
                  </div>
                </div>
                <div class="meta-section">
                  <span class="meta-heading">{t("inspector.details")}</span>
                  <div class="notes-card">
                    <div class="notes-content">{activityTooltip(item)}</div>
                  </div>
                </div>
              </>
            );
          }}
        </Show>
      </div>
    </aside>
  );
}
