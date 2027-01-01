import { Show } from "solid-js";
import { t } from "../../i18n";
import { ModalBackdrop } from "./ModalBackdrop";
import { SettingsAppearance } from "./SettingsAppearance";
import { SettingsLanguage, SettingsTouchId, SettingsWindowTray } from "./SettingsGeneral";
import { SettingsGithub } from "./SettingsGithub";
import { SettingsSync } from "./SettingsSync";
import { SettingsCliUpdate, SettingsIgnoredSources, SettingsSelfUpdate } from "./SettingsUpdates";
import type { SettingsDialogProps } from "./settingsTypes";

function SettingsDialogBody(props: { settings: SettingsDialogProps }) {
  return (
    <div class="modal-body">
      <SettingsAppearance
        theme={props.settings.theme}
        onThemeChange={props.settings.onThemeChange}
        textSize={props.settings.textSize}
        onTextSizeChange={props.settings.onTextSizeChange}
        iconColor={props.settings.iconColor}
        onIconColorChange={props.settings.onIconColorChange}
      />
      <SettingsWindowTray
        closeToTray={props.settings.closeToTray}
        minimizeToTray={props.settings.minimizeToTray}
        onCloseToTrayChange={props.settings.onCloseToTrayChange}
        onMinimizeToTrayChange={props.settings.onMinimizeToTrayChange}
      />
      <SettingsLanguage
        language={props.settings.language}
        onLanguageChange={props.settings.onLanguageChange}
      />
      <SettingsTouchId
        touchId={props.settings.touchId}
        touchIdBusy={props.settings.touchIdBusy}
        touchIdError={props.settings.touchIdError}
        onEnableTouchId={props.settings.onEnableTouchId}
        onOpenFullDiskAccess={props.settings.onOpenFullDiskAccess}
      />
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
      <SettingsIgnoredSources
        availableProviders={props.settings.availableProviders}
        ignoredProviders={props.settings.ignoredProviders}
        onToggleIgnoredProvider={props.settings.onToggleIgnoredProvider}
      />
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
  );
}

export function SettingsDialog(props: SettingsDialogProps) {
  return (
    <Show when={props.open}>
      <ModalBackdrop label={t("settings.aria")} onClose={props.onClose}>
        <div class="modal-head">
          <div>
            <div class="modal-title">{t("settings.title")}</div>
            <div class="modal-subtitle">{t("settings.subtitle")}</div>
          </div>
        </div>
        <SettingsDialogBody settings={props} />
        <div class="modal-footer">
          <button class="btn" type="button" onClick={props.onClose}>
            {t("common.close")}
          </button>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
