import { For, Show } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import { providerChipClass } from "../../utils";
import type { UpdatesViewProps } from "./types";
import { ViewUpdateRow } from "./ViewUpdateRow";

export function HostProviderGroupList(props: { view: UpdatesViewProps }) {
  return (
    <For each={props.view.providerGroups}>
      {(group) => {
        const open = () => !props.view.collapsedProviders.has(group.provider);
        return (
          <div class="group-card">
            <div class="group-head">
              <button
                class="group-toggle"
                type="button"
                aria-expanded={open() ? "true" : "false"}
                onClick={() => props.view.onToggleProviderGroup(group.provider)}
              >
                <span class={`group-caret${open() ? " open" : ""}`}>
                  <ChevronRight class="icon-svg" aria-hidden="true" />
                </span>
                <span class={providerChipClass(group.provider)}>{group.provider}</span>
                <span class="group-count">{group.updates.length}</span>
              </button>
            </div>
            <Show when={open()}>
              <div class="group-body">
                <For each={group.updates}>
                  {(update) => <ViewUpdateRow view={props.view} update={update} />}
                </For>
              </div>
            </Show>
          </div>
        );
      }}
    </For>
  );
}
