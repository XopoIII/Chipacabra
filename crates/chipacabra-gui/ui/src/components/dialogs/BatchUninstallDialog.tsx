import { For, Show } from "solid-js";
import { t } from "../../i18n";
import type { BatchPlanItem, UninstallPlan } from "../../types";
import { plural, resolveText } from "../../utils";
import { ModalBackdrop } from "./ModalBackdrop";
import { isWslPlan, resolvePlanNote } from "./dialogHelpers";
import { UninstallPlanItem } from "./UninstallPlanItem";

function BatchPlanGroup(props: {
  entry: BatchPlanItem;
  selected: string[];
  busy: boolean;
  onToggleItem: (id: string) => void;
  onToggleAll: (plan: UninstallPlan) => void;
}) {
  const plan = () => props.entry.plan;
  const allSelected = () =>
    plan().items.length > 0 && plan().items.every((item) => props.selected.includes(item.id));

  return (
    <div class="group-card">
      <div class="group-head">
        <span class="group-toggle">
          <span class="group-title">{plan().name}</span>
          <Show when={plan().adminRequired}>
            <span class="chip">{t("common.admin")}</span>
          </Show>
        </span>
      </div>
      <div class="group-body">
        <div class="modal-subtitle mono">
          {resolveText(plan().methodMessage, plan().method)}
          {plan().bundlePath ? ` · ${plan().bundlePath}` : ""}
        </div>
        <Show when={plan().command}>
          {(cmd) => (
            <div class="cli-box">
              <span class="cli-code" title={cmd()}>
                {cmd()}
              </span>
            </div>
          )}
        </Show>
        <Show when={isWslPlan(plan())}>
          <p class="plan-note">{t("uninstall.batchWslNote")}</p>
        </Show>
        <Show when={plan().items.length > 0}>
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
                  checked={props.selected.includes(item.id)}
                  busy={props.busy}
                  showNote={false}
                  onToggle={() => props.onToggleItem(item.id)}
                />
              )}
            </For>
          </div>
        </Show>
        <For each={plan().notes}>
          {(note, index) => <p class="plan-note">{resolvePlanNote(plan(), note, index())}</p>}
        </For>
      </div>
    </div>
  );
}

export function BatchUninstallDialog(props: {
  pending: BatchPlanItem[] | null;
  selections: Record<string, string[]>;
  busy: boolean;
  onToggleItem: (key: string, id: string) => void;
  onToggleAll: (key: string, plan: UninstallPlan) => void;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const pending = () => props.pending ?? [];

  return (
    <Show when={props.pending && props.pending.length > 0}>
      <ModalBackdrop label={t("uninstall.batchAria")} onClose={props.onClose}>
        <div class="modal-head">
          <div>
            <div class="modal-title">{t("uninstall.batchTitle", { count: pending().length })}</div>
          </div>
        </div>
        <div class="modal-body">
          <For each={pending()}>
            {(entry) => (
              <BatchPlanGroup
                entry={entry}
                selected={props.selections[entry.key] ?? []}
                busy={props.busy}
                onToggleItem={(id) => props.onToggleItem(entry.key, id)}
                onToggleAll={(plan) => props.onToggleAll(entry.key, plan)}
              />
            )}
          </For>
          <p class="plan-note warn">{t("uninstall.batchAdminNote")}</p>
        </div>
        <div class="modal-footer">
          <button class="btn btn-ghost" type="button" disabled={props.busy} onClick={props.onClose}>
            {t("common.cancel")}
          </button>
          <button
            class="btn btn-danger"
            type="button"
            disabled={props.busy}
            onClick={props.onConfirm}
          >
            {t("uninstall.batchConfirm", { count: pending().length })}
          </button>
        </div>
      </ModalBackdrop>
    </Show>
  );
}
