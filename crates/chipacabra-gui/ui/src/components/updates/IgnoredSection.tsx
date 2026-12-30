import { For, Show } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import { t } from "../../i18n";
import type { UpdatesViewProps } from "./types";
import { ViewUpdateRow } from "./ViewUpdateRow";

export function IgnoredSection(props: { view: UpdatesViewProps }) {
  return (
    <Show when={props.view.ignoredUpdates.length > 0}>
      <div class="group-card">
        <div class="group-head">
          <button
            class="group-toggle"
            type="button"
            aria-expanded={props.view.ignoredOpen ? "true" : "false"}
            onClick={props.view.onToggleIgnored}
          >
            <span class={`group-caret${props.view.ignoredOpen ? " open" : ""}`}>
              <ChevronRight class="icon-svg" aria-hidden="true" />
            </span>
            <span class="group-title">{t("updates.ignoredSources")}</span>
            <span class="group-count">{props.view.ignoredUpdates.length}</span>
          </button>
        </div>
        <Show when={props.view.ignoredOpen}>
          <div class="group-body">
            <For each={props.view.ignoredUpdates}>
              {(update) => <ViewUpdateRow view={props.view} update={update} />}
            </For>
          </div>
        </Show>
      </div>
    </Show>
  );
}
