import { Show } from "solid-js";
import { t } from "../../i18n";
import type { StartupEntry } from "../../types";
import {
  startupScopeLabel,
  startupSourceChipClass,
  startupSourceLabel,
  startupStateLabel,
  startupTriggerLabel,
} from "../../utils/startupCategories";
import { AppHero } from "./AppHero";
import type { InspectorProps } from "./types";

function MetaRow(props: { label: string; value: string | null | undefined; mono?: boolean }) {
  return (
    <Show when={props.value}>
      <div class="meta-row">
        <span class="meta-key">{props.label}</span>
        <span class={`meta-val${props.mono === false ? "" : " mono"}`}>{props.value}</span>
      </div>
    </Show>
  );
}

export function StartupInspector(props: { view: InspectorProps; entry: StartupEntry }) {
  const entry = () => props.entry;
  const blocked = () => Boolean(props.view.startupBusyId);
  const linked = () => (props.view.startupLinkedApp ? props.view.startupLinkedApp(entry()) : null);

  function actionButton(
    kind: "stop" | "start" | "disable" | "enable",
    label: string,
    allowed: boolean,
  ) {
    return (
      <button
        class="btn"
        type="button"
        disabled={blocked() || !allowed}
        onClick={() => props.view.onStartupAction?.(entry(), kind)}
      >
        {label}
      </button>
    );
  }

  return (
    <>
      <AppHero name={entry().name} publisher={entry().publisher}>
        <span class={startupSourceChipClass(entry())}>{startupSourceLabel(entry().source)}</span>
        <span class="chip">{startupStateLabel(entry().state)}</span>
        <span class="chip">{startupTriggerLabel(entry().trigger)}</span>
        <span class="chip">{startupScopeLabel(entry().scope)}</span>
        <Show when={entry().hidden}>
          <span class="chip warn">{t("startup.flagHidden")}</span>
        </Show>
        <Show when={entry().orphaned}>
          <span class="chip warn">{t("startup.flagOrphaned")}</span>
        </Show>
      </AppHero>

      <div class="inspector-actions startup-actions">
        <Show when={entry().running !== null || entry().canStop || entry().canStart}>
          <Show
            when={entry().running === true}
            fallback={actionButton("start", t("startup.actionStart"), entry().canStart)}
          >
            {actionButton("stop", t("startup.actionStop"), entry().canStop)}
          </Show>
        </Show>
        <Show
          when={entry().state === "disabled"}
          fallback={actionButton("disable", t("startup.actionDisable"), entry().canToggle)}
        >
          {actionButton("enable", t("startup.actionEnable"), entry().canToggle)}
        </Show>
        <Show when={linked()}>
          {(app) => (
            <button
              class="btn"
              type="button"
              disabled={blocked()}
              onClick={() => props.view.onStartupOpenApp?.(app())}
            >
              {t("startup.actionApp")}
            </button>
          )}
        </Show>
        <button
          class="btn btn-danger"
          type="button"
          disabled={blocked() || !entry().canDelete}
          onClick={() => props.view.onStartupDelete?.(entry())}
        >
          {t("startup.actionDelete")}
        </button>
      </div>

      <Show when={props.view.startupError}>
        {(error) => <p class="plan-note warn">{error()}</p>}
      </Show>

      <div class="meta-section">
        <span class="meta-heading">{t("startup.detailsHeading")}</span>
        <div class="meta-table">
          <MetaRow label={t("startup.fieldProgram")} value={entry().program} />
          <MetaRow label={t("startup.fieldCommand")} value={entry().command} />
          <MetaRow label={t("startup.fieldLocation")} value={entry().location} />
          <MetaRow label={t("startup.fieldLive")} value={entry().live} />
          <MetaRow label={t("startup.fieldDetail")} value={entry().detail} mono={false} />
          <MetaRow label="ID" value={entry().id} />
        </div>
      </div>
    </>
  );
}
