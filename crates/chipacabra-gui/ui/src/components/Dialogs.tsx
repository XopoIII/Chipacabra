import { For, Show, createSignal } from "solid-js";
import Check from "lucide-solid/icons/check";
import CircleArrowUp from "lucide-solid/icons/circle-arrow-up";
import CircleHelp from "lucide-solid/icons/circle-question-mark";
import Copy from "lucide-solid/icons/copy";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import Monitor from "lucide-solid/icons/monitor";
import Moon from "lucide-solid/icons/moon";
import Star from "lucide-solid/icons/star";
import Sun from "lucide-solid/icons/sun";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import {
  SUPPORTED_LOCALES,
  locale,
  localeNativeName,
  normalizedSystemLocale,
  systemLocaleTag,
  t,
  tMessage,
  type LanguagePreference,
  type TranslationKey,
} from "../i18n";
import type {
  BatchPlanItem,
  CheckProgress,
  CliUpdateInfo,
  DeviceLogin,
  DoctorCheck,
  DoctorFixReport,
  GistSummary,
  GithubStatus,
  IconColor,
  PackageCandidate,
  SourceCandidate,
  SourceDialogState,
  ConflictPick,
  SyncConflict,
  SyncInfo,
  TextMessage,
  ThemeMode,
  SelfUpdateInfo,
  SelfUpdateProgress,
  TouchIdStatus,
  UninstallPlan,
} from "../types";
import {
  formatBytes,
  formatResetTime,
  packageKey,
  plural,
  progressLabel,
  providerDisplayName,
  resolveText,
  touchIdNeedsFullDiskAccess,
} from "../utils";
import { BrandMark } from "./BrandMark";
import { ReleaseNotes } from "./ReleaseNotes";

export function WslProgressDialog(props: {
  open: boolean;
  checking: boolean;
  progress: CheckProgress;
  stages: CheckProgress[];
  error: string | null;
  onClose: () => void;
}) {
  return (
    <Show when={props.open}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("wslDialog.aria")}
        onClick={(event) => {
          if (event.target === event.currentTarget) props.onClose();
        }}
      >
        <div class="modal-card compact">
          <div class="modal-head">
            <div>
              <div class="modal-title">
                {props.checking
                  ? t("wslDialog.checking")
                  : props.error
                    ? t("wslDialog.failed")
                    : t("wslDialog.finished")}
              </div>
              <div class="modal-subtitle">{t("wslDialog.subtitle")}</div>
            </div>
          </div>
          <div class="modal-body">
            <div class="scan-head">
              <span class="scan-stage-label">{progressLabel(props.progress)}</span>
              <span class="scan-percent">{props.progress.percent}%</span>
            </div>
            <div
              class="progress-track"
              role="progressbar"
              aria-label={t("wslDialog.progressAria")}
              aria-valuemin="0"
              aria-valuemax="100"
              aria-valuenow={props.progress.percent}
            >
              <span class="progress-fill" style={{ width: `${props.progress.percent}%` }} />
            </div>
            <Show when={props.error}>
              {(message) => (
                <div class="notice error">
                  <span class="notice-icon">
                    <TriangleAlert class="icon-svg" aria-hidden="true" />
                  </span>
                  <span class="notice-body">
                    <span class="notice-title">{t("wslDialog.errorTitle")}</span>
                    <span class="notice-text">{message()}</span>
                  </span>
                </div>
              )}
            </Show>
            <Show when={props.stages.length > 0}>
              <div class="scan-log">
                <For each={props.stages}>
                  {(stage, index) => (
                    <div
                      class={`scan-log-row${
                        props.checking && index() === props.stages.length - 1 ? " active" : ""
                      }`}
                    >
                      <span>{progressLabel(stage)}</span>
                      <span class="mono">{stage.percent}%</span>
                    </div>
                  )}
                </For>
              </div>
            </Show>
          </div>
          <div class="modal-footer">
            <button class="btn" type="button" onClick={props.onClose}>
              {t("common.close")}
            </button>
          </div>
        </div>
      </div>
    </Show>
  );
}

export function SettingsDialog(props: {
  open: boolean;
  theme: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  iconColor: IconColor;
  onIconColorChange: (color: IconColor) => void;
  closeToTray: boolean;
  minimizeToTray: boolean;
  onCloseToTrayChange: (enabled: boolean) => void;
  onMinimizeToTrayChange: (enabled: boolean) => void;
  language: LanguagePreference;
  onLanguageChange: (language: LanguagePreference) => void;
  githubStatus: GithubStatus | null;
  githubError: string | null;
  githubBusy: boolean;
  githubLogin: DeviceLogin | null;
  githubTokenInput: string;
  githubTokenOpen: boolean;
  onTokenInput: (val: string) => void;
  onToggleTokenOpen: () => void;
  onStartLogin: () => void;
  onCancelLogin: () => void;
  onOpenBrowser: (url: string) => void;
  onSaveToken: () => void;
  onLogout: () => void;
  syncInfo: SyncInfo | null;
  syncBusy: boolean;
  syncMessage: string | null;
  syncConflicts: SyncConflict[];
  syncConfirmDelete: boolean;
  gistInput: string;
  gists: GistSummary[];
  touchId: TouchIdStatus | null;
  touchIdBusy: boolean;
  touchIdError: string | null;
  onEnableTouchId: () => void;
  onOpenFullDiskAccess: () => void;
  onGistInput: (val: string) => void;
  onRefreshGists: () => void;
  onUseGist: (id: string) => void;
  onEnableSync: () => void;
  onLinkGist: () => void;
  onSyncNow: () => void;
  onResolveConflicts: (picks: ConflictPick[]) => void;
  onDisconnectSync: () => void;
  onRequestDeleteSync: (val: boolean) => void;
  onDeleteSync: () => void;
  selfUpdate: SelfUpdateInfo | null;
  selfUpdateBusy: boolean;
  selfUpdateMessage: string | null;
  selfUpdateError: string | null;
  selfUpdateProgress: SelfUpdateProgress | null;
  onCheckSelfUpdate: () => void;
  onInstallSelfUpdate: () => void;
  cliUpdate: CliUpdateInfo | null;
  cliUpdateBusy: boolean;
  cliUpdateMessage: string | null;
  cliUpdateError: string | null;
  cliUpdateProgress: SelfUpdateProgress | null;
  onCheckCliUpdate: () => void;
  onInstallCliUpdate: () => void;
  ignoredProviders: Set<string>;
  availableProviders: string[];
  onToggleIgnoredProvider: (provider: string) => void;
  onClose: () => void;
}) {
  const systemLanguageHint = () => {
    const normalized = normalizedSystemLocale();
    return normalized
      ? t("settings.systemLanguage", { language: localeNativeName(normalized) })
      : t("settings.systemLanguageUnsupported", { language: systemLocaleTag() });
  };
  const [codeCopied, setCodeCopied] = createSignal(false);
  const copyCode = (code: string) => {
    void navigator.clipboard?.writeText(code);
    setCodeCopied(true);
    setTimeout(() => setCodeCopied(false), 1400);
  };
  const downloadProgressText = (progress: SelfUpdateProgress) => {
    if (progress.total != null && progress.total > 0) {
      const percent = Math.min(100, Math.round((progress.downloaded / progress.total) * 100));
      return t("selfUpdate.progress", {
        percent,
        downloaded: formatBytes(progress.downloaded),
        total: formatBytes(progress.total),
      });
    }
    return t("selfUpdate.progressUnknown", {
      downloaded: formatBytes(progress.downloaded),
    });
  };

  return (
    <Show when={props.open}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("settings.aria")}
        onClick={(event) => {
          if (event.target === event.currentTarget) props.onClose();
        }}
      >
        <div class="modal-card">
          <div class="modal-head">
            <div>
              <div class="modal-title">{t("settings.title")}</div>
              <div class="modal-subtitle">{t("settings.subtitle")}</div>
            </div>
          </div>

          <div class="modal-body">
            <section class="settings-card">
              <div class="settings-title">{t("settings.appearance")}</div>
              <div class="segmented" role="radiogroup" aria-label={t("settings.colorThemeAria")}>
                <For
                  each={[
                    { mode: "system" as const, label: t("settings.themeSystem") },
                    { mode: "dark" as const, label: t("settings.themeDark") },
                    { mode: "light" as const, label: t("settings.themeLight") },
                  ]}
                >
                  {(entry) => (
                    <button
                      class={`segment-btn${props.theme === entry.mode ? " active" : ""}`}
                      type="button"
                      role="radio"
                      aria-checked={props.theme === entry.mode ? "true" : "false"}
                      onClick={() => props.onThemeChange(entry.mode)}
                    >
                      <span class="btn-icon">
                        {entry.mode === "system" ? (
                          <Monitor class="icon-svg" aria-hidden="true" />
                        ) : entry.mode === "dark" ? (
                          <Moon class="icon-svg" aria-hidden="true" />
                        ) : (
                          <Sun class="icon-svg" aria-hidden="true" />
                        )}
                      </span>
                      {entry.label}
                    </button>
                  )}
                </For>
              </div>
              <div class="settings-subtitle">{t("settings.iconColor")}</div>
              <div class="icon-color-row">
                <span class="icon-color-preview" aria-hidden="true">
                  <BrandMark color={props.iconColor} size={30} badge />
                </span>
                <div
                  class="segmented icon-color-picker"
                  role="radiogroup"
                  aria-label={t("settings.iconColorAria")}
                >
                  <For
                    each={[
                      { color: "auto" as const, label: t("settings.iconColorAuto"), swatch: "currentColor" },
                      { color: "mint" as const, label: t("settings.iconColorMint"), swatch: "#38d9a9" },
                      { color: "coral" as const, label: t("settings.iconColorCoral"), swatch: "#e06c58" },
                      { color: "blue" as const, label: t("settings.iconColorBlue"), swatch: "#61afef" },
                    ]}
                  >
                    {(entry) => (
                      <button
                        class={`segment-btn${props.iconColor === entry.color ? " active" : ""}`}
                        type="button"
                        role="radio"
                        aria-checked={props.iconColor === entry.color ? "true" : "false"}
                        onClick={() => props.onIconColorChange(entry.color)}
                      >
                        <span
                          class={`icon-swatch${entry.color === "auto" ? " auto" : ""}`}
                          style={entry.color === "auto" ? undefined : { background: entry.swatch }}
                          aria-hidden="true"
                        />
                        {entry.label}
                      </button>
                    )}
                  </For>
                </div>
              </div>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.windowTray")}</div>
              <p class="settings-line muted">{t("settings.windowTrayHint")}</p>
              <div class="tray-option-list">
                <label class="ignored-source-row">
                  <input
                    type="checkbox"
                    checked={props.closeToTray}
                    onChange={(event) => props.onCloseToTrayChange(event.currentTarget.checked)}
                  />
                  <span>{t("settings.closeToTray")}</span>
                </label>
                <p class="settings-line muted">{t("settings.closeToTrayHint")}</p>
                <label class="ignored-source-row">
                  <input
                    type="checkbox"
                    checked={props.minimizeToTray}
                    onChange={(event) =>
                      props.onMinimizeToTrayChange(event.currentTarget.checked)
                    }
                  />
                  <span>{t("settings.minimizeToTray")}</span>
                </label>
                <p class="settings-line muted">{t("settings.minimizeToTrayHint")}</p>
              </div>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.language")}</div>
              <div class="field-row">
                <select
                  class="text-input"
                  aria-label={t("settings.languageAria")}
                  value={props.language}
                  onChange={(event) =>
                    props.onLanguageChange(event.currentTarget.value as LanguagePreference)
                  }
                >
                  <option value="system">{t("settings.languageSystem")}</option>
                  <For each={SUPPORTED_LOCALES}>
                    {(code) => <option value={code}>{localeNativeName(code)}</option>}
                  </For>
                </select>
              </div>
              <p class="settings-line muted">{systemLanguageHint()}</p>
            </section>

            <Show when={props.touchId?.available}>
              <section class="settings-card">
                <div class="settings-title">{t("settings.touchId")}</div>
                <Show
                  when={props.touchId?.enabled}
                  fallback={
                    <>
                      <p class="settings-line muted">{t("settings.touchIdOff")}</p>
                      <div class="settings-actions">
                        <button
                          class="btn"
                          type="button"
                          disabled={props.touchIdBusy}
                          onClick={props.onEnableTouchId}
                        >
                          {props.touchIdBusy
                            ? t("settings.waiting")
                            : t("settings.enableTouchId")}
                        </button>
                      </div>
                    </>
                  }
                >
                  <p class="settings-line muted">{t("settings.touchIdOn")}</p>
                </Show>
                <Show when={props.touchIdError}>
                  {(error) => {
                    const needsAccess = () => touchIdNeedsFullDiskAccess(error());
                    return (
                      <>
                        <p class="settings-line settings-error">
                          {needsAccess()
                            ? t("settings.touchIdFullDiskAccess")
                            : error()}
                        </p>
                        <Show when={needsAccess()}>
                          <div class="settings-actions">
                            <button
                              class="btn btn-sm"
                              type="button"
                              onClick={props.onOpenFullDiskAccess}
                            >
                              {t("settings.openFullDiskAccess")}
                            </button>
                          </div>
                        </Show>
                      </>
                    );
                  }}
                </Show>
              </section>
            </Show>

            <section class="settings-card">
              <div class="settings-title">{t("settings.github")}</div>
              <Show
                when={props.githubStatus}
                fallback={
                  <p class="settings-line muted">
                    {props.githubError ?? t("settings.loadingGithub")}
                  </p>
                }
              >
                {(status) => (
                  <Show
                    when={status().authenticated}
                    fallback={
                      <p class="settings-line muted">
                        {status().error
                          ? t("settings.tokenError", { error: status().error ?? "" })
                          : t("settings.notSignedIn")}
                      </p>
                    }
                  >
                    <p class="settings-line">
                      {t("settings.signedInPrefix")} <strong>@{status().login}</strong>{" "}
                      {t("settings.signedInSuffix", { source: status().source ?? "token" })}
                    </p>
                    <Show when={status().remaining != null && status().rateLimit != null}>
                      <p class="settings-line muted mono">
                        {t("settings.apiQuota", {
                          remaining: status().remaining ?? 0,
                          limit: status().rateLimit ?? 0,
                          reset: formatResetTime(status().resetAt),
                        })}
                      </p>
                    </Show>
                  </Show>
                )}
              </Show>

              <Show when={props.githubError}>
                {(err) => (
                  <ul class="settings-error-list">
                    <For each={err().split("\n").filter((line) => line.trim() !== "")}>
                      {(line) => <li>{line}</li>}
                    </For>
                  </ul>
                )}
              </Show>

              <Show when={props.githubLogin}>
                {(login) => (
                  <div class="source-preview">
                    <p class="settings-line">
                      {t("settings.enterCodePrefix")}{" "}
                      <strong class="device-code">{login().userCode}</strong>{" "}
                      {t("settings.enterCodeSuffix")}
                    </p>
                    <div class="settings-actions">
                      <button
                        class="btn"
                        type="button"
                        onClick={() => props.onOpenBrowser(login().verificationUri)}
                      >
                        {t("settings.openGithub")}
                      </button>
                      <button
                        class="btn"
                        type="button"
                        aria-label={t("settings.copyCode")}
                        onClick={() => copyCode(login().userCode)}
                      >
                        <span class="btn-icon">
                          <Show when={codeCopied()} fallback={<Copy class="icon-svg" aria-hidden="true" />}>
                            <Check class="icon-svg" aria-hidden="true" />
                          </Show>
                        </span>
                        {codeCopied() ? t("common.copied") : t("settings.copyCode")}
                      </button>
                      <span class="settings-line muted mono">{login().verificationUri}</span>
                    </div>
                  </div>
                )}
              </Show>

              <div class="settings-actions">
                <button
                  class="btn"
                  type="button"
                  disabled={props.githubBusy}
                  onClick={props.onStartLogin}
                >
                  {props.githubBusy ? t("settings.waiting") : t("settings.signInGithub")}
                </button>
                <button
                  class="btn"
                  type="button"
                  disabled={props.githubBusy}
                  onClick={props.onToggleTokenOpen}
                >
                  {t("settings.usePat")}
                </button>
                <Show when={props.githubStatus?.authenticated}>
                  <button
                    class="btn btn-ghost"
                    type="button"
                    disabled={props.githubBusy}
                    onClick={props.onLogout}
                  >
                    {t("settings.signOut")}
                  </button>
                </Show>
                <Show when={props.githubLogin && props.githubBusy}>
                  <button class="btn btn-ghost" type="button" onClick={props.onCancelLogin}>
                    {t("settings.cancelLogin")}
                  </button>
                </Show>
              </div>

              <Show when={props.githubTokenOpen}>
                <div class="field-row">
                  <input
                    class="text-input"
                    type="password"
                    placeholder={t("settings.tokenPlaceholder")}
                    value={props.githubTokenInput}
                    onInput={(event) => props.onTokenInput(event.currentTarget.value)}
                  />
                  <button
                    class="btn"
                    type="button"
                    disabled={props.githubBusy || props.githubTokenInput.trim() === ""}
                    onClick={props.onSaveToken}
                  >
                    {t("settings.saveToken")}
                  </button>
                </div>
              </Show>

              <p class="settings-line muted">{t("settings.tokensNote")}</p>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.syncTitle")}</div>
              <Show
                when={props.syncInfo?.gistId}
                fallback={
                  <>
                    <p class="settings-line muted">{t("settings.syncNotEnabled")}</p>
                    <div class="settings-actions">
                      <button
                        class="btn"
                        type="button"
                        disabled={props.syncBusy}
                        onClick={props.onEnableSync}
                      >
                        {props.syncBusy ? t("settings.syncing") : t("settings.enableSync")}
                      </button>
                    </div>
                    <div class="field-row">
                      <input
                        class="text-input"
                        type="text"
                        placeholder={t("settings.gistPlaceholder")}
                        value={props.gistInput}
                        onInput={(event) => props.onGistInput(event.currentTarget.value)}
                      />
                      <button
                        class="btn"
                        type="button"
                        disabled={props.syncBusy || props.gistInput.trim() === ""}
                        onClick={props.onLinkGist}
                      >
                        {t("settings.linkGist")}
                      </button>
                    </div>
                  </>
                }
              >
                {(gistId) => (
                  <>
                    <p class="settings-line">
                      {t("settings.connectedGist")} <strong class="mono">{gistId()}</strong>
                    </p>
                    <Show when={props.syncInfo?.lastSync}>
                      {(last) => (
                        <p class="settings-line muted">
                          {t("settings.lastSync", {
                            date: new Date(last().at * 1000).toLocaleString(locale()),
                            added: last().added,
                            updated: last().updated,
                            removed: last().removed,
                            rules: last().rules,
                          })}
                        </p>
                      )}
                    </Show>
                    <div class="settings-actions">
                      <button
                        class="btn"
                        type="button"
                        disabled={props.syncBusy}
                        onClick={props.onSyncNow}
                      >
                        {props.syncBusy ? t("settings.syncing") : t("settings.syncNow")}
                      </button>
                      <button
                        class="btn"
                        type="button"
                        disabled={props.syncBusy}
                        onClick={props.onDisconnectSync}
                      >
                        {t("settings.disconnect")}
                      </button>
                      <Show
                        when={props.syncConfirmDelete}
                        fallback={
                          <button
                            class="btn btn-danger-ghost"
                            type="button"
                            disabled={props.syncBusy}
                            onClick={() => props.onRequestDeleteSync(true)}
                          >
                            {t("settings.deleteGist")}
                          </button>
                        }
                      >
                        <button
                          class="btn btn-danger"
                          type="button"
                          disabled={props.syncBusy}
                          onClick={props.onDeleteSync}
                        >
                          {t("settings.confirmDelete")}
                        </button>
                        <button
                          class="btn btn-ghost"
                          type="button"
                          disabled={props.syncBusy}
                          onClick={() => props.onRequestDeleteSync(false)}
                        >
                          {t("common.cancel")}
                        </button>
                      </Show>
                    </div>
                  </>
                )}
              </Show>
              <Show when={props.syncConflicts.length > 0}>
                <div class="sync-conflicts">
                  <p class="settings-line sync-conflicts-title">
                    {t("settings.syncConflictsTitle")}
                  </p>
                  <p class="settings-line muted">{t("settings.syncConflictsHint")}</p>
                  <For each={props.syncConflicts}>
                    {(conflict) => (
                      <div class="sync-conflict">
                        <span class="sync-conflict-detail">{conflict.detail}</span>
                        <div class="settings-actions">
                          <button
                            class="btn btn-sm"
                            type="button"
                            disabled={props.syncBusy}
                            onClick={() =>
                              props.onResolveConflicts([{ conflict, side: "local" }])
                            }
                          >
                            {t("settings.keepLocal")}
                          </button>
                          <button
                            class="btn btn-sm"
                            type="button"
                            disabled={props.syncBusy}
                            onClick={() =>
                              props.onResolveConflicts([{ conflict, side: "remote" }])
                            }
                          >
                            {t("settings.takeRemote")}
                          </button>
                        </div>
                      </div>
                    )}
                  </For>
                  <div class="settings-actions">
                    <button
                      class="btn btn-sm"
                      type="button"
                      disabled={props.syncBusy}
                      onClick={() =>
                        props.onResolveConflicts(
                          props.syncConflicts.map((conflict) => ({
                            conflict,
                            side: "local" as const,
                          })),
                        )
                      }
                    >
                      {t("settings.keepAllLocal")}
                    </button>
                    <button
                      class="btn btn-sm"
                      type="button"
                      disabled={props.syncBusy}
                      onClick={() =>
                        props.onResolveConflicts(
                          props.syncConflicts.map((conflict) => ({
                            conflict,
                            side: "remote" as const,
                          })),
                        )
                      }
                    >
                      {t("settings.takeAllRemote")}
                    </button>
                  </div>
                </div>
              </Show>
              <Show when={props.syncMessage}>
                {(msg) => <p class="settings-line muted">{msg()}</p>}
              </Show>
              <Show when={props.githubStatus?.authenticated}>
                <div class="gist-list-head">
                  <span class="settings-line muted">{t("settings.availableGists")}</span>
                  <button
                    class="btn btn-sm"
                    type="button"
                    disabled={props.syncBusy}
                    onClick={props.onRefreshGists}
                  >
                    {t("settings.refreshGists")}
                  </button>
                </div>
                <Show
                  when={props.gists.length > 0}
                  fallback={<p class="settings-line muted">{t("settings.noGists")}</p>}
                >
                  <div class="gist-list">
                    <For each={props.gists}>
                      {(gist) => (
                        <div class="gist-row">
                          <div class="gist-info">
                            <span class="gist-id mono">{gist.id}</span>
                            <span class="gist-meta muted">
                              {gist.description ?? t("settings.gistDefaultDescription")}
                              <Show when={gist.updatedAt}>
                                {(updated) => (
                                  <span> · {new Date(updated()).toLocaleString(locale())}</span>
                                )}
                              </Show>
                            </span>
                          </div>
                          <button
                            class="btn btn-sm"
                            type="button"
                            disabled={props.syncBusy || props.syncInfo?.gistId === gist.id}
                            onClick={() => props.onUseGist(gist.id)}
                          >
                            {props.syncInfo?.gistId === gist.id
                              ? t("settings.currentGist")
                              : t("settings.useGist")}
                          </button>
                        </div>
                      )}
                    </For>
                  </div>
                </Show>
              </Show>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.ignoredSources")}</div>
              <p class="settings-line muted">{t("settings.ignoredSourcesHint")}</p>
              <Show
                when={props.availableProviders.length > 0}
                fallback={
                  <p class="settings-line muted">{t("settings.ignoredSourcesEmpty")}</p>
                }
              >
                <div class="ignored-source-list">
                  <For each={props.availableProviders}>
                    {(provider) => {
                      const key = provider.toLowerCase();
                      return (
                        <label class="ignored-source-row">
                          <input
                            type="checkbox"
                            checked={props.ignoredProviders.has(key)}
                            onChange={() => props.onToggleIgnoredProvider(provider)}
                          />
                          <span>{providerDisplayName(provider)}</span>
                        </label>
                      );
                    }}
                  </For>
                </div>
              </Show>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.selfUpdateTitle")}</div>
              <p class="settings-line muted">{t("settings.selfUpdateHint")}</p>
              <Show when={props.selfUpdate}>
                {(update) => (
                  <div class="settings-line">
                    <strong>v{update().version}</strong>{" "}
                    {update().notes ? `— ${update().notes}` : ""}
                  </div>
                )}
              </Show>
              <Show when={props.selfUpdateBusy && props.selfUpdateProgress}>
                {(progress) => (
                  <p class="settings-line muted">{downloadProgressText(progress())}</p>
                )}
              </Show>
              <Show when={props.selfUpdateMessage}>
                {(message) => <p class="settings-line muted">{message()}</p>}
              </Show>
              <Show when={props.selfUpdateError}>
                {(error) => <p class="settings-line settings-error">{error()}</p>}
              </Show>
              <div class="settings-actions">
                <button
                  class="btn"
                  type="button"
                  disabled={props.selfUpdateBusy}
                  onClick={props.onCheckSelfUpdate}
                >
                  {props.selfUpdateBusy ? t("settings.waiting") : t("settings.checkSelfUpdate")}
                </button>
                <Show when={props.selfUpdate}>
                  <button
                    class="btn"
                    type="button"
                    disabled={props.selfUpdateBusy}
                    onClick={props.onInstallSelfUpdate}
                  >
                    {t("settings.installSelfUpdate")}
                  </button>
                </Show>
              </div>
            </section>

            <section class="settings-card">
              <div class="settings-title">{t("settings.cliUpdateTitle")}</div>
              <p class="settings-line muted">{t("settings.cliUpdateHint")}</p>
              <Show when={props.cliUpdate}>
                {(update) => (
                  <div class="settings-line">
                    <strong>
                      {t("settings.cliUpdateVersions", {
                        current: update().currentVersion,
                        version: update().version,
                      })}
                    </strong>
                    <div class="settings-line muted mono">{update().path}</div>
                  </div>
                )}
              </Show>
              <Show when={props.cliUpdateBusy && props.cliUpdateProgress}>
                {(progress) => (
                  <p class="settings-line muted">{downloadProgressText(progress())}</p>
                )}
              </Show>
              <Show when={props.cliUpdateMessage}>
                {(message) => <p class="settings-line muted">{message()}</p>}
              </Show>
              <Show when={props.cliUpdateError}>
                {(error) => <p class="settings-line settings-error">{error()}</p>}
              </Show>
              <div class="settings-actions">
                <button
                  class="btn"
                  type="button"
                  disabled={props.cliUpdateBusy}
                  onClick={props.onCheckCliUpdate}
                >
                  {props.cliUpdateBusy
                    ? t("settings.waiting")
                    : t("settings.checkCliUpdate")}
                </button>
                <Show when={props.cliUpdate}>
                  <button
                    class="btn"
                    type="button"
                    disabled={props.cliUpdateBusy}
                    onClick={props.onInstallCliUpdate}
                  >
                    {t("settings.installCliUpdate")}
                  </button>
                </Show>
              </div>
            </section>
          </div>

          <div class="modal-footer">
            <button class="btn" type="button" onClick={props.onClose}>
              {t("common.close")}
            </button>
          </div>
        </div>
      </div>
    </Show>
  );
}

export function DoctorDialog(props: {
  open: boolean;
  checks: DoctorCheck[];
  fixing: boolean;
  fixReport: DoctorFixReport | null;
  fixError: string | null;
  onFixAll: () => void;
  onOpenSettings: () => void;
  onRefresh: () => void;
  onClose: () => void;
}) {
  const hasIssues = () => props.checks.some((check) => check.status !== "ok");

  return (
    <Show when={props.open}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("doctor.aria")}
        onClick={(event) => {
          if (event.target === event.currentTarget) props.onClose();
        }}
      >
        <div class="modal-card compact">
          <div class="modal-head">
            <div>
              <div class="modal-title">{t("doctor.title")}</div>
              <div class="modal-subtitle">{t("doctor.subtitle")}</div>
            </div>
          </div>
          <div class="modal-body">
            <Show when={props.fixError}>
              {(err) => (
                <div class="notice error">
                  <span class="notice-icon">
                    <TriangleAlert class="icon-svg" aria-hidden="true" />
                  </span>
                  <span class="notice-body">
                    <span class="notice-title">{t("doctor.fixErrorTitle")}</span>
                    <span class="notice-text">{err()}</span>
                  </span>
                </div>
              )}
            </Show>

            <Show when={props.fixReport}>
              {(report) => (
                <>
                  <Show when={report().fixed.length > 0}>
                    <div class="notice ok">
                      <span class="notice-icon">
                        <Check class="icon-svg" aria-hidden="true" />
                      </span>
                      <span class="notice-body">
                        <span class="notice-title">{t("doctor.fixedTitle")}</span>
                        <For each={report().fixed}>
                          {(line, index) => (
                            <span class="notice-text">
                              {resolveText(report().fixedMessages?.[index()], line)}
                            </span>
                          )}
                        </For>
                      </span>
                    </div>
                  </Show>
                  <Show when={report().manual.length > 0}>
                    <div class="notice warning">
                      <span class="notice-icon">
                        <CircleHelp class="icon-svg" aria-hidden="true" />
                      </span>
                      <span class="notice-body">
                        <span class="notice-title">{t("doctor.manualTitle")}</span>
                        <For each={report().manual}>
                          {(line, index) => (
                            <span class="notice-text">
                              {resolveText(report().manualMessages?.[index()], line)}
                            </span>
                          )}
                        </For>
                        <Show when={report().openSettings}>
                          <div class="settings-actions">
                            <button
                              class="btn btn-sm"
                              type="button"
                              onClick={props.onOpenSettings}
                            >
                              {t("doctor.openGithubSettings")}
                            </button>
                          </div>
                        </Show>
                      </span>
                    </div>
                  </Show>
                  <Show when={report().failed.length > 0}>
                    <div class="notice error">
                      <span class="notice-icon">
                        <TriangleAlert class="icon-svg" aria-hidden="true" />
                      </span>
                      <span class="notice-body">
                        <span class="notice-title">{t("doctor.failedTitle")}</span>
                        <For each={report().failed}>
                          {(line, index) => (
                            <span class="notice-text">
                              {resolveText(report().failedMessages?.[index()], line)}
                            </span>
                          )}
                        </For>
                      </span>
                    </div>
                  </Show>
                </>
              )}
            </Show>

            <For each={props.checks}>
              {(check) => (
                <div class={`doctor-row ${check.status}`}>
                  <span class="doctor-icon">
                    {check.status === "fail" ? (
                      <TriangleAlert class="icon-svg" aria-hidden="true" />
                    ) : check.status === "warn" ? (
                      <CircleHelp class="icon-svg" aria-hidden="true" />
                    ) : (
                      <Check class="icon-svg" aria-hidden="true" />
                    )}
                  </span>
                  <span class="doctor-text">
                    <span class="doctor-label">
                      {resolveText(check.labelMessage, check.label)}
                    </span>
                    <span class="doctor-detail">
                      {resolveText(check.detailMessage, check.detail)}
                    </span>
                  </span>
                </div>
              )}
            </For>
          </div>
          <div class="modal-footer">
            <Show when={hasIssues()}>
              <button
                class="btn btn-primary modal-footer-spacer"
                type="button"
                disabled={props.fixing}
                onClick={props.onFixAll}
              >
                <Show when={props.fixing} fallback={t("doctor.fixAll")}>
                  <span class="spinner" aria-hidden="true">
                    <LoaderCircle class="icon-svg" />
                  </span>
                  {t("doctor.fixing")}
                </Show>
              </button>
            </Show>
            <button
              class="btn"
              type="button"
              disabled={props.fixing}
              onClick={props.onRefresh}
            >
              {t("doctor.checkAgain")}
            </button>
            <button
              class="btn"
              type="button"
              disabled={props.fixing}
              onClick={props.onClose}
            >
              {t("common.close")}
            </button>
          </div>
        </div>
      </div>
    </Show>
  );
}

function joinMetadata(parts: Array<string | null | undefined>, emptyText: string): string {
  const filtered = parts.filter((part): part is string => Boolean(part));
  return filtered.length > 0 ? filtered.join(" · ") : emptyText;
}

export function SourceDialog(props: {
  state: SourceDialogState;
  previewLoading: boolean;
  adding: boolean;
  onManualUrlChange: (url: string) => void;
  onPreviewManual: () => void;
  onSelectPackage: (candidate: PackageCandidate) => void;
  onSelectCandidate: (candidate: SourceCandidate) => void;
  onAssetChange: (asset: string) => void;
  onAdd: () => void;
  onRemoveRule: () => void;
  onClose: () => void;
}) {
  const selectedPackage = () =>
    props.state.packages.find(
      (candidate) => packageKey(candidate) === props.state.selectedPackage,
    );

  const confidenceLabel = (level: string | null | undefined) =>
    t(`source.confidence.${level ?? "low"}` as TranslationKey);

  return (
    <Show when={props.state.open}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("source.aria", { name: props.state.name })}
        onClick={(event) => {
          if (event.target === event.currentTarget) props.onClose();
        }}
      >
        <div class="modal-card">
          <div class="modal-head">
            <div>
              <div class="modal-title">{t("source.title", { name: props.state.name })}</div>
              <div class="modal-subtitle">{t("source.subtitle")}</div>
            </div>
          </div>

          <div class="modal-body">
            <div class="field-row">
              <input
                class="text-input"
                type="text"
                placeholder={t("source.placeholder")}
                value={props.state.manualUrl}
                onInput={(event) => props.onManualUrlChange(event.currentTarget.value)}
              />
              <button
                class="btn"
                type="button"
                disabled={props.previewLoading}
                onClick={props.onPreviewManual}
              >
                {t("source.checkLink")}
              </button>
            </div>

            <Show when={props.state.packages.length > 0}>
              <div class="meta-heading">{t("source.packageManagers")}</div>
              <div class="candidate-list">
                <For each={props.state.packages}>
                  {(candidate) => (
                    <button
                      class={`candidate-card${
                        props.state.selectedPackage === packageKey(candidate) ? " selected" : ""
                      }`}
                      type="button"
                      onClick={() => props.onSelectPackage(candidate)}
                    >
                      <span class="candidate-head">
                        <span class="candidate-name">{candidate.name}</span>
                        <span class="chip fam-system">{candidate.source}</span>
                      </span>
                      <span class="candidate-meta mono">
                        {candidate.id}
                        {candidate.version ? ` · ${candidate.version}` : ""}
                      </span>
                    </button>
                  )}
                </For>
              </div>
            </Show>

            <div class="meta-heading">{t("source.githubRepos")}</div>
            <Show
              when={props.state.candidates.length > 0}
              fallback={<p class="settings-line muted">{t("source.noRepos")}</p>}
            >
              <div class="candidate-list">
                <For each={props.state.candidates}>
                  {(candidate) => (
                    <button
                      class={`candidate-card${
                        props.state.selected === candidate.fullName ? " selected" : ""
                      }`}
                      type="button"
                      disabled={props.previewLoading}
                      onClick={() => props.onSelectCandidate(candidate)}
                    >
                      <span class="candidate-head">
                        <span class="candidate-name mono">{candidate.fullName}</span>
                        <span class="candidate-stars">
                          <Star class="icon-svg" aria-hidden="true" />
                          {candidate.stars}
                        </span>
                      </span>
                      <Show when={candidate.score != null}>
                        <span class="candidate-meta">
                          {t("source.confidence", {
                            level: confidenceLabel(candidate.confidenceLevel),
                            score: candidate.score ?? 0,
                          })}
                        </span>
                      </Show>
                      <Show when={candidate.description}>
                        <span class="candidate-desc">{candidate.description}</span>
                      </Show>
                      <span class="candidate-meta">
                        {joinMetadata(
                          [
                            candidate.language,
                            candidate.pushedAt?.slice(0, 10),
                            candidate.archived ? t("source.archived") : null,
                            candidate.fork ? t("source.fork") : null,
                          ],
                          t("source.noMetadata"),
                        )}
                      </span>
                    </button>
                  )}
                </For>
              </div>
            </Show>

            <Show when={props.previewLoading}>
              <p class="settings-line muted">{t("source.checkingRepo")}</p>
            </Show>

            <Show when={props.state.error}>
              {(err) => (
                <div class="notice error">
                  <span class="notice-text">{err()}</span>
                </div>
              )}
            </Show>

            <Show when={selectedPackage()}>
              {(candidate) => (
                <div class="source-preview">
                  <div class="candidate-name mono">{candidate().id}</div>
                  <div class="candidate-meta">
                    {candidate().source} · {candidate().name}
                    {candidate().version ? ` · ${candidate().version}` : ""}
                  </div>
                </div>
              )}
            </Show>

            <Show when={props.state.preview}>
              {(preview) => (
                <div class="source-preview">
                  <Show when={preview().existing}>
                    <div class="notice">
                      <span class="notice-text">
                        {t("source.existingRule", {
                          provider: preview().provider,
                          id: preview().existingRuleId ?? preview().id,
                        })}
                      </span>
                      <button
                        class="btn btn-sm"
                        type="button"
                        disabled={props.adding}
                        onClick={props.onRemoveRule}
                      >
                        {t("source.removeRule")}
                      </button>
                    </div>
                  </Show>
                  <div class="candidate-meta">
                    {preview().confidenceSource === "package"
                      ? t("source.confidenceSource.package", { provider: preview().provider })
                      : preview().confidenceSource === "metadata"
                        ? t("source.confidenceSource.metadata")
                        : preview().confidence != null
                          ? t("source.confidence", {
                              level: confidenceLabel(preview().confidenceLevel),
                              score: preview().confidence ?? 0,
                            })
                          : t("source.confidenceSource.manual")}
                  </div>
                  <Show when={preview().repo}>
                    {(repo) => (
                      <>
                        <div class="candidate-name mono">{repo().fullName}</div>
                        <Show when={repo().description}>
                          <p class="settings-line muted">{repo().description}</p>
                        </Show>
                        <div class="candidate-meta">
                          {repo().latestTag
                            ? t("source.latestRelease", {
                                tag: repo().latestTag ?? "",
                                released: repo().latestReleased
                                  ? t("source.latestReleaseDate", {
                                      date: repo().latestReleased ?? "",
                                    })
                                  : "",
                              })
                            : t("source.noPublishedRelease")}
                        </div>
                        <div class="candidate-meta mono">
                          {repo().selectedAsset
                            ? t("source.installer", { asset: repo().selectedAsset ?? "" })
                            : t("source.noAsset")}
                        </div>
                        <Show when={repo().compatibleAssets.length > 0}>
                          <label class="field-label">
                            <span>{t("source.installerAsset")}</span>
                            <select
                              class="text-input"
                              value={props.state.asset}
                              onChange={(event) =>
                                props.onAssetChange(event.currentTarget.value)
                              }
                            >
                              <option value="">{t("source.assetAutomatic")}</option>
                              <For each={repo().compatibleAssets}>
                                {(asset) => <option value={asset}>{asset}</option>}
                              </For>
                            </select>
                          </label>
                        </Show>
                        <Show when={repo().warning}>
                          {(warning) => <p class="plan-note warn">{warning()}</p>}
                        </Show>
                      </>
                    )}
                  </Show>
                  <Show when={preview().installedVersion || preview().offeredVersion}>
                    <div class="candidate-meta mono">
                      {preview().installedVersion
                        ? t("source.installedVersion", {
                            version: preview().installedVersion ?? "",
                          })
                        : null}
                      {preview().installedVersion && preview().offeredVersion ? " · " : null}
                      {preview().offeredVersion
                        ? t("source.offeredVersion", {
                            version: preview().offeredVersion ?? "",
                          })
                        : null}
                    </div>
                  </Show>
                  <div class="meta-heading">{t("source.verificationPlan")}</div>
                  <div class="source-preview">
                    <div class="candidate-meta">
                      {resolveText(preview().plan.mechanism, preview().plan.mechanism.fallback)}
                    </div>
                    <Show when={preview().plan.command}>
                      {(command) => <div class="candidate-meta mono">{command()}</div>}
                    </Show>
                    <div class="candidate-meta">
                      {preview()
                        .plan.verification.map((item) => resolveText(item, item.fallback))
                        .join(" · ")}
                    </div>
                    <Show when={preview().plan.requiresAdmin}>
                      <div class="candidate-meta">{t("source.requiresAdmin")}</div>
                    </Show>
                  </div>
                </div>
              )}
            </Show>
          </div>

          <div class="modal-footer">
            <button class="btn btn-ghost" type="button" onClick={props.onClose}>
              {t("common.cancel")}
            </button>
            <button
              class="btn btn-primary"
              type="button"
              disabled={
                props.adding ||
                props.previewLoading ||
                (!props.state.selectedPackage && !props.state.preview?.repo?.selectedAsset)
              }
              onClick={props.onAdd}
            >
              {props.adding ? t("source.adding") : t("source.add")}
            </button>
          </div>
        </div>
      </div>
    </Show>
  );
}

export function UninstallDialog(props: {
  pending: { key: string; plan: UninstallPlan } | null;
  selectedIds: Set<string>;
  busy: boolean;
  onToggleItem: (id: string) => void;
  onToggleAll: (plan: UninstallPlan) => void;
  onConfirm: (plan: UninstallPlan, key: string) => void;
  onClose: () => void;
}) {
  return (
    <Show when={props.pending}>
      {(pending) => {
        const plan = () => pending().plan;
        const allSelected = () =>
          plan().items.every((item) => props.selectedIds.has(item.id));
        const planNote = (note: string, index: number): string => {
          const message: TextMessage | undefined = plan().noteMessages?.[index];
          return message ? tMessage(message, note) : note;
        };
        return (
          <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            aria-label={t("uninstall.aria")}
          >
            <div class="modal-card">
              <div class="modal-head">
                <div>
                  <div class="modal-title">
                    {t("uninstall.title", { name: plan().name })}
                  </div>
                  <div class="modal-subtitle mono">
                    {plan().method === "manual"
                      ? t("uninstall.appBundle")
                      : resolveText(plan().methodMessage, plan().method)}
                    {plan().bundlePath ? ` · ${plan().bundlePath}` : ""}
                  </div>
                </div>
              </div>

              <div class="modal-body">
                <Show when={plan().command}>
                  {(cmd) => (
                    <div class="cli-box">
                      <span class="cli-code" title={cmd()}>
                        {cmd()}
                      </span>
                    </div>
                  )}
                </Show>

                <Show
                  when={plan().items.length > 0}
                  fallback={
                    plan().autoCleanup || plan().notes.length === 0 ? (
                      <p class="plan-note">
                        {plan().autoCleanup
                          ? t("uninstall.autoCleanup")
                          : t("uninstall.noLeftovers")}
                      </p>
                    ) : null
                  }
                >
                  <div class="section-bar">
                    <span class="section-label">
                      {plural(plan().items.length, "uninstall.leftoversFound")}
                    </span>
                    <button
                      class="btn btn-sm"
                      type="button"
                      disabled={props.busy}
                      onClick={() => props.onToggleAll(plan())}
                    >
                      {allSelected() ? t("uninstall.clear") : t("uninstall.selectAll")}
                    </button>
                  </div>
                  <div class="plan-list">
                    <For each={plan().items}>
                      {(item) => (
                        <label class={`plan-item${item.risky ? " risky" : ""}`}>
                          <input
                            type="checkbox"
                            checked={props.selectedIds.has(item.id)}
                            disabled={props.busy}
                            onChange={() => props.onToggleItem(item.id)}
                          />
                          <span class="plan-item-body">
                            <span class="plan-item-head">
                              <span class="plan-item-label">
                                {resolveText(item.labelMessage, item.label)}
                              </span>
                              <Show when={item.requiresAdmin}>
                                <span class="chip">{t("common.admin")}</span>
                              </Show>
                              <Show when={item.risky}>
                                <span class="chip warn">{t("common.shared")}</span>
                              </Show>
                              <span class="plan-item-size">{formatBytes(item.size)}</span>
                            </span>
                            <span class="plan-item-path" title={item.path ?? item.id}>
                              {item.path ?? item.id}
                            </span>
                            <Show when={item.note}>
                              {(note) => (
                                <span class="plan-note">
                                  {resolveText(item.noteMessage, note())}
                                </span>
                              )}
                            </Show>
                          </span>
                        </label>
                      )}
                    </For>
                  </div>
                </Show>

                <For each={plan().notes}>
                  {(note, index) => <p class="plan-note">{planNote(note, index())}</p>}
                </For>

                <Show when={plan().adminRequired && props.selectedIds.size > 0}>
                  <p class="plan-note warn">{t("uninstall.adminNote")}</p>
                </Show>
              </div>

              <div class="modal-footer">
                <button
                  class="btn btn-ghost"
                  type="button"
                  disabled={props.busy}
                  onClick={props.onClose}
                >
                  {t("common.cancel")}
                </button>
                <button
                  class="btn btn-danger"
                  type="button"
                  disabled={props.busy}
                  onClick={() => props.onConfirm(plan(), pending().key)}
                >
                  {t("inspector.uninstall")}
                </button>
              </div>
            </div>
          </div>
        );
      }}
    </Show>
  );
}

export function BatchUninstallDialog(props: {
  pending: BatchPlanItem[] | null;
  selections: Record<string, string[]>;
  busy: boolean;
  onToggleItem: (key: string, id: string) => void;
  onToggleAll: (key: string, plan: UninstallPlan) => void;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const pending = () => props.pending ?? [];
  const isWsl = (plan: UninstallPlan) => Boolean(plan.bundlePath?.startsWith("WSL "));
  const planNote = (plan: UninstallPlan, note: string, index: number): string => {
    const message: TextMessage | undefined = plan.noteMessages?.[index];
    return message ? tMessage(message, note) : note;
  };
  return (
    <Show when={props.pending && props.pending.length > 0}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("uninstall.batchAria")}
        onClick={(event) => {
          if (event.target === event.currentTarget) props.onClose();
        }}
      >
        <div class="modal-card">
          <div class="modal-head">
            <div>
              <div class="modal-title">
                {t("uninstall.batchTitle", { count: pending().length })}
              </div>
            </div>
          </div>
          <div class="modal-body">
            <For each={pending()}>
              {(entry) => {
                const plan = () => entry.plan;
                const selected = () => props.selections[entry.key] ?? [];
                const allSelected = () =>
                  plan().items.length > 0 &&
                  plan().items.every((item) => selected().includes(item.id));
                return (
                  <div class="group-card">
                    <div class="group-head">
                      <span class="group-toggle">
                        <span class="group-title">{plan().name}</span>
                        <Show when={plan().adminRequired}>
                          <span class="chip">{t("common.admin")}</span>
                        </Show>
                      </span>
                    </div>
                    <div class="group-body">
                      <div class="modal-subtitle mono">
                        {resolveText(plan().methodMessage, plan().method)}
                        {plan().bundlePath ? ` · ${plan().bundlePath}` : ""}
                      </div>
                      <Show when={plan().command}>
                        {(cmd) => (
                          <div class="cli-box">
                            <span class="cli-code" title={cmd()}>
                              {cmd()}
                            </span>
                          </div>
                        )}
                      </Show>
                      <Show when={isWsl(plan())}>
                        <p class="plan-note">{t("uninstall.batchWslNote")}</p>
                      </Show>
                      <Show when={plan().items.length > 0}>
                        <div class="section-bar">
                          <span class="section-label">
                            {plural(plan().items.length, "uninstall.leftoversFound")}
                          </span>
                          <button
                            class="btn btn-sm"
                            type="button"
                            disabled={props.busy}
                            onClick={() => props.onToggleAll(entry.key, plan())}
                          >
                            {allSelected() ? t("uninstall.clear") : t("uninstall.selectAll")}
                          </button>
                        </div>
                        <div class="plan-list">
                          <For each={plan().items}>
                            {(item) => (
                              <label class={`plan-item${item.risky ? " risky" : ""}`}>
                                <input
                                  type="checkbox"
                                  checked={selected().includes(item.id)}
                                  disabled={props.busy}
                                  onChange={() => props.onToggleItem(entry.key, item.id)}
                                />
                                <span class="plan-item-body">
                                  <span class="plan-item-head">
                                    <span class="plan-item-label">
                                      {resolveText(item.labelMessage, item.label)}
                                    </span>
                                    <Show when={item.requiresAdmin}>
                                      <span class="chip">{t("common.admin")}</span>
                                    </Show>
                                    <Show when={item.risky}>
                                      <span class="chip warn">{t("common.shared")}</span>
                                    </Show>
                                    <span class="plan-item-size">{formatBytes(item.size)}</span>
                                  </span>
                                  <span class="plan-item-path" title={item.path ?? item.id}>
                                    {item.path ?? item.id}
                                  </span>
                                </span>
                              </label>
                            )}
                          </For>
                        </div>
                      </Show>
                      <For each={plan().notes}>
                        {(note, index) => (
                          <p class="plan-note">{planNote(plan(), note, index())}</p>
                        )}
                      </For>
                    </div>
                  </div>
                );
              }}
            </For>
            <p class="plan-note warn">{t("uninstall.batchAdminNote")}</p>
          </div>
          <div class="modal-footer">
            <button
              class="btn btn-ghost"
              type="button"
              disabled={props.busy}
              onClick={props.onClose}
            >
              {t("common.cancel")}
            </button>
            <button
              class="btn btn-danger"
              type="button"
              disabled={props.busy}
              onClick={props.onConfirm}
            >
              {t("uninstall.batchConfirm", { count: pending().length })}
            </button>
          </div>
        </div>
      </div>
    </Show>
  );
}

export function SelfUpdateDialog(props: {
  open: boolean;
  selfUpdate: SelfUpdateInfo | null;
  cliUpdate: CliUpdateInfo | null;
  busy: boolean;
  progress: SelfUpdateProgress | null;
  error: string | null;
  message: string | null;
  onInstall: () => void;
  onOpenUrl: (url: string) => void;
  onClose: () => void;
}) {
  const targetVersion = () => props.selfUpdate?.version ?? props.cliUpdate?.version ?? "";
  const willRestart = () => Boolean(props.selfUpdate);
  const progressPercent = () => {
    const p = props.progress;
    if (!p) return null;
    if (p.stage === "installing") return 100;
    if (p.total != null && p.total > 0) {
      return Math.min(100, Math.round((p.downloaded / p.total) * 100));
    }
    return null;
  };
  const stageLabel = () => {
    const p = props.progress;
    if (!p) return t("updateDialog.installing");
    const prefix = p.source === "cli" ? t("updateDialog.stageCli") : t("updateDialog.stageApp");
    if (p.stage === "installing") {
      return `${prefix} ${t("updateDialog.installingPhase")}`;
    }
    if (p.total != null && p.total > 0) {
      const percent = Math.min(100, Math.round((p.downloaded / p.total) * 100));
      return `${prefix} ${t("selfUpdate.progress", {
        percent,
        downloaded: formatBytes(p.downloaded),
        total: formatBytes(p.total),
      })}`;
    }
    return `${prefix} ${t("selfUpdate.progressUnknown", {
      downloaded: formatBytes(p.downloaded),
    })}`;
  };

  return (
    <Show when={props.open}>
      <div
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label={t("updateDialog.aria")}
        onClick={(event) => {
          if (event.target === event.currentTarget && !props.busy) props.onClose();
        }}
      >
        <div class="modal-card compact self-update-modal">
          <div class="modal-head">
            <div class="self-update-head-row">
              <span class="self-update-head-icon" aria-hidden="true">
                <CircleArrowUp class="icon-svg" />
              </span>
              <div>
                <div class="modal-title">
                  {t("updateDialog.title", { version: targetVersion() })}
                </div>
                <div class="modal-subtitle">{t("updateDialog.subtitle")}</div>
              </div>
            </div>
          </div>

          <div class="modal-body">
            <div class="self-update-components">
              <div class="self-update-section-label">{t("updateDialog.components")}</div>
              <Show when={props.selfUpdate}>
                {(app) => (
                  <div class="self-update-component">
                    <span class="self-update-component-name">
                      {t("updateDialog.appComponent")}
                    </span>
                    <span class="mono self-update-component-ver">
                      v{app().currentVersion} → v{app().version}
                    </span>
                  </div>
                )}
              </Show>
              <Show when={props.cliUpdate}>
                {(cli) => (
                  <div class="self-update-component">
                    <span class="self-update-component-info">
                      <span class="self-update-component-name">
                        {t("updateDialog.cliComponent")}
                      </span>
                      <span class="self-update-component-path mono">{cli().path}</span>
                    </span>
                    <span class="mono self-update-component-ver">
                      v{cli().currentVersion} → v{cli().version}
                    </span>
                  </div>
                )}
              </Show>
            </div>

            <Show when={props.selfUpdate?.notes?.trim()}>
              {(notes) => (
                <div class="self-update-notes-wrap">
                  <div class="self-update-section-label">{t("updateDialog.notes")}</div>
                  <div class="self-update-notes">
                    <ReleaseNotes text={notes()} onOpenUrl={props.onOpenUrl} />
                  </div>
                </div>
              )}
            </Show>

            <Show when={props.busy}>
              <div class="self-update-progress-box">
                <div class="scan-head">
                  <span class="scan-stage-label">{stageLabel()}</span>
                  <Show when={progressPercent() !== null}>
                    <span class="scan-percent">{progressPercent()}%</span>
                  </Show>
                </div>
                <div
                  class="progress-track"
                  role="progressbar"
                  aria-valuemin="0"
                  aria-valuemax="100"
                  aria-valuenow={progressPercent() ?? 0}
                >
                  <span
                    class="progress-fill"
                    style={{ width: `${progressPercent() ?? 35}%` }}
                  />
                </div>
              </div>
            </Show>

            <Show when={props.message && !props.busy}>
              {(msg) => <p class="settings-line muted">{msg()}</p>}
            </Show>

            <Show when={props.error}>
              {(err) => (
                <div class="notice error">
                  <span class="notice-icon">
                    <TriangleAlert class="icon-svg" aria-hidden="true" />
                  </span>
                  <span class="notice-body">
                    <span class="notice-text">{err()}</span>
                  </span>
                </div>
              )}
            </Show>
          </div>

          <div class="modal-footer">
            <button
              class="btn btn-ghost"
              type="button"
              disabled={props.busy}
              onClick={props.onClose}
            >
              {t("common.close")}
            </button>
            <Show when={props.selfUpdate || props.cliUpdate}>
              <button
                class="btn btn-primary"
                type="button"
                disabled={props.busy}
                onClick={props.onInstall}
              >
                {props.busy
                  ? t("updateDialog.installing")
                  : props.error
                    ? t("updateDialog.retry")
                    : willRestart()
                      ? t("updateDialog.installRestart")
                      : t("updateDialog.install")}
              </button>
            </Show>
          </div>
        </div>
      </div>
    </Show>
  );
}
