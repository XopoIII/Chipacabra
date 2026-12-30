import { Show } from "solid-js";
import ArrowRight from "lucide-solid/icons/arrow-right";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { displayVersion, type VersionBump } from "../../utils";

export function VersionCard(props: { update: UpdateView; bump: VersionBump }) {
  return (
    <div class="version-card">
      <div class="version-card-row">
        <div class="version-card-block">
          <span class="version-card-label">{t("inspector.installed")}</span>
          <span class="version-card-value" title={props.update.version ?? undefined}>
            {displayVersion(props.update.version)}
          </span>
          <Show when={props.update.currentReleased}>
            {(date) => <span class="ver-date">{date()}</span>}
          </Show>
        </div>
        <span class="ver-arrow">
          <ArrowRight class="icon-svg" aria-hidden="true" />
        </span>
        <div class="version-card-block right">
          <span class="version-card-label">{t("inspector.available")}</span>
          <span
            class={`version-card-value${props.bump === "major" ? " major" : " accent"}`}
            title={props.update.available}
          >
            {displayVersion(props.update.available)}
          </span>
          <Show when={props.update.availableReleased}>
            {(date) => <span class="ver-date">{date()}</span>}
          </Show>
        </div>
      </div>
    </div>
  );
}
