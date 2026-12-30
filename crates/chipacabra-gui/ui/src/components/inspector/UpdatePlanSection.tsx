import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpgradePlanView } from "../../types";
import { resolveText } from "../../utils";
import { CopyLabeledButton } from "./CopyControls";
import type { CopyController } from "./types";

export function UpdatePlanSection(props: { plan: UpgradePlanView; copy: CopyController }) {
  return (
    <div class="meta-section">
      <span class="meta-heading">{t("inspector.execution")}</span>
      <Show
        when={props.plan.command}
        fallback={
          <div class="notes-card">
            <span class="notes-content">
              {resolveText(props.plan.mechanism, props.plan.mechanism.fallback)}
            </span>
          </div>
        }
      >
        {(cmd) => (
          <div class="cli-box">
            <span class="cli-code" title={cmd()}>
              {cmd()}
            </span>
            <CopyLabeledButton
              active={props.copy.copiedKey() === "underlying"}
              ariaLabel={t("inspector.copyCommand")}
              onClick={() => props.copy.copyValue("underlying", cmd())}
            />
          </div>
        )}
      </Show>
      <Show when={props.plan.requiresAdmin || props.plan.verification.length > 0}>
        <div class="meta-table">
          <Show when={props.plan.requiresAdmin}>
            <div class="meta-row">
              <span class="meta-key">{t("inspector.elevation")}</span>
              <span class="meta-val">
                <span class="chip warn">{t("inspector.adminRequired")}</span>
              </span>
            </div>
          </Show>
          <Show when={props.plan.verification.length > 0}>
            <div class="meta-row">
              <span class="meta-key">{t("inspector.verification")}</span>
              <span class="meta-val">
                {props.plan.verification
                  .map((item) => resolveText(item, item.fallback))
                  .join(" · ")}
              </span>
            </div>
          </Show>
        </div>
      </Show>
    </div>
  );
}
