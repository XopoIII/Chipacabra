import { For, Show } from "solid-js";
import { t } from "../../i18n";
import { formatBytes, providerChipClass } from "../../utils";
import type { InspectorProps } from "./types";

export function InspectorOverview(props: { view: InspectorProps }) {
  return (
    <>
      <div class="overview-grid">
        <div class="stat-card">
          <span class={`stat-value${props.view.updatesCount > 0 ? " accent" : " fresh"}`}>
            {props.view.updatesCount}
          </span>
          <span class="stat-label">{t("inspector.stat.pending")}</span>
        </div>
        <div class="stat-card">
          <span class="stat-value fresh">{props.view.upToDateCount}</span>
          <span class="stat-label">{t("inspector.stat.upToDate")}</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">
            {props.view.leftoverBytes > 0
              ? formatBytes(props.view.leftoverBytes)
              : props.view.leftoversCount}
          </span>
          <span class="stat-label">{t("inspector.stat.reclaimable")}</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{props.view.unmanagedCount}</span>
          <span class="stat-label">{t("inspector.stat.noSource")}</span>
        </div>
      </div>
      <Show when={props.view.providers.length > 0}>
        <div class="meta-section">
          <span class="meta-heading">{t("inspector.activeProviders")}</span>
          <div class="inspector-chips">
            <For each={props.view.providers} keyed={([provider]) => provider}>
              {(entry) => (
                <span class={providerChipClass(entry()[0])}>
                  {entry()[0]} · {entry()[1]}
                </span>
              )}
            </For>
          </div>
        </div>
      </Show>
    </>
  );
}
