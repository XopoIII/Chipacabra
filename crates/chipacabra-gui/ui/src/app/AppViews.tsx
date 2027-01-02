import { Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { languagePreference, setLanguagePreference } from "../i18n";
import { ActivityView } from "../components/ActivityView";
import { AppsDock, AppsView } from "../components/AppsView";
import { CleanupView } from "../components/CleanupView";
import { SettingsView } from "../components/SettingsView";
import { StartupView } from "../components/StartupView";
import { UpdatesView } from "../components/UpdatesView";
import { keyOf, upToDateKeyOf } from "../utils";
import type { AppContext } from "./context";

function UpdatesSection(props: { app: AppContext }) {
  const app = props.app;
  const systemMode = () => app.activeTab[0]() === "system";
  return (
    <Show when={app.activeTab[0]() === "updates" || app.activeTab[0]() === "system"}>
      <UpdatesView
        phase={app.phase[0]()}
        loading={(systemMode() ? app.systemStatus[0]() : app.updatesStatus[0]()) === "loading"}
        checkProgress={systemMode() ? app.systemProgress[0]() : app.checkProgress[0]()}
        checkStages={systemMode() ? app.systemStages[0]() : app.checkStages[0]()}
        wslChecking={app.wslChecking[0]()}
        updates={app.tabUpdates()}
        systemMode={app.activeTab[0]() === "system"}
        onInstallAllAur={() => void app.startAurAll()}
        sortMode={app.sortMode[0]()}
        onSortChange={(mode) => app.sortMode[1](mode)}
        hostFiltered={app.hostFiltered()}
        ignoredUpdates={app.ignoredUpdates()}
        ignoredOpen={!app.collapsedProviders[0]().has("ignored")}
        onToggleIgnored={() => app.toggleProviderGroup("ignored")}
        providerFilterActive={app.providerFilter[0]().size > 0}
        onClearProviderFilter={() => app.updateProviderFilter(new Set())}
        providerGroups={app.providerGroups()}
        groupMode={app.groupMode[0]()}
        collapsedProviders={app.collapsedProviders[0]()}
        onToggleProviderGroup={app.toggleProviderGroup}
        wslGroups={app.wslGroups()}
        expandedDistros={app.expandedDistros[0]()}
        onToggleDistro={app.toggleDistro}
        onInstallWslGroup={app.installWslGroup}
        onUninstallWslGroup={app.uninstallWslGroup}
        skipped={app.activeTab[0]() === "system" ? [] : app.applicationSkipped()}
        skippedOpen={app.skippedOpen[0]()}
        onToggleSkipped={() => app.skippedOpen[1]((open) => !open)}
        selected={app.selected[0]()}
        inspectorTarget={app.inspectorTarget[0]()}
        uninstalling={app.uninstalling[0]()}
        skippingKey={app.skippingKey[0]()}
        restoringKey={app.restoringKey[0]()}
        busy={app.busy()}
        allVisibleSelected={app.allVisibleSelected()}
        query={app.query[0]()}
        checkError={app.checkError[0]()}
        providerErrorCount={systemMode() ? app.systemErrors[0]().length : app.appErrors[0]().length}
        onRetryCheck={() => void app.runCheck(true)}
        onToggleCheck={app.toggleCheck}
        onToggleAllVisible={app.toggleAllVisible}
        onFocusUpdate={(update) => app.focusInspector({ kind: "update", key: keyOf(update) })}
        onFocusSkipped={(update) => app.focusInspector({ kind: "skipped", key: keyOf(update) })}
        onQuickUpdate={(update) => void app.installKeys([keyOf(update)])}
        onSkip={app.requestSkip}
        onRestoreSkipped={(update) => void app.restoreSkipped(update)}
      />
    </Show>
  );
}

function AppsSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "apps"}>
      <AppsView
        loading={app.updatesStatus[0]() === "loading"}
        subTab={app.appsSubTab[0]()}
        onSubTabChange={(tab) => app.appsSubTab[1](tab)}
        upToDate={app.filteredUpToDate()}
        unmanaged={app.filteredUnmanaged()}
        wslApps={app.filteredWslApps()}
        totalUpToDate={app.upToDate[0]().length}
        totalWsl={app.wslApps[0]().length}
        totalUnmanaged={app.unmanaged[0]().length}
        inspectorTarget={app.inspectorTarget[0]()}
        selectedKeys={app.uninstallSelection[0]()}
        allSelected={app.allAppsSelected()}
        onToggleAppCheck={app.toggleAppSelection}
        onToggleAllApps={app.toggleAllApps}
        onFocusUpToDate={(item) =>
          app.focusInspector({ kind: "upToDate", key: upToDateKeyOf(item) })
        }
      />
    </Show>
  );
}

function StartupSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "startup"}>
      <StartupView
        report={app.startupReport[0]()}
        loading={app.startupLoading[0]()}
        error={app.startupError[0]()}
        query={app.query[0]()}
        advanced={app.startupAdvanced[0]()}
        focusedId={
          app.inspectorTarget[0]()?.kind === "startup"
            ? (app.inspectorTarget[0]() as { kind: "startup"; id: string }).id
            : null
        }
        onFocus={(entry) => app.focusInspector({ kind: "startup", id: entry.id })}
        onToggleAdvanced={() => app.toggleStartupAdvanced()}
        onDetailedScan={() => void app.scanStartup(true)}
        onRetry={() => void app.scanStartup(false)}
      />
    </Show>
  );
}

function CleanupSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "cleanup"}>
      <CleanupView
        loading={app.updatesStatus[0]() === "loading"}
        leftovers={app.filteredLeftovers()}
        totalBytes={app.leftoverTotal()}
        providers={app.cleanupProviders()}
        inspectorTarget={app.inspectorTarget[0]()}
        confirmId={app.confirmLeftover[0]()}
        busy={app.cleanupBusy()}
        isLeftoverBlocked={app.leftoverOperationBlocked}
        isActionBlocked={app.maintenanceOperationBlocked}
        onFocus={(item) => app.focusInspector({ kind: "leftover", id: item.id })}
        onRequestDelete={app.confirmLeftover[1]}
        onConfirmDelete={(item) => void app.cleanLeftover(item)}
        onConfirmDeleteAll={(items) => void app.cleanLeftoverMany(items)}
        onCleaned={() => void app.loadHistory()}
        onActionFinished={() => {
          app.cleanupProgress[1](null);
          app.stoppingCleanup[1](false);
        }}
      />
    </Show>
  );
}

function ActivitySection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "activity"}>
      <ActivityView
        items={app.filteredActivity()}
        logPath={app.logPath[0]()}
        inspectorTarget={app.inspectorTarget[0]()}
        onFocus={(item) => app.focusInspector({ kind: "activity", id: item.id })}
        onRevealPath={(path) => void app.revealPath(path)}
      />
    </Show>
  );
}

function SettingsSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "settings"}>
      <SettingsView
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
          app.persistWindowSettings({
            closeToTray: app.closeToTray[0](),
            minimizeToTray: enabled,
          })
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
        onRefreshTouchId={() => void app.loadTouchId()}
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
      />
    </Show>
  );
}

export function AppViews(props: { app: AppContext }) {
  return (
    <>
      <UpdatesSection app={props.app} />
      <AppsSection app={props.app} />
      <StartupSection app={props.app} />
      <CleanupSection app={props.app} />
      <ActivitySection app={props.app} />
      <SettingsSection app={props.app} />
    </>
  );
}

export function AppDock(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "apps"}>
      <AppsDock
        subTab={app.appsSubTab[0]()}
        providerFilter={app.providerFilter[0]()}
        query={app.query[0]()}
        wslApps={app.filteredWslApps()}
        unmanaged={app.filteredUnmanaged()}
        inspectorTarget={app.inspectorTarget[0]()}
        learning={app.learning[0]()}
        busy={app.busy()}
        selectedKeys={app.uninstallSelection[0]()}
        allWslSelected={app.allWslSelected()}
        onToggleWslApp={app.toggleWslAppSelection}
        onToggleAllWslApps={app.toggleAllWslApps}
        onFocusUnmanaged={(item) => app.focusInspector({ kind: "unmanaged", name: item.name })}
        onFindSource={(name) => void app.openSourceDialog(name)}
        onUninstallUnmanaged={(item) => void app.openUninstallPlan(item.key ?? "", item.name)}
      />
    </Show>
  );
}
