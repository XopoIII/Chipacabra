import { Show } from "solid-js";
import { t } from "../../i18n";
import type { LeftoverView } from "../../types";
import { formatBytes, leftoverKindLabel, leftoverRiskLabel, resolveText } from "../../utils";
import { AppHero } from "./AppHero";
import { PathMetaRow } from "./PathMetaRow";
import type { InspectorProps } from "./types";

export function LeftoverInspector(props: { view: InspectorProps; item: LeftoverView }) {
  const blocked = () => props.view.cleanBlocked ?? props.view.busy;

  return (
    <>
      <AppHero name={props.item.name}>
        <span class="chip">{leftoverKindLabel(props.item.kind)}</span>
        <Show when={props.item.risk && props.item.risk !== "safe"}>
          <span class="chip warn">{leftoverRiskLabel(props.item.risk ?? "")}</span>
        </Show>
      </AppHero>

      <div class="inspector-actions">
        <button
          class="btn btn-danger"
          type="button"
          disabled={blocked()}
          title={blocked() ? t("operation.blocked") : undefined}
          onClick={() => props.view.onCleanLeftover(props.item)}
        >
          {t("inspector.cleanLeftover")}
        </button>
      </div>

      <div class="meta-section">
        <span class="meta-heading">{t("inspector.evidence")}</span>
        <div class="meta-table">
          <Show when={props.item.sizeBytes}>
            {(size) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.size")}</span>
                <span class="meta-val mono">{formatBytes(size())}</span>
              </div>
            )}
          </Show>
          <div class="meta-row">
            <span class="meta-key">{t("inspector.detail")}</span>
            <span class="meta-val">{resolveText(props.item.detailMessage, props.item.detail)}</span>
          </div>
          <Show when={props.item.reason}>
            {(reason) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.reason")}</span>
                <span class="meta-val">{resolveText(props.item.reasonMessage, reason())}</span>
              </div>
            )}
          </Show>
          <Show when={props.item.path}>
            {(path) => (
              <PathMetaRow
                label={t("inspector.path")}
                path={path()}
                onReveal={props.view.onRevealPath}
              />
            )}
          </Show>
        </div>
      </div>
    </>
  );
}
