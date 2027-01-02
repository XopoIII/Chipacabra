import { Show, createSignal } from "solid-js";
import { t, type TranslationKey } from "../i18n";
import { SettingsAppearance } from "./dialogs/SettingsAppearance";
import { SettingsLanguage, SettingsTouchId, SettingsWindowTray } from "./dialogs/SettingsGeneral";
import { SettingsGithub } from "./dialogs/SettingsGithub";
import { SettingsSync } from "./dialogs/SettingsSync";
import {
  SettingsCliUpdate,
  SettingsIgnoredSources,
  SettingsSelfUpdate,
} from "./dialogs/SettingsUpdates";
import type { SettingsDialogProps } from "./dialogs/settingsTypes";

type SettingsSectionTab = "all" | "general" | "account" | "updates";

function SettingsCategoryButton(props: {
  active: boolean;
  labelKey: TranslationKey;
  onClick: () => void;
}) {
  return (
    <button
      class={`segment-btn${props.active ? " active" : ""}`}
      type="button"
      role="tab"
      aria-selected={props.active ? "true" : "false"}
      onClick={props.onClick}
    >
      {t(props.labelKey)}
    </button>
  );
}

function SettingsGeneralGroup(props: { settings: SettingsDialogProps }) {
  return (
    <div class="settings-group">
      <div class="settings-group-label">{t("settings.group.general")}</div>
      <SettingsAppearance
        theme={props.settings.theme}
        onThemeChange={props.settings.onThemeChange}
        textSize={props.settings.textSize}
        onTextSizeChange={props.settings.onTextSizeChange}
        iconColor={props.settings.iconColor}
        onIconColorChange={props.settings.onIconColorChange}
      />
      <div class="settings-grid-2">
        <SettingsLanguage
          language={props.settings.language}
          onLanguageChange={props.settings.onLanguageChange}
        />
        <SettingsWindowTray
          closeToTray={props.settings.closeToTray}
          minimizeToTray={props.settings.minimizeToTray}
          onCloseToTrayChange={props.settings.onCloseToTrayChange}
          onMinimizeToTrayChange={props.settings.onMinimizeToTrayChange}
        />
      </div>
    </div>
  );
}

function SettingsAccountGroup(props: { settings: SettingsDialogProps }) {
  return (
    <div class="settings-group">
      <div class="settings-group-label">{t("settings.group.account")}</div>
      <SettingsGithub
        githubStatus={props.settings.githubStatus}
        githubError={props.settings.githubError}
        githubBusy={props.settings.githubBusy}
        githubLogin={props.settings.githubLogin}
        githubTokenInput={props.settings.githubTokenInput}
        githubTokenOpen={props.settings.githubTokenOpen}
        onTokenInput={props.settings.onTokenInput}
        onToggleTokenOpen={props.settings.onToggleTokenOpen}
        onStartLogin={props.settings.onStartLogin}
        onCancelLogin={props.settings.onCancelLogin}
        onOpenBrowser={props.settings.onOpenBrowser}
        onSaveToken={props.settings.onSaveToken}
        onLogout={props.settings.onLogout}
      />
      <SettingsSync
        syncInfo={props.settings.syncInfo}
        syncBusy={props.settings.syncBusy}
        syncMessage={props.settings.syncMessage}
        syncConflicts={props.settings.syncConflicts}
        syncConfirmDelete={props.settings.syncConfirmDelete}
        gistInput={props.settings.gistInput}
        gists={props.settings.gists}
        githubStatus={props.settings.githubStatus}
        onGistInput={props.settings.onGistInput}
        onRefreshGists={props.settings.onRefreshGists}
        onUseGist={props.settings.onUseGist}
        onEnableSync={props.settings.onEnableSync}
        onLinkGist={props.settings.onLinkGist}
        onSyncNow={props.settings.onSyncNow}
        onResolveConflicts={props.settings.onResolveConflicts}
        onDisconnectSync={props.settings.onDisconnectSync}
        onRequestDeleteSync={props.settings.onRequestDeleteSync}
        onDeleteSync={props.settings.onDeleteSync}
      />
    </div>
  );
}

function SettingsUpdatesGroup(props: { settings: SettingsDialogProps }) {
  return (
    <div class="settings-group">
      <div class="settings-group-label">{t("settings.group.updates")}</div>
      <SettingsIgnoredSources
        availableProviders={props.settings.availableProviders}
        ignoredProviders={props.settings.ignoredProviders}
        onToggleIgnoredProvider={props.settings.onToggleIgnoredProvider}
      />
      <div class="settings-grid-2">
        <SettingsSelfUpdate
          selfUpdate={props.settings.selfUpdate}
          selfUpdateBusy={props.settings.selfUpdateBusy}
          selfUpdateMessage={props.settings.selfUpdateMessage}
          selfUpdateError={props.settings.selfUpdateError}
          selfUpdateProgress={props.settings.selfUpdateProgress}
          onCheckSelfUpdate={props.settings.onCheckSelfUpdate}
          onInstallSelfUpdate={props.settings.onInstallSelfUpdate}
        />
        <SettingsCliUpdate
          cliUpdate={props.settings.cliUpdate}
          cliUpdateBusy={props.settings.cliUpdateBusy}
          cliUpdateMessage={props.settings.cliUpdateMessage}
          cliUpdateError={props.settings.cliUpdateError}
          cliUpdateProgress={props.settings.cliUpdateProgress}
          onCheckCliUpdate={props.settings.onCheckCliUpdate}
          onInstallCliUpdate={props.settings.onInstallCliUpdate}
        />
      </div>
    </div>
  );
}

export function SettingsView(props: SettingsDialogProps) {
  const [section, setSection] = createSignal<SettingsSectionTab>("all");

  const showGeneral = () => section() === "all" || section() === "general";
  const showAccount = () => section() === "all" || section() === "account";
  const showUpdates = () => section() === "all" || section() === "updates";

  return (
    <div class="settings-page" aria-label={t("settings.aria")}>
      <div class="settings-nav-bar">
        <div class="segmented" role="tablist" aria-label={t("settings.tabsAria")}>
          <SettingsCategoryButton
            active={section() === "all"}
            labelKey="settings.section.all"
            onClick={() => setSection("all")}
          />
          <SettingsCategoryButton
            active={section() === "general"}
            labelKey="settings.section.general"
            onClick={() => setSection("general")}
          />
          <SettingsCategoryButton
            active={section() === "account"}
            labelKey="settings.section.account"
            onClick={() => setSection("account")}
          />
          <SettingsCategoryButton
            active={section() === "updates"}
            labelKey="settings.section.updates"
            onClick={() => setSection("updates")}
          />
        </div>
      </div>

      <Show when={showGeneral() && props.touchId?.available}>
        <div class="settings-group">
          <div class="settings-group-label">{t("settings.group.security")}</div>
          <SettingsTouchId
            touchId={props.touchId}
            touchIdBusy={props.touchIdBusy}
            touchIdError={props.touchIdError}
            onEnableTouchId={props.onEnableTouchId}
            onRefreshTouchId={props.onRefreshTouchId}
            onOpenFullDiskAccess={props.onOpenFullDiskAccess}
          />
        </div>
      </Show>

      <Show when={showGeneral()}>
        <SettingsGeneralGroup settings={props} />
      </Show>

      <Show when={showAccount()}>
        <SettingsAccountGroup settings={props} />
      </Show>

      <Show when={showUpdates()}>
        <SettingsUpdatesGroup settings={props} />
      </Show>
    </div>
  );
}
