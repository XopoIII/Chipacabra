import { For, Show } from "solid-js";
import ChevronRight from "lucide-solid/icons/chevron-right";
import { t } from "../../i18n";
import type { WslGroup } from "../../types";
import { keyOf, wslManagers } from "../../utils";
import type { UpdatesViewProps } from "./types";
import { ViewUpdateRow } from "./ViewUpdateRow";

function WslGroupCard(props: { view: UpdatesViewProps; group: WslGroup }) {
  const expanded = () => props.view.expandedDistros.has(props.group.distro);
  const selectedInGroup = () =>
    props.group.updates.filter((update) => props.view.selected.has(keyOf(update))).length;

  return (
    <div class="group-card">
      <div class="group-head wsl-group-head">
        <button
          class="group-toggle wsl-group-toggle"
          type="button"
          aria-expanded={expanded() ? "true" : "false"}
          onClick={() => props.view.onToggleDistro(props.group.distro)}
        >
          <span class={`group-caret${expanded() ? " open" : ""}`}>
            <ChevronRight class="icon-svg" aria-hidden="true" />
          </span>
          <span class="chip fam-wsl">WSL</span>
          <span class="group-title">{props.group.distro}</span>
          <span class="group-count">{props.group.updates.length}</span>
          <span class="group-meta wsl-group-meta">{wslManagers(props.group)}</span>
        </button>
        <div class="group-actions">
          <button
            class="btn btn-sm"
            type="button"
            disabled={props.view.busy}
            onClick={() => props.view.onInstallWslGroup(props.group)}
          >
            {selectedInGroup() > 0
              ? t("updates.updateInDistro", {
                  count: selectedInGroup(),
                  distro: props.group.distro,
                })
              : t("updates.updateAllInDistro", { distro: props.group.distro })}
          </button>
          <button
            class="btn btn-sm btn-danger"
            type="button"
            disabled={props.view.busy}
            onClick={() => props.view.onUninstallWslGroup(props.group)}
          >
            {selectedInGroup() > 0
              ? t("updates.uninstallInDistro", {
                  count: selectedInGroup(),
                  distro: props.group.distro,
                })
              : t("updates.uninstallAllInDistro", { distro: props.group.distro })}
          </button>
        </div>
      </div>
      <Show when={expanded()}>
        <div class="group-body">
          <For each={props.group.updates}>
            {(update) => (
              <ViewUpdateRow
                view={props.view}
                update={update}
                disableCheck={update.manager === "pacman"}
              />
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}

export function WslGroupsSection(props: { view: UpdatesViewProps }) {
  return (
    <Show when={props.view.wslGroups.length > 0}>
      <div class="section-bar">
        <span class="section-label">{t("updates.wslDistributions")}</span>
      </div>
      <For each={props.view.wslGroups}>
        {(group) => <WslGroupCard view={props.view} group={group} />}
      </For>
    </Show>
  );
}
