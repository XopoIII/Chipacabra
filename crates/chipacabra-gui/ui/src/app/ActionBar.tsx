import { Show } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t } from "../i18n";
import { installProgressFraction } from "../utils";
import type { AppContext } from "./context";
import { cleanupPercent, cleanupTitle } from "./derivedStatus";

function StatusCode(props: { app: AppContext }) {
  const app = props.app;
  const statusDotClass = () =>
    `status-dot${app.hasError() ? " bad" : app.busy() ? " busy" : app.updates[0]().length > 0 ? " accent" : ""}`;
  return (
    <output
      class="action-bar-status"
      aria-live="polite"
      title={
        app.logPath[0]()
          ? t("status.logTooltip", { status: app.statusText(), path: app.logPath[0]() ?? "" })
          : app.statusText()
      }
    >
      <span class={statusDotClass()} />
      <Show
        when={
          app.phase[0]() === "installing" ||
          app.cleanupProgress[0]() !== null ||
          app.uninstalling[0]() !== null ||
          app.uninstallingBatch[0]() !== null
        }
      >
        <span class="spinner" aria-hidden="true">
          <LoaderCircle class="icon-svg" />
        </span>
      </Show>
      <Show
        when={app.cleanupProgress[0]()}
        fallback={
          <Show
            when={app.phase[0]() === "installing" && app.progress[0]()}
            fallback={<span class="status-text">{app.statusText()}</span>}
          >
            {(current) => (
              <span class="status-install">
                <span class="status-progress">
                  {current().done + 1}/{current().total}
                </span>
                <span class="status-text status-name">{current().name}</span>
                <span class="status-stage">{app.installStageLabel()}</span>
              </span>
            )}
          </Show>
        }
      >
        {(task) => (
          <span class="status-install">
            <Show when={task().total !== null && (task().total ?? 0) > 0}>
              <span class="status-progress">
                {Math.min(task().done + (task().kind === "leftovers" ? 1 : 0), task().total ?? 0)}/
                {task().total}
              </span>
            </Show>
            <span class="status-text status-name">{cleanupTitle(task())}</span>
            <span class="status-stage">{task().current ?? t("cleanup.cleaning")}</span>
          </span>
        )}
      </Show>
    </output>
  );
}

function ProgressBar(props: { app: AppContext }) {
  const app = props.app;
  const cleanup = () => app.cleanupProgress[0]();
  const cleanupValue = () => {
    const task = cleanup();
    return task ? cleanupPercent(task) : null;
  };
  const installWidth = () => {
    const current = app.progress[0]();
    return current
      ? `${Math.round(installProgressFraction(current, app.installStage[0]()) * 100)}%`
      : "0%";
  };
  const indeterminate = () => Boolean(cleanup()) && cleanupValue() === null;
  const width = () => {
    const task = cleanup();
    return task ? `${cleanupValue() ?? 35}%` : installWidth();
  };
  return (
    <Show
      when={
        (app.phase[0]() === "installing" && app.progress[0]()) || app.cleanupProgress[0]() !== null
      }
    >
      <div class="install-bar-progress">
        <div class="progress-track">
          <span
            class={`progress-fill${indeterminate() ? " indeterminate" : ""}`}
            style={{ width: width() }}
          />
        </div>
      </div>
    </Show>
  );
}

function CleanupStopButton(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.cleanupProgress[0]()?.cancellable}>
      <button
        class="btn btn-danger"
        type="button"
        disabled={app.stoppingCleanup[0]()}
        onClick={() => void app.stopCleanup()}
      >
        {app.stoppingCleanup[0]() ? t("action.stopping") : t("action.stop")}
      </button>
    </Show>
  );
}

function UpdateActionButtons(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "updates" || app.activeTab[0]() === "system"}>
      <Show when={app.activeTab[0]() === "updates" && app.selectedApplicationCount() > 0}>
        <button
          class="btn btn-danger"
          type="button"
          disabled={app.selectedUpdatesUninstallBlocked()}
          title={app.selectedUpdatesUninstallBlocked() ? t("operation.blocked") : undefined}
          onClick={() => app.uninstallSelectedUpdates()}
        >
          {t("action.uninstallCount", { count: app.selectedApplicationCount() })}
        </button>
      </Show>
      <span
        class={`install-action${app.phase[0]() === "installing" ? " installing" : ""}${
          app.stoppingInstall[0]() ? " stopping" : ""
        }`}
      >
        <button
          class="btn btn-primary install-button"
          type="button"
          disabled={app.busy() || app.selectedCount() === 0}
          onClick={() => void app.installSelected()}
        >
          {app.phase[0]() === "installing"
            ? t("action.installing")
            : app.selectedCount() > 0
              ? t("action.updateCount", { count: app.selectedCount() })
              : t("action.update")}
        </button>
        <Show when={app.phase[0]() === "installing"}>
          <button
            class="btn btn-danger install-stop"
            type="button"
            disabled={app.stoppingInstall[0]()}
            aria-label={t("action.stop")}
            title={t("action.stop")}
            onClick={() => void app.stopInstall()}
          >
            {app.stoppingInstall[0]() ? t("action.stopping") : t("action.stop")}
          </button>
        </Show>
      </span>
    </Show>
  );
}

function AppsActionButton(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.activeTab[0]() === "apps" && app.selectedAppKeys().length > 0}>
      <button
        class="btn btn-danger"
        type="button"
        disabled={app.selectedAppsUninstallBlocked()}
        title={app.selectedAppsUninstallBlocked() ? t("operation.blocked") : undefined}
        onClick={() => app.uninstallSelectedApps()}
      >
        {t("action.uninstallCount", { count: app.selectedAppKeys().length })}
      </button>
    </Show>
  );
}

export function ActionBar(props: { app: AppContext }) {
  const app = props.app;
  return (
    <footer class="action-bar">
      <div class="action-bar-main">
        <StatusCode app={app} />
        <ProgressBar app={app} />
      </div>
      <CleanupStopButton app={app} />
      <UpdateActionButtons app={app} />
      <AppsActionButton app={app} />
    </footer>
  );
}
