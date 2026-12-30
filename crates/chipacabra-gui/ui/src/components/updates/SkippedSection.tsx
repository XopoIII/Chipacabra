import { For, Show } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import { t } from "../../i18n";
import type { UpdatesViewProps } from "./types";
import { SkippedRow } from "./SkippedRow";

export function SkippedSection(props: { view: UpdatesViewProps }) {
  return (
    <Show when={props.view.skipped.length > 0}>
      <div class="group-card">
        <div class="group-head">
          <button
            class="group-toggle"
            type="button"
            aria-expanded={props.view.skippedOpen ? "true" : "false"}
            onClick={props.view.onToggleSkipped}
          >
            <span class={`group-caret${props.view.skippedOpen ? " open" : ""}`}>
              <ChevronRight class="icon-svg" aria-hidden="true" />
            </span>
            <span class="group-title">{t("updates.skipped")}</span>
            <span class="group-count">{props.view.skipped.length}</span>
          </button>
        </div>
        <Show when={props.view.skippedOpen}>
          <div class="group-body">
            <For each={props.view.skipped}>
              {(update) => <SkippedRow view={props.view} update={update} />}
            </For>
          </div>
        </Show>
      </div>
    </Show>
  );
}
