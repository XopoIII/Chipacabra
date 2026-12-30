import { For, Show } from "solid-js";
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

export function SettingsTouchId(
  props: Pick<
    SettingsDialogProps,
    "touchId" | "touchIdBusy" | "touchIdError" | "onEnableTouchId" | "onOpenFullDiskAccess"
  >,
) {
  return (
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
                  {props.touchIdBusy ? t("settings.waiting") : t("settings.enableTouchId")}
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
                  {needsAccess() ? t("settings.touchIdFullDiskAccess") : error()}
                </p>
                <Show when={needsAccess()}>
                  <div class="settings-actions">
                    <button class="btn btn-sm" type="button" onClick={props.onOpenFullDiskAccess}>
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
  );
}
