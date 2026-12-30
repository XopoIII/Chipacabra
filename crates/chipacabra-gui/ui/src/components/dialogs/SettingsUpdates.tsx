import { For, Show } from "solid-js";
import { t } from "../../i18n";
import { providerDisplayName } from "../../utils";
import { downloadProgressText } from "./dialogHelpers";
import type { SettingsDialogProps } from "./settingsTypes";

export function SettingsIgnoredSources(
  props: Pick<
    SettingsDialogProps,
    "availableProviders" | "ignoredProviders" | "onToggleIgnoredProvider"
  >,
) {
  return (
    <section class="settings-card">
      <div class="settings-title">{t("settings.ignoredSources")}</div>
      <p class="settings-line muted">{t("settings.ignoredSourcesHint")}</p>
      <Show
        when={props.availableProviders.length > 0}
        fallback={<p class="settings-line muted">{t("settings.ignoredSourcesEmpty")}</p>}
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
  );
}

export function SettingsSelfUpdate(
  props: Pick<
    SettingsDialogProps,
    | "selfUpdate"
    | "selfUpdateBusy"
    | "selfUpdateMessage"
    | "selfUpdateError"
    | "selfUpdateProgress"
    | "onCheckSelfUpdate"
    | "onInstallSelfUpdate"
  >,
) {
  return (
    <section class="settings-card">
      <div class="settings-title">{t("settings.selfUpdateTitle")}</div>
      <p class="settings-line muted">{t("settings.selfUpdateHint")}</p>
      <Show when={props.selfUpdate}>
        {(update) => (
          <div class="settings-line">
            <strong>v{update().version}</strong> {update().notes ? `— ${update().notes}` : ""}
          </div>
        )}
      </Show>
      <Show when={props.selfUpdateBusy && props.selfUpdateProgress}>
        {(progress) => <p class="settings-line muted">{downloadProgressText(progress())}</p>}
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
  );
}

export function SettingsCliUpdate(
  props: Pick<
    SettingsDialogProps,
    | "cliUpdate"
    | "cliUpdateBusy"
    | "cliUpdateMessage"
    | "cliUpdateError"
    | "cliUpdateProgress"
    | "onCheckCliUpdate"
    | "onInstallCliUpdate"
  >,
) {
  return (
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
        {(progress) => <p class="settings-line muted">{downloadProgressText(progress())}</p>}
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
          {props.cliUpdateBusy ? t("settings.waiting") : t("settings.checkCliUpdate")}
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
  );
}
