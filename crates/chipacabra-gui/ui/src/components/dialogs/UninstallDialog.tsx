import { For, Show } from "solid-js";
import { t } from "../../i18n";
import type { UninstallPlan } from "../../types";
import { plural, resolveText } from "../../utils";
import { ModalBackdrop } from "./ModalBackdrop";
import { resolvePlanNote } from "./dialogHelpers";
import { UninstallPlanItem } from "./UninstallPlanItem";

export function UninstallDialog(props: {
  pending: { key: string; plan: UninstallPlan } | null;
  selectedIds: Set<string>;
  busy: boolean;
  onToggleItem: (id: string) => void;
  onToggleAll: (plan: UninstallPlan) => void;
  onConfirm: (plan: UninstallPlan, key: string) => void;
  onClose: () => void;
}) {
  return (
    <Show when={props.pending}>
      {(pending) => {
        const plan = () => pending().plan;
        const allSelected = () => plan().items.every((item) => props.selectedIds.has(item.id));
        return (
          <ModalBackdrop label={t("uninstall.aria")}>
            <div class="modal-head">
              <div>
                <div class="modal-title">{t("uninstall.title", { name: plan().name })}</div>
                <div class="modal-subtitle mono">
                  {plan().method === "manual"
                    ? t("uninstall.appBundle")
                    : resolveText(plan().methodMessage, plan().method)}
                  {plan().bundlePath ? ` · ${plan().bundlePath}` : ""}
                </div>
              </div>
            </div>

            <div class="modal-body">
              <Show when={plan().command}>
                {(cmd) => (
                  <div class="cli-box">
                    <span class="cli-code" title={cmd()}>
                      {cmd()}
                    </span>
                  </div>
                )}
              </Show>

              <Show
                when={plan().items.length > 0}
                fallback={
                  plan().autoCleanup || plan().notes.length === 0 ? (
                    <p class="plan-note">
                      {plan().autoCleanup ? t("uninstall.autoCleanup") : t("uninstall.noLeftovers")}
                    </p>
                  ) : null
                }
              >
                <div class="section-bar">
                  <span class="section-label">
                    {plural(plan().items.length, "uninstall.leftoversFound")}
                  </span>
                  <button
                    class="btn btn-sm"
                    type="button"
                    disabled={props.busy}
                    onClick={() => props.onToggleAll(plan())}
                  >
                    {allSelected() ? t("uninstall.clear") : t("uninstall.selectAll")}
                  </button>
                </div>
                <div class="plan-list">
                  <For each={plan().items}>
                    {(item) => (
                      <UninstallPlanItem
                        item={item}
                        checked={props.selectedIds.has(item.id)}
                        busy={props.busy}
                        showNote
                        onToggle={() => props.onToggleItem(item.id)}
                      />
                    )}
                  </For>
                </div>
              </Show>

              <For each={plan().notes}>
                {(note, index) => <p class="plan-note">{resolvePlanNote(plan(), note, index())}</p>}
              </For>

              <Show when={plan().adminRequired && props.selectedIds.size > 0}>
                <p class="plan-note warn">{t("uninstall.adminNote")}</p>
              </Show>
            </div>

            <div class="modal-footer">
              <button
                class="btn btn-ghost"
                type="button"
                disabled={props.busy}
                onClick={props.onClose}
              >
                {t("common.cancel")}
              </button>
              <button
                class="btn btn-danger"
                type="button"
                disabled={props.busy}
                onClick={() => props.onConfirm(plan(), pending().key)}
              >
                {t("inspector.uninstall")}
              </button>
            </div>
          </ModalBackdrop>
        );
      }}
    </Show>
  );
}
