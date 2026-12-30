import { For, Show, createSignal } from "solid-js";
import Check from "lucide-solid/icons/check";
import Copy from "lucide-solid/icons/copy";
import { t } from "../../i18n";
import type { DeviceLogin, GithubStatus } from "../../types";
import { formatResetTime } from "../../utils";
import type { SettingsDialogProps } from "./settingsTypes";

type GithubProps = Pick<
  SettingsDialogProps,
  | "githubStatus"
  | "githubError"
  | "githubBusy"
  | "githubLogin"
  | "githubTokenInput"
  | "githubTokenOpen"
  | "onTokenInput"
  | "onToggleTokenOpen"
  | "onStartLogin"
  | "onCancelLogin"
  | "onOpenBrowser"
  | "onSaveToken"
  | "onLogout"
>;

function hasQuota(status: GithubStatus): boolean {
  return (
    status.remaining !== null &&
    status.remaining !== undefined &&
    status.rateLimit !== null &&
    status.rateLimit !== undefined
  );
}

function GithubStatusBlock(props: { status: GithubStatus | null; error: string | null }) {
  return (
    <Show
      when={props.status}
      fallback={<p class="settings-line muted">{props.error ?? t("settings.loadingGithub")}</p>}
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
          <Show when={hasQuota(status())}>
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
  );
}

function GithubErrorList(props: { error: string }) {
  return (
    <ul class="settings-error-list">
      <For each={props.error.split("\n").filter((line) => line.trim() !== "")}>
        {(line) => <li>{line}</li>}
      </For>
    </ul>
  );
}

function GithubLoginPreview(props: {
  login: DeviceLogin;
  codeCopied: boolean;
  onCopyCode: (code: string) => void;
  onOpenBrowser: (url: string) => void;
}) {
  return (
    <div class="source-preview">
      <p class="settings-line">
        {t("settings.enterCodePrefix")} <strong class="device-code">{props.login.userCode}</strong>{" "}
        {t("settings.enterCodeSuffix")}
      </p>
      <div class="settings-actions">
        <button
          class="btn"
          type="button"
          onClick={() => props.onOpenBrowser(props.login.verificationUri)}
        >
          {t("settings.openGithub")}
        </button>
        <button
          class="btn"
          type="button"
          aria-label={t("settings.copyCode")}
          onClick={() => props.onCopyCode(props.login.userCode)}
        >
          <span class="btn-icon">
            <Show when={props.codeCopied} fallback={<Copy class="icon-svg" aria-hidden="true" />}>
              <Check class="icon-svg" aria-hidden="true" />
            </Show>
          </span>
          {props.codeCopied ? t("common.copied") : t("settings.copyCode")}
        </button>
        <span class="settings-line muted mono">{props.login.verificationUri}</span>
      </div>
    </div>
  );
}

function GithubActions(props: {
  busy: boolean;
  authenticated: boolean | undefined;
  hasLogin: boolean;
  onStartLogin: () => void;
  onToggleTokenOpen: () => void;
  onLogout: () => void;
  onCancelLogin: () => void;
}) {
  return (
    <div class="settings-actions">
      <button class="btn" type="button" disabled={props.busy} onClick={props.onStartLogin}>
        {props.busy ? t("settings.waiting") : t("settings.signInGithub")}
      </button>
      <button class="btn" type="button" disabled={props.busy} onClick={props.onToggleTokenOpen}>
        {t("settings.usePat")}
      </button>
      <Show when={props.authenticated}>
        <button class="btn btn-ghost" type="button" disabled={props.busy} onClick={props.onLogout}>
          {t("settings.signOut")}
        </button>
      </Show>
      <Show when={props.hasLogin && props.busy}>
        <button class="btn btn-ghost" type="button" onClick={props.onCancelLogin}>
          {t("settings.cancelLogin")}
        </button>
      </Show>
    </div>
  );
}

export function SettingsGithub(props: GithubProps) {
  const [codeCopied, setCodeCopied] = createSignal(false);
  const copyCode = (code: string) => {
    void navigator.clipboard?.writeText(code);
    setCodeCopied(true);
    setTimeout(() => setCodeCopied(false), 1400);
  };

  return (
    <section class="settings-card">
      <div class="settings-title">{t("settings.github")}</div>
      <GithubStatusBlock status={props.githubStatus} error={props.githubError} />
      <Show when={props.githubError}>{(err) => <GithubErrorList error={err()} />}</Show>
      <Show when={props.githubLogin}>
        {(login) => (
          <GithubLoginPreview
            login={login()}
            codeCopied={codeCopied()}
            onCopyCode={copyCode}
            onOpenBrowser={props.onOpenBrowser}
          />
        )}
      </Show>
      <GithubActions
        busy={props.githubBusy}
        authenticated={props.githubStatus?.authenticated}
        hasLogin={Boolean(props.githubLogin)}
        onStartLogin={props.onStartLogin}
        onToggleTokenOpen={props.onToggleTokenOpen}
        onLogout={props.onLogout}
        onCancelLogin={props.onCancelLogin}
      />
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
  );
}
