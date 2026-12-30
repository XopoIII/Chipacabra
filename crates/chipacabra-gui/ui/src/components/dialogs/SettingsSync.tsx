import { For, Show } from "solid-js";
import { locale, t } from "../../i18n";
import type { SettingsDialogProps } from "./settingsTypes";

type SyncProps = Pick<
  SettingsDialogProps,
  | "syncInfo"
  | "syncBusy"
  | "syncMessage"
  | "syncConflicts"
  | "syncConfirmDelete"
  | "gistInput"
  | "gists"
  | "githubStatus"
  | "onGistInput"
  | "onRefreshGists"
  | "onUseGist"
  | "onEnableSync"
  | "onLinkGist"
  | "onSyncNow"
  | "onResolveConflicts"
  | "onDisconnectSync"
  | "onRequestDeleteSync"
  | "onDeleteSync"
>;

function SyncDisconnected(
  props: Pick<
    SettingsDialogProps,
    "syncBusy" | "gistInput" | "onEnableSync" | "onGistInput" | "onLinkGist"
  >,
) {
  return (
    <>
      <p class="settings-line muted">{t("settings.syncNotEnabled")}</p>
      <div class="settings-actions">
        <button class="btn" type="button" disabled={props.syncBusy} onClick={props.onEnableSync}>
          {props.syncBusy ? t("settings.syncing") : t("settings.enableSync")}
        </button>
      </div>
      <div class="field-row">
        <input
          class="text-input"
          type="text"
          placeholder={t("settings.gistPlaceholder")}
          value={props.gistInput}
          onInput={(event) => props.onGistInput(event.currentTarget.value)}
        />
        <button
          class="btn"
          type="button"
          disabled={props.syncBusy || props.gistInput.trim() === ""}
          onClick={props.onLinkGist}
        >
          {t("settings.linkGist")}
        </button>
      </div>
    </>
  );
}

function SyncConnected(
  props: Pick<
    SettingsDialogProps,
    | "syncInfo"
    | "syncBusy"
    | "syncConfirmDelete"
    | "onSyncNow"
    | "onDisconnectSync"
    | "onRequestDeleteSync"
    | "onDeleteSync"
  > & { gistId: string },
) {
  return (
    <>
      <p class="settings-line">
        {t("settings.connectedGist")} <strong class="mono">{props.gistId}</strong>
      </p>
      <Show when={props.syncInfo?.lastSync}>
        {(last) => (
          <p class="settings-line muted">
            {t("settings.lastSync", {
              date: new Date(last().at * 1000).toLocaleString(locale()),
              added: last().added,
              updated: last().updated,
              removed: last().removed,
              rules: last().rules,
            })}
          </p>
        )}
      </Show>
      <div class="settings-actions">
        <button class="btn" type="button" disabled={props.syncBusy} onClick={props.onSyncNow}>
          {props.syncBusy ? t("settings.syncing") : t("settings.syncNow")}
        </button>
        <button
          class="btn"
          type="button"
          disabled={props.syncBusy}
          onClick={props.onDisconnectSync}
        >
          {t("settings.disconnect")}
        </button>
        <Show
          when={props.syncConfirmDelete}
          fallback={
            <button
              class="btn btn-danger-ghost"
              type="button"
              disabled={props.syncBusy}
              onClick={() => props.onRequestDeleteSync(true)}
            >
              {t("settings.deleteGist")}
            </button>
          }
        >
          <button
            class="btn btn-danger"
            type="button"
            disabled={props.syncBusy}
            onClick={props.onDeleteSync}
          >
            {t("settings.confirmDelete")}
          </button>
          <button
            class="btn btn-ghost"
            type="button"
            disabled={props.syncBusy}
            onClick={() => props.onRequestDeleteSync(false)}
          >
            {t("common.cancel")}
          </button>
        </Show>
      </div>
    </>
  );
}

function SyncConflicts(
  props: Pick<SettingsDialogProps, "syncConflicts" | "syncBusy" | "onResolveConflicts">,
) {
  return (
    <div class="sync-conflicts">
      <p class="settings-line sync-conflicts-title">{t("settings.syncConflictsTitle")}</p>
      <p class="settings-line muted">{t("settings.syncConflictsHint")}</p>
      <For each={props.syncConflicts}>
        {(conflict) => (
          <div class="sync-conflict">
            <span class="sync-conflict-detail">{conflict.detail}</span>
            <div class="settings-actions">
              <button
                class="btn btn-sm"
                type="button"
                disabled={props.syncBusy}
                onClick={() => props.onResolveConflicts([{ conflict, side: "local" }])}
              >
                {t("settings.keepLocal")}
              </button>
              <button
                class="btn btn-sm"
                type="button"
                disabled={props.syncBusy}
                onClick={() => props.onResolveConflicts([{ conflict, side: "remote" }])}
              >
                {t("settings.takeRemote")}
              </button>
            </div>
          </div>
        )}
      </For>
      <div class="settings-actions">
        <button
          class="btn btn-sm"
          type="button"
          disabled={props.syncBusy}
          onClick={() =>
            props.onResolveConflicts(
              props.syncConflicts.map((conflict) => ({
                conflict,
                side: "local" as const,
              })),
            )
          }
        >
          {t("settings.keepAllLocal")}
        </button>
        <button
          class="btn btn-sm"
          type="button"
          disabled={props.syncBusy}
          onClick={() =>
            props.onResolveConflicts(
              props.syncConflicts.map((conflict) => ({
                conflict,
                side: "remote" as const,
              })),
            )
          }
        >
          {t("settings.takeAllRemote")}
        </button>
      </div>
    </div>
  );
}

function SyncGistList(
  props: Pick<
    SettingsDialogProps,
    "gists" | "syncBusy" | "syncInfo" | "onRefreshGists" | "onUseGist"
  >,
) {
  return (
    <>
      <div class="gist-list-head">
        <span class="settings-line muted">{t("settings.availableGists")}</span>
        <button
          class="btn btn-sm"
          type="button"
          disabled={props.syncBusy}
          onClick={props.onRefreshGists}
        >
          {t("settings.refreshGists")}
        </button>
      </div>
      <Show
        when={props.gists.length > 0}
        fallback={<p class="settings-line muted">{t("settings.noGists")}</p>}
      >
        <div class="gist-list">
          <For each={props.gists}>
            {(gist) => (
              <div class="gist-row">
                <div class="gist-info">
                  <span class="gist-id mono">{gist.id}</span>
                  <span class="gist-meta muted">
                    {gist.description ?? t("settings.gistDefaultDescription")}
                    <Show when={gist.updatedAt}>
                      {(updated) => <span> · {new Date(updated()).toLocaleString(locale())}</span>}
                    </Show>
                  </span>
                </div>
                <button
                  class="btn btn-sm"
                  type="button"
                  disabled={props.syncBusy || props.syncInfo?.gistId === gist.id}
                  onClick={() => props.onUseGist(gist.id)}
                >
                  {props.syncInfo?.gistId === gist.id
                    ? t("settings.currentGist")
                    : t("settings.useGist")}
                </button>
              </div>
            )}
          </For>
        </div>
      </Show>
    </>
  );
}

export function SettingsSync(props: SyncProps) {
  return (
    <section class="settings-card">
      <div class="settings-title">{t("settings.syncTitle")}</div>
      <Show
        when={props.syncInfo?.gistId}
        fallback={
          <SyncDisconnected
            syncBusy={props.syncBusy}
            gistInput={props.gistInput}
            onEnableSync={props.onEnableSync}
            onGistInput={props.onGistInput}
            onLinkGist={props.onLinkGist}
          />
        }
      >
        {(gistId) => (
          <SyncConnected
            gistId={gistId()}
            syncInfo={props.syncInfo}
            syncBusy={props.syncBusy}
            syncConfirmDelete={props.syncConfirmDelete}
            onSyncNow={props.onSyncNow}
            onDisconnectSync={props.onDisconnectSync}
            onRequestDeleteSync={props.onRequestDeleteSync}
            onDeleteSync={props.onDeleteSync}
          />
        )}
      </Show>
      <Show when={props.syncConflicts.length > 0}>
        <SyncConflicts
          syncConflicts={props.syncConflicts}
          syncBusy={props.syncBusy}
          onResolveConflicts={props.onResolveConflicts}
        />
      </Show>
      <Show when={props.syncMessage}>{(msg) => <p class="settings-line muted">{msg()}</p>}</Show>
      <Show when={props.githubStatus?.authenticated}>
        <SyncGistList
          gists={props.gists}
          syncBusy={props.syncBusy}
          syncInfo={props.syncInfo}
          onRefreshGists={props.onRefreshGists}
          onUseGist={props.onUseGist}
        />
      </Show>
    </section>
  );
}
