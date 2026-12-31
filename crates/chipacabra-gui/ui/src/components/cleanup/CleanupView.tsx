import { Show } from "solid-js";
import { t } from "../../i18n";
import { createMaintenanceController } from "./createMaintenanceController";
import { LeftoversSection } from "./LeftoversSection";
import { MaintenanceSection } from "./MaintenanceSection";
import type { CleanupViewProps } from "./types";

export function CleanupView(props: CleanupViewProps) {
  const controller = createMaintenanceController(props);

  return (
    <>
      <Show when={props.loading && props.leftovers.length === 0}>
        <div class="scan-card">
          <div class="scan-head">
            <span class="scan-title">{t("updates.scanning")}</span>
          </div>
          <span class="scan-stage-label">{t("progress.preparingCheck")}…</span>
        </div>
      </Show>
      <Show when={!props.loading || props.leftovers.length > 0}>
        <LeftoversSection view={props} />
      </Show>
      <MaintenanceSection view={props} controller={controller} />
    </>
  );
}
