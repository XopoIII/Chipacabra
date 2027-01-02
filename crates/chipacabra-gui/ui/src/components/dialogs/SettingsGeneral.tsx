import { For, Show, createSignal } from "solid-js";
import Check from "lucide-solid/icons/check";
import Copy from "lucide-solid/icons/copy";
import FingerprintPattern from "lucide-solid/icons/fingerprint-pattern";
import RefreshCw from "lucide-solid/icons/refresh-cw";
import { SUPPORTED_LOCALES, localeNativeName, t, type LanguagePreference } from "../../i18n";
import { touchIdNeedsFullDiskAccess } from "../../utils";
import { systemLanguageHint } from "./dialogHelpers";
import type { SettingsDialogProps } from "./settingsTypes";

export function SettingsWindowTray(
  props: Pick<
    SettingsDialogProps,
    "closeToTray" | "minimizeToTray" | "onCloseToTrayChange" | "onMinimizeToTrayChange"
  >,
) {
  return (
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
            onChange={(event) => props.onMinimizeToTrayChange(event.currentTarget.checked)}
          />
          <span>{t("settings.minimizeToTray")}</span>
        </label>
        <p class="settings-line muted">{t("settings.minimizeToTrayHint")}</p>
      </div>
    </section>
  );
}

export function SettingsLanguage(
  props: Pick<SettingsDialogProps, "language" | "onLanguageChange">,
) {
  return (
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
  );
}

function CopyTerminalButton(props: { copied: boolean; onCopy: () => void }) {
  return (
    <button class="btn btn-sm" type="button" onClick={props.onCopy}>
      <Show when={props.copied} fallback={<Copy class="icon-svg" aria-hidden="true" />}>
        <Check class="icon-svg" aria-hidden="true" />
      </Show>
      {props.copied ? t("settings.copied") : t("settings.copyTerminalCommand")}
    </button>
  );
}

function TouchIdErrorNotice(props: {
  error: string;
  hasTerminalCommand: boolean;
  copied: boolean;
  onOpenFullDiskAccess: () => void;
  onCopy: () => void;
}) {
  const needsAccess = () => touchIdNeedsFullDiskAccess(props.error);
  return (
    <>
      <p class="settings-line settings-error">
        {needsAccess() ? t("settings.touchIdFullDiskAccess") : props.error}
      </p>
      <Show when={needsAccess()}>
        <div class="settings-actions">
          <button class="btn btn-sm" type="button" onClick={props.onOpenFullDiskAccess}>
            {t("settings.openFullDiskAccess")}
          </button>
          <Show when={props.hasTerminalCommand}>
            <CopyTerminalButton copied={props.copied} onCopy={props.onCopy} />
          </Show>
        </div>
      </Show>
    </>
  );
}

function TouchIdDisabledBody(props: {
  touchId: NonNullable<SettingsDialogProps["touchId"]> | null;
  busy: boolean;
  copied: boolean;
  onEnable: () => void;
  onRefresh: () => void;
  onOpenFullDiskAccess: () => void;
  onCopy: () => void;
}) {
  const needsFda = () => props.touchId?.hasFullDiskAccess === false;
  return (
    <>
      <p class="settings-line muted">{t("settings.touchIdOff")}</p>
      <div class="settings-actions">
        <button
          class="btn btn-primary"
          type="button"
          disabled={props.busy}
          onClick={props.onEnable}
        >
          {props.busy ? t("settings.waiting") : t("settings.enableTouchId")}
        </button>
        <Show when={needsFda()}>
          <button class="btn" type="button" onClick={props.onOpenFullDiskAccess}>
            {t("settings.openFullDiskAccess")}
          </button>
        </Show>
        <button class="btn btn-ghost" type="button" disabled={props.busy} onClick={props.onRefresh}>
          <RefreshCw class="icon-svg" aria-hidden="true" />
          {t("settings.refreshTouchId")}
        </button>
      </div>
      <Show when={Boolean(props.touchId?.terminalCommand) && needsFda()}>
        <div class="settings-terminal-box">
          <p class="settings-line muted">{t("settings.touchIdTerminalHint")}</p>
          <div class="settings-actions">
            <CopyTerminalButton copied={props.copied} onCopy={props.onCopy} />
          </div>
        </div>
      </Show>
    </>
  );
}

export function SettingsTouchId(
  props: Pick<
    SettingsDialogProps,
    | "touchId"
    | "touchIdBusy"
    | "touchIdError"
    | "onEnableTouchId"
    | "onRefreshTouchId"
    | "onOpenFullDiskAccess"
  >,
) {
  const [copied, setCopied] = createSignal(false);
  const enabled = () => Boolean(props.touchId?.enabled);

  const copyTerminalCommand = () => {
    const command = props.touchId?.terminalCommand;
    if (!command) return;
    void (async () => {
      try {
        await navigator.clipboard?.writeText(command);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
      } catch {
        // Clipboard may be unavailable in headless test environments.
      }
    })();
  };

  return (
    <Show when={props.touchId?.available}>
      <section class="settings-card settings-card-featured">
        <div class="settings-card-head">
          <div class="settings-card-heading">
            <span class={`settings-card-icon${enabled() ? " ok" : ""}`} aria-hidden="true">
              <FingerprintPattern class="icon-svg" />
            </span>
            <div class="settings-title">{t("settings.touchId")}</div>
          </div>
          <span class={`settings-status-pill${enabled() ? " ok" : ""}`}>
            {enabled() ? t("settings.touchIdStatusOn") : t("settings.touchIdStatusOff")}
          </span>
        </div>
        <Show
          when={enabled()}
          fallback={
            <TouchIdDisabledBody
              touchId={props.touchId}
              busy={props.touchIdBusy}
              copied={copied()}
              onEnable={props.onEnableTouchId}
              onRefresh={props.onRefreshTouchId}
              onOpenFullDiskAccess={props.onOpenFullDiskAccess}
              onCopy={copyTerminalCommand}
            />
          }
        >
          <p class="settings-line muted">{t("settings.touchIdOn")}</p>
        </Show>
        <Show when={!enabled() && props.touchIdError}>
          {(error) => (
            <TouchIdErrorNotice
              error={error()}
              hasTerminalCommand={Boolean(props.touchId?.terminalCommand)}
              copied={copied()}
              onOpenFullDiskAccess={props.onOpenFullDiskAccess}
              onCopy={copyTerminalCommand}
            />
          )}
        </Show>
      </section>
    </Show>
  );
}
