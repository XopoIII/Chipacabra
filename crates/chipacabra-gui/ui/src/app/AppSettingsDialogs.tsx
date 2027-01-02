import { Show } from "solid-js";
import { DoctorDialog, SelfUpdateDialog, WslProgressDialog } from "../components/Dialogs";
import { Inspector } from "../components/Inspector";
import { keyOf } from "../utils";
import type { AppContext } from "./context";

function InspectorSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() !== "settings"}>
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
    </Show>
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
      <SelfUpdateSection app={app} />
      <DoctorSection app={app} />
    </>
  );
}
