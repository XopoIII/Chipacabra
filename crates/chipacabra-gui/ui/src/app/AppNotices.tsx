import { For, Show } from "solid-js";
import TriangleAlert from "lucide-solid/icons/triangle-exclamation-point";
import { t } from "../i18n";
import { firstErrorLine, resolveText } from "../utils";
import type { AppContext } from "./context";

function NoticeIcon() {
  return (
    <span class="notice-icon">
      <TriangleAlert class="icon-svg" aria-hidden="true" />
    </span>
  );
}

function NoticeMessage(props: { variant: "error" | "warning"; title: string; message: string }) {
  return (
    <div class={`notice ${props.variant}`} role={props.variant === "error" ? "alert" : "status"}>
      <NoticeIcon />
      <span class="notice-body">
        <span class="notice-title">{props.title}</span>
        <span class="notice-text">{props.message}</span>
      </span>
    </div>
  );
}

function BlockedNotice(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.blocked[0]().length > 0}>
      <div class="notice warning">
        <NoticeIcon />
        <span class="notice-body">
          <span class="notice-title">{t("banner.blockedTitle")}</span>
          <For each={app.blocked[0]()}>
            {(entry) => (
              <span class="blocker-row">
                <span class="notice-text">
                  {entry.name}:{" "}
                  {entry.blockers
                    .map((blocker) =>
                      t("banner.blockerPid", { name: blocker.name, pid: blocker.pid }),
                    )
                    .join(", ")}
                  {entry.closeError ? ` — ${entry.closeError}` : ""}
                </span>
                <button
                  class="btn btn-sm"
                  type="button"
                  disabled={app.busy()}
                  onClick={() => void app.closeBlockersAndRetry(entry)}
                >
                  {t("banner.closeRetry")}
                </button>
              </span>
            )}
          </For>
        </span>
      </div>
    </Show>
  );
}

function InstallFailuresNotice(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.installFailures[0]().length > 0}>
      <div class="notice error" role="alert">
        <NoticeIcon />
        <span class="notice-body">
          <span class="notice-title">
            {t("banner.installFailuresTitle", { count: app.installFailures[0]().length })}
          </span>
          <ul class="notice-list failed-list">
            <For each={app.installFailures[0]()}>
              {(entry) => (
                <li title={entry.error}>
                  <strong>{entry.name}</strong> — {firstErrorLine(entry.error)}
                </li>
              )}
            </For>
          </ul>
          <span class="notice-actions">
            <button
              class="btn btn-sm"
              type="button"
              disabled={app.busy()}
              onClick={() => app.retryFailedUpdates()}
            >
              {t("banner.retryFailed")}
            </button>
            <button class="btn btn-sm" type="button" onClick={() => app.selectTab("activity")}>
              {t("banner.openActivity")}
            </button>
          </span>
        </span>
      </div>
    </Show>
  );
}

function ElevationCancelledNotice(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.elevationCancelled[0]()}>
      <div class="notice warning">
        <NoticeIcon />
        <span class="notice-body">
          <span class="notice-title">{t("banner.elevationCancelledTitle")}</span>
          <span class="notice-text">{t("banner.elevationCancelledText")}</span>
          <span class="notice-actions">
            <button
              class="btn btn-sm"
              type="button"
              disabled={app.busy()}
              onClick={() => app.continueWithoutAdmin()}
            >
              {t("banner.continueWithoutAdmin")}
            </button>
            <button
              class="btn btn-sm"
              type="button"
              onClick={() => app.elevationCancelled[1](null)}
            >
              {t("banner.dismiss")}
            </button>
          </span>
        </span>
      </div>
    </Show>
  );
}

function UninstallFailuresNotice(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.uninstallFailures[0]().length > 0}>
      <div class="notice error" role="alert">
        <NoticeIcon />
        <span class="notice-body">
          <span class="notice-title">
            {t("banner.uninstallFailuresTitle", { count: app.uninstallFailures[0]().length })}
          </span>
          <ul class="notice-list failed-list">
            <For each={app.uninstallFailures[0]()}>
              {(entry) => (
                <li title={entry.error}>
                  <strong>{entry.name}</strong> — {firstErrorLine(entry.error)}
                </li>
              )}
            </For>
          </ul>
          <span class="notice-actions">
            <button
              class="btn btn-sm"
              type="button"
              disabled={app.busy()}
              onClick={() => app.retryFailedUninstall()}
            >
              {t("banner.retryFailed")}
            </button>
          </span>
        </span>
      </div>
    </Show>
  );
}

function ProviderErrorsNotice(props: { app: AppContext }) {
  const app = props.app;
  return (
    <Show when={app.errors[0]().length > 0}>
      <div class="notice-details">
        <details open>
          <summary>
            <span class="notice-icon">
              <TriangleAlert class="icon-svg" aria-hidden="true" />
            </span>
            <span>
              {app.errors[0]().length === 1
                ? t("banner.providerErrorsOne")
                : t("banner.providerErrorsMany", { count: app.errors[0]().length })}
            </span>
          </summary>
          <ul class="notice-list">
            <For each={app.errors[0]()}>{(error) => <li>{resolveText(error)}</li>}</For>
          </ul>
        </details>
        <button
          class="btn btn-sm"
          type="button"
          disabled={app.busy()}
          onClick={() => void app.runCheck(true)}
        >
          {t("banner.retryCheck")}
        </button>
      </div>
    </Show>
  );
}

export function AppNotices(props: { app: AppContext }) {
  const app = props.app;
  return (
    <>
      <BlockedNotice app={app} />
      <InstallFailuresNotice app={app} />
      <ElevationCancelledNotice app={app} />
      <UninstallFailuresNotice app={app} />
      <Show when={app.checkError[0]()}>
        {(message) => (
          <NoticeMessage variant="error" title={t("banner.checkErrorTitle")} message={message()} />
        )}
      </Show>
      <Show when={app.installError[0]()}>
        {(message) => (
          <NoticeMessage
            variant="error"
            title={t("banner.installErrorTitle")}
            message={message()}
          />
        )}
      </Show>
      <Show when={app.uninstallError[0]()}>
        {(message) => (
          <NoticeMessage
            variant="error"
            title={t("banner.uninstallErrorTitle")}
            message={message()}
          />
        )}
      </Show>
      <Show when={app.leftoverError[0]()}>
        {(message) => (
          <NoticeMessage
            variant="error"
            title={t("banner.leftoverErrorTitle")}
            message={message()}
          />
        )}
      </Show>
      <ProviderErrorsNotice app={app} />
      <Show when={app.syncError[0]()}>
        {(message) => (
          <NoticeMessage
            variant="warning"
            title={t("banner.syncErrorTitle")}
            message={resolveText(message())}
          />
        )}
      </Show>
    </>
  );
}
