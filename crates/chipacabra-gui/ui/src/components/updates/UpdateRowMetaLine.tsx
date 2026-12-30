import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { formatDateOnly, sourceLabel } from "../../utils";

export function UpdateRowMetaLine(props: { update: UpdateView }) {
  return (
    <Show when={sourceLabel(props.update) || props.update.installDate || props.update.lastUpdated}>
      <span class="row-meta-line">
        <Show when={sourceLabel(props.update)}>
          {(source) => (
            <span class="row-meta-item">{t("updates.sourceLabel", { source: source() })}</span>
          )}
        </Show>
        <Show when={props.update.installDate}>
          {(date) => (
            <span class="row-meta-item">{t("updates.installedOn", { date: date() })}</span>
          )}
        </Show>
        <Show when={props.update.lastUpdated}>
          {(timestamp) => (
            <span class="row-meta-item">
              {t("updates.lastUpdatedOn", { date: formatDateOnly(timestamp()) })}
            </span>
          )}
        </Show>
      </span>
    </Show>
  );
}
