import { invoke } from "@tauri-apps/api/core";
import { languagePreference, setLanguagePreference } from "../i18n";
import {
  DoctorDialog,
  SelfUpdateDialog,
  SettingsDialog,
  WslProgressDialog,
} from "../components/Dialogs";
import { Inspector } from "../components/Inspector";
import { keyOf } from "../utils";
import type { AppContext } from "./context";

function InspectorSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Inspector
      resolved={app.resolvedInspector()}
      openMobile={app.inspectorMobileOpen[0]()}
      onCloseMobile={() => app.inspectorMobileOpen[1](false)}
      busy={app.busy()}
      blockers={app.inspectorBlockers[0]()}
      onCloseBlockers={(update) => void app.closeInspectorBlockers(update)}
      uninstallBlocked={app.inspectorUninstallBlocked()}
      cleanBlocked={app.inspectorCleanBlocked()}
      learning={app.learning[0]()}
      updatesCount={app.updates[0]().length}
      upToDateCount={app.upToDate[0]().length}
      unmanagedCount={app.unmanaged[0]().length}
      leftoversCount={app.leftovers[0]().length}
      leftoverBytes={app.leftoverTotal()}
      providers={app.updateProviders()}
      onInstallOne={(update) => void app.installKeys([keyOf(update)])}
      onSkip={app.requestSkip}
      onRestoreSkipped={(update) => void app.restoreSkipped(update)}
      onUninstallKey={(key, name) => void app.openUninstallPlan(key, name)}
      onFindSource={(name) => void app.openSourceDialog(name)}
      onRemoveRule={(rule) => void app.removeSourceRule(rule.name, rule.provider, false)}
      onCleanLeftover={(item) => void app.cleanLeftover(item)}
      startupBusyId={app.startupBusyId[0]()}
      startupError={app.startupError[0]()}
      startupLinkedApp={app.linkedStartupApp}
      onStartupAction={(entry, action) => void app.startupAction(entry, action)}
      onStartupDelete={app.openStartupDeleteDialog}
      onStartupOpenApp={app.openStartupApp}
      onRevealPath={(path) => void app.revealPath(path)}
      onOpenUrl={(url) => void app.openExternalUrl(url)}
    />
  );
}

function WslProgressSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <WslProgressDialog
      open={app.wslDetailsOpen[0]()}
      checking={app.wslChecking[0]()}
      progress={app.wslProgress[0]()}
      stages={app.wslStages[0]()}
      error={app.wslError[0]()}
      onClose={() => app.wslDetailsOpen[1](false)}
    />
  );
}

function SettingsSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <SettingsDialog
      open={app.settingsOpen[0]()}
      theme={app.theme[0]()}
      onThemeChange={app.updateTheme}
      textSize={app.textSize[0]()}
      onTextSizeChange={app.updateTextSize}
      iconColor={app.iconColor[0]()}
      onIconColorChange={app.updateIconColor}
      closeToTray={app.closeToTray[0]()}
      minimizeToTray={app.minimizeToTray[0]()}
      onCloseToTrayChange={(enabled) =>
        app.persistWindowSettings({
          closeToTray: enabled,
          minimizeToTray: app.minimizeToTray[0](),
        })
      }
      onMinimizeToTrayChange={(enabled) =>
        app.persistWindowSettings({ closeToTray: app.closeToTray[0](), minimizeToTray: enabled })
      }
      language={languagePreference()}
      onLanguageChange={setLanguagePreference}
      githubStatus={app.githubStatus[0]()}
      githubError={app.githubError[0]()}
      githubBusy={app.githubBusy[0]()}
      githubLogin={app.githubLogin[0]()}
      githubTokenInput={app.githubTokenInput[0]()}
      githubTokenOpen={app.githubTokenOpen[0]()}
      onTokenInput={(value) => app.githubTokenInput[1](value)}
      onToggleTokenOpen={() => app.githubTokenOpen[1]((open) => !open)}
      onStartLogin={() => void app.startGithubLogin()}
      onCancelLogin={() => void app.cancelGithubLogin()}
      onOpenBrowser={(url) => void app.invokeGithub("github_open_browser", { url })}
      onSaveToken={() => void app.saveGithubToken()}
      onLogout={() => void app.logoutGithub()}
      syncInfo={app.syncInfo[0]()}
      syncBusy={app.syncBusy[0]()}
      syncMessage={app.syncMessage[0]()}
      syncConflicts={app.syncConflicts[0]()}
      syncConfirmDelete={app.syncConfirmDelete[0]()}
      gistInput={app.gistInput[0]()}
      gists={app.gists[0]()}
      touchId={app.touchIdStatus[0]()}
      touchIdBusy={app.touchIdBusy[0]()}
      touchIdError={app.touchIdError[0]()}
      onEnableTouchId={() => void app.enableTouchId()}
      onOpenFullDiskAccess={() => void invoke("open_full_disk_access_settings")}
      onGistInput={(value) => app.gistInput[1](value)}
      onRefreshGists={() => void app.loadGists()}
      onUseGist={(id) =>
        void app.syncWithGist("github_sync_link", { profilePath: null, gistId: id })
      }
      onEnableSync={() => void app.syncWithGist("github_sync_enable", { profilePath: null })}
      onLinkGist={() =>
        void app.syncWithGist("github_sync_link", {
          profilePath: null,
          gistId: app.gistInput[0](),
        })
      }
      onSyncNow={() => void app.syncWithGist("github_sync_now", { profilePath: null })}
      onResolveConflicts={(picks) => void app.resolveSyncConflicts(picks)}
      onDisconnectSync={() => void app.disconnectSync()}
      onRequestDeleteSync={(value) => app.syncConfirmDelete[1](value)}
      onDeleteSync={() => void app.deleteSync()}
      selfUpdate={app.selfUpdate[0]()}
      selfUpdateBusy={app.selfUpdateBusy[0]()}
      selfUpdateMessage={app.selfUpdateMessage[0]()}
      selfUpdateError={app.selfUpdateError[0]()}
      selfUpdateProgress={app.selfUpdateProgress[0]()}
      onCheckSelfUpdate={() => void app.checkSelfUpdate()}
      onInstallSelfUpdate={() => void app.installSelfUpdate()}
      cliUpdate={app.cliUpdate[0]()}
      cliUpdateBusy={app.cliUpdateBusy[0]()}
      cliUpdateMessage={app.cliUpdateMessage[0]()}
      cliUpdateError={app.cliUpdateError[0]()}
      cliUpdateProgress={app.cliUpdateProgress[0]()}
      onCheckCliUpdate={() => void app.checkCliUpdate()}
      onInstallCliUpdate={() => void app.installCliUpdate()}
      ignoredProviders={app.ignoredProviders[0]()}
      availableProviders={app.allSourceProviders()}
      onToggleIgnoredProvider={app.toggleIgnoredSource}
      onClose={() => app.settingsOpen[1](false)}
    />
  );
}

function SelfUpdateSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <SelfUpdateDialog
      open={app.updateDialogOpen[0]()}
      selfUpdate={app.selfUpdate[0]()}
      cliUpdate={app.cliUpdate[0]()}
      busy={app.selfUpdateBusy[0]() || app.cliUpdateBusy[0]()}
      progress={app.selfUpdateProgress[0]()}
      error={app.selfUpdateError[0]()}
      message={app.selfUpdateMessage[0]()}
      onInstall={() => void app.installFullUpdate()}
      onOpenUrl={(url) => void app.openExternalUrl(url)}
      onClose={() => {
        if (!app.selfUpdateBusy[0]() && !app.cliUpdateBusy[0]()) app.updateDialogOpen[1](false);
      }}
    />
  );
}

function DoctorSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <DoctorDialog
      open={app.doctorOpen[0]()}
      checks={app.doctorChecks[0]()}
      fixing={app.doctorFixing[0]()}
      fixReport={app.doctorFixReport[0]()}
      fixError={app.doctorFixError[0]()}
      onFixAll={() => void app.fixDoctorAll()}
      onOpenSettings={() => {
        app.doctorOpen[1](false);
        app.openSettings();
      }}
      onRefresh={() => void app.loadDoctor()}
      onClose={() => {
        app.doctorOpen[1](false);
        app.doctorFixReport[1](null);
        app.doctorFixError[1](null);
      }}
    />
  );
}

export function AppSettingsDialogs(props: { app: AppContext }) {
  const app = props.app;
  return (
    <>
      <InspectorSection app={app} />
      <WslProgressSection app={app} />
      <SettingsSection app={app} />
      <SelfUpdateSection app={app} />
      <DoctorSection app={app} />
    </>
  );
}
