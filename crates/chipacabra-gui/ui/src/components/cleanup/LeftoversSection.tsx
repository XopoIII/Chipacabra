import { For, Show, createMemo, createSignal } from "solid-js";
import Check from "lucide-solid/icons/check";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import type { LeftoverView } from "../../types";
import { formatBytes } from "../../utils";
import { groupLeftovers } from "./helpers";
import { LeftoverGroupCard } from "./LeftoverGroupCard";
import type { CleanupViewProps, LeftoverGroup } from "./types";

export function LeftoversSection(props: { view: CleanupViewProps }) {
  const [collapsedKinds, setCollapsedKinds] = createSignal<Set<string>>(new Set());
  const [confirmAllLeftovers, setConfirmAllLeftovers] = createSignal(false);
  const [confirmAllGroup, setConfirmAllGroup] = createSignal<string | null>(null);
  const groups = createMemo<LeftoverGroup[]>(() => groupLeftovers(props.view.leftovers));
  const leftoverBlocked = (item: LeftoverView) => Boolean(props.view.isLeftoverBlocked?.(item));
  const anyLeftoverBlocked = () => props.view.leftovers.some(leftoverBlocked);

  function toggleKind(kind: string) {
    setCollapsedKinds((previous) => {
      const next = new Set(previous);
      if (next.has(kind)) next.delete(kind);
      else next.add(kind);
      return next;
    });
  }

  function onDeleteAll() {
    if (confirmAllLeftovers()) {
      props.view.onConfirmDeleteAll(props.view.leftovers);
      setConfirmAllLeftovers(false);
    } else {
      setConfirmAllLeftovers(true);
    }
  }

  return (
    <Show
      when={props.view.leftovers.length > 0}
      fallback={
        <div class="empty-state">
          <span class="empty-badge">
            <Check class="icon-svg" aria-hidden="true" />
          </span>
          <span class="empty-title">{t("cleanup.emptyTitle")}</span>
          <span class="empty-desc">{t("cleanup.emptyDesc")}</span>
        </div>
      }
    >
      <div class="section-bar">
        <span class="section-label">
          {t("cleanup.leftovers", { count: props.view.leftovers.length })}
        </span>
        <div class="section-actions">
          <Show when={props.view.totalBytes > 0}>
            <span class="chip accent">
              {t("cleanup.free", { size: formatBytes(props.view.totalBytes) })}
            </span>
          </Show>
          <div class={`confirm-anchor${confirmAllLeftovers() ? " bulk-confirm" : ""}`}>
            <Show when={confirmAllLeftovers()}>
              <button
                class="icon-btn confirm-cancel"
                type="button"
                aria-label={t("cleanup.cancelDeleteAria")}
                disabled={props.view.busy}
                onClick={() => setConfirmAllLeftovers(false)}
              >
                <X class="icon-svg" aria-hidden="true" />
              </button>
            </Show>
            <button
              class={`btn btn-sm confirm-button${confirmAllLeftovers() ? " btn-danger" : ""}`}
              type="button"
              aria-label={
                confirmAllLeftovers() ? t("cleanup.confirmDeleteAll") : t("cleanup.deleteAll")
              }
              disabled={props.view.busy || anyLeftoverBlocked()}
              onClick={onDeleteAll}
            >
              <span class="confirm-label-stack">
                <span class="confirm-label-measure" aria-hidden="true">
                  {t("cleanup.confirmDeleteAll")}
                </span>
                <span class="confirm-label">
                  {confirmAllLeftovers() ? t("cleanup.confirmDeleteAll") : t("cleanup.deleteAll")}
                </span>
              </span>
            </button>
          </div>
        </div>
      </div>

      <For each={groups()}>
        {(group) => (
          <LeftoverGroupCard
            view={props.view}
            group={group}
            open={!collapsedKinds().has(group.kind)}
            onToggle={() => toggleKind(group.kind)}
            confirmGroup={confirmAllGroup}
            setConfirmGroup={setConfirmAllGroup}
            isBlocked={leftoverBlocked}
          />
        )}
      </For>
    </Show>
  );
}
