import { Show } from "solid-js";
import { AurConfirmDialog, AurTerminal } from "../components/AurDialogs";
import { BatchUninstallDialog, SourceDialog, UninstallDialog } from "../components/Dialogs";
import { StartupDeleteDialog } from "../components/dialogs/StartupDeleteDialog";
import { SkipDialog } from "../components/SkipDialog";
import type { AppContext } from "./context";

function SourceSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <SourceDialog
      state={app.sourceDialog[0]()}
      previewLoading={app.sourcePreviewLoading[0]()}
      adding={app.sourceAdding[0]()}
      onManualUrlChange={(manualUrl) =>
        app.sourceDialog[1]((previous) => ({ ...previous, manualUrl }))
      }
      onPreviewManual={() => void app.previewSource("github", app.sourceDialog[0]().manualUrl)}
      onSelectPackage={app.selectPackageCandidate}
      onSelectCandidate={app.selectSourceCandidate}
      onAssetChange={(asset) => app.sourceDialog[1]((previous) => ({ ...previous, asset }))}
      onAdd={() => void app.addSource()}
      onRemoveRule={() => {
        const preview = app.sourceDialog[0]().preview;
        if (preview) void app.removeSourceRule(app.sourceDialog[0]().name, preview.provider, true);
      }}
      onClose={app.closeSourceDialog}
    />
  );
}

function UninstallSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <UninstallDialog
      pending={app.pendingPlan[0]()}
      selectedIds={app.planSelected[0]()}
      busy={app.pendingUninstallBlocked()}
      onToggleItem={app.togglePlanItem}
      onToggleAll={app.toggleAllPlanItems}
      onConfirm={(plan, key) => void app.confirmUninstall(plan, key)}
      onClose={app.closeUninstallPlan}
    />
  );
}

function BatchUninstallSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <BatchUninstallDialog
      pending={app.pendingBatchPlan[0]()}
      selections={app.batchPlanSelections[0]()}
      busy={app.pendingBatchUninstallBlocked()}
      onToggleItem={app.toggleBatchPlanItem}
      onToggleAll={app.toggleAllBatchPlanItems}
      onConfirm={() => void app.confirmBatchUninstall()}
      onClose={app.closeBatchUninstall}
    />
  );
}

function StartupDeleteSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <StartupDeleteDialog
      dialog={app.startupDeleteDialog[0]()}
      busy={app.startupBusyId[0]() !== null}
      onConfirm={(cleanRelated, uninstallApp) =>
        void app.confirmStartupDelete(cleanRelated, uninstallApp)
      }
      onClose={app.closeStartupDeleteDialog}
    />
  );
}

function SkipSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <SkipDialog
      update={app.skipDialogTarget[0]()}
      busy={app.skippingKey[0]() !== null || app.busy()}
      onConfirm={(update, days) => void app.skipUpdate(update, days)}
      onClose={() => {
        if (app.skippingKey[0]() === null) app.skipDialogTarget[1](null);
      }}
    />
  );
}

function AurConfirmSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <AurConfirmDialog
      pending={app.aurConfirm[0]()}
      busy={app.busy()}
      onSelectHelper={app.selectAurHelper}
      onConfirm={() => void app.confirmAurUpdate()}
      onClose={app.closeAurConfirm}
    />
  );
}

function AurTerminalSection(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.aurSession[0]()}>
      {(session) => (
        <AurTerminal
          session={session()}
          onFinished={(summary) => app.finishAurSession(summary)}
          onFailed={(message) => app.finishAurSession(null, message)}
        />
      )}
    </Show>
  );
}

export function AppActionDialogs(props: { app: AppContext }) {
  const app = props.app;
  return (
    <>
      <SourceSection app={app} />
      <UninstallSection app={app} />
      <BatchUninstallSection app={app} />
      <SkipSection app={app} />
      <StartupDeleteSection app={app} />
      <AurConfirmSection app={app} />
      <AurTerminalSection app={app} />
    </>
  );
}
