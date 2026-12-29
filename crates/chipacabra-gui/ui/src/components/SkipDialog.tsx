import { For, Show } from "solid-js";
import { t } from "../i18n";
import type { UpdateView } from "../types";

/** Duration choices offered by the GUI skip dialog. */
const SKIP_CHOICES: Array<number | null> = [null, 7, 30];

/** Dialog that asks whether a skipped version should be withheld permanently or temporarily. */
export function SkipDialog(props: {
  update: UpdateView | null;
  busy: boolean;
  onConfirm: (update: UpdateView, days: number | null) => void;
  onClose: () => void;
}) {
  return (
    <Show when={props.update}>
      {(update) => (
        <div
          class="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-label={t("skipDialog.title")}
          onClick={(event) => {
            if (event.target === event.currentTarget && !props.busy) props.onClose();
          }}
        >
          <div class="modal-card">
            <div class="modal-head">
              <div>
                <div class="modal-title">
                  {t("skipDialog.heading", {
                    name: update().name,
                    version: update().available,
                  })}
                </div>
                <div class="modal-subtitle">{t("skipDialog.desc")}</div>
              </div>
            </div>
            <div class="modal-body">
              <div class="skip-choice-list">
                <For each={SKIP_CHOICES}>
                  {(days) => (
                    <button
                      class={`btn${days === null ? " btn-primary" : ""}`}
                      type="button"
                      disabled={props.busy}
                      onClick={() => props.onConfirm(update(), days)}
                    >
                      {days === null
                        ? t("skipDialog.permanent")
                        : t("skipDialog.days", { count: String(days) })}
                    </button>
                  )}
                </For>
              </div>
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
            </div>
          </div>
        </div>
      )}
    </Show>
  );
}
