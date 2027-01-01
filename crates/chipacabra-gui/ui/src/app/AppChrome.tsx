import type { AppContext } from "./context";
import { Sidebar } from "../components/Sidebar";
import { Toolbar } from "../components/Toolbar";

function updateAvailableVersion(app: AppContext): string | null {
  const selfUpdate = app.selfUpdate[0]();
  if (selfUpdate && selfUpdate.version !== selfUpdate.currentVersion) return selfUpdate.version;
  const cliUpdate = app.cliUpdate[0]();
  if (cliUpdate && cliUpdate.version !== cliUpdate.currentVersion) return cliUpdate.version;
  return null;
}

export function SidebarSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Sidebar
      iconColor={app.iconColor[0]()}
      activeTab={app.activeTab[0]()}
      onSelectTab={app.selectTab}
      updatesCount={app.applicationUpdates().length}
      systemCount={app.systemUpdates().length}
      appsCount={app.upToDate[0]().length + app.unmanaged[0]().length}
      startupCount={app.startupReport[0]()?.entries.length ?? "…"}
      leftoversCount={app.leftovers[0]().length}
      leftoverBytes={app.leftoverTotal()}
      activityCount={app.activity[0]().length}
      wslChecking={app.wslChecking[0]()}
      wslProgress={app.wslProgress[0]()}
      wslDetailsOpen={app.wslDetailsOpen[0]()}
      onOpenWslDetails={() => app.wslDetailsOpen[1](true)}
      quarantine={app.quarantine[0]()}
      busy={app.busy()}
      onUndoLast={() => void app.undoLast()}
      doctorChecks={app.doctorChecks[0]()}
      doctorOpen={app.doctorOpen[0]()}
      onOpenDoctor={() => app.doctorOpen[1](true)}
      onOpenSettings={app.openSettings}
      updateAvailableVersion={updateAvailableVersion(app)}
      updateBusy={app.selfUpdateInstalling[0]()}
      onOpenUpdate={() => {
        app.selfUpdateError[1](null);
        app.selfUpdateMessage[1](null);
        app.updateDialogOpen[1](true);
      }}
    />
  );
}

export function ToolbarSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Toolbar
      activeTab={app.activeTab[0]()}
      title={app.toolbarInfo().title}
      meta={app.toolbarInfo().meta}
      query={app.query[0]()}
      onQueryChange={(value) => app.query[1](value)}
      searchRef={app.searchRef}
      providers={app.activeProviders()}
      providerFilter={app.providerFilter[0]()}
      filterOpen={app.filterOpen[0]()}
      onToggleFilter={() => app.filterOpen[1]((open) => !open)}
      onProviderFilterChange={app.updateProviderFilter}
      visibleCount={app.filteredVisibleCount()}
      totalCount={app.tabTotalCount()}
      ignoredCount={app.activeIgnoredCount()}
      groupMode={app.groupMode[0]()}
      onToggleGroupMode={() =>
        app.updateGroupMode(app.groupMode[0]() === "flat" ? "provider" : "flat")
      }
      busy={app.busy()}
      onRefresh={() =>
        app.activeTab[0]() === "startup" ? void app.scanStartup(false) : void app.runCheck(true)
      }
    />
  );
}
