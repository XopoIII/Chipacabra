import { Show, createEffect, createSignal } from "solid-js";
import { t } from "../../i18n";
import type { StartupDeleteDialogState } from "../../types";
import { ModalBackdrop } from "./ModalBackdrop";

export function StartupDeleteDialog(props: {
  dialog: StartupDeleteDialogState | null;
  busy: boolean;
  onConfirm: (cleanRelated: boolean, uninstallApp: boolean) => void;
  onClose: () => void;
}) {
  const [cleanRelated, setCleanRelated] = createSignal(true);
  const [uninstallApp, setUninstallApp] = createSignal(false);

  createEffect(
    () => props.dialog?.entry.id,
    () => {
      setCleanRelated(true);
      setUninstallApp(false);
    },
  );

  const destructiveService = () =>
    props.dialog?.entry.source === "service" || props.dialog?.entry.source === "driver";

  return (
    <Show when={props.dialog}>
      {(dialog) => (
        <ModalBackdrop label={t("startup.delete.aria")} onClose={props.onClose}>
          <div class="modal-head">
            <div>
              <div class="modal-title">
                {t("startup.delete.title", { name: dialog().entry.name })}
              </div>
              <div class="modal-subtitle mono">{dialog().entry.location}</div>
            </div>
          </div>
          <div class="modal-body">
            <label class="plan-item" aria-label={t("startup.delete.entry")}>
              <input type="checkbox" checked disabled onChange={() => {}} />
              <span class="plan-item-body">
                <span class="plan-item-head">
                  <span class="plan-item-label">{t("startup.delete.entry")}</span>
                </span>
                <span class="plan-item-path">{dialog().entry.source}</span>
              </span>
            </label>

            <label class="plan-item" aria-label={t("startup.delete.leftovers")}>
              <input
                type="checkbox"
                checked={cleanRelated()}
                disabled={props.busy}
                onChange={() => setCleanRelated((value) => !value)}
              />
              <span class="plan-item-body">
                <span class="plan-item-head">
                  <span class="plan-item-label">{t("startup.delete.leftovers")}</span>
                </span>
                <span class="plan-item-path">{t("startup.delete.leftoversNote")}</span>
              </span>
            </label>

            <Show when={dialog().linkedApp}>
              {(linked) => (
                <label
                  class="plan-item"
                  aria-label={t("startup.delete.uninstallApp", { name: linked().name })}
                >
                  <input
                    type="checkbox"
                    checked={uninstallApp()}
                    disabled={props.busy}
                    onChange={() => setUninstallApp((value) => !value)}
                  />
                  <span class="plan-item-body">
                    <span class="plan-item-head">
                      <span class="plan-item-label">
                        {t("startup.delete.uninstallApp", { name: linked().name })}
                      </span>
                    </span>
                    <span class="plan-item-path">{t("startup.delete.uninstallAppNote")}</span>
                  </span>
                </label>
              )}
            </Show>

            <Show when={!dialog().linkedApp}>
              <p class="plan-note">{t("startup.delete.noApp")}</p>
            </Show>

            <Show when={destructiveService()}>
              <p class="plan-note warn">{t("startup.delete.serviceWarning")}</p>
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
              onClick={() => props.onConfirm(cleanRelated(), uninstallApp())}
            >
              {t("startup.delete.confirm")}
            </button>
          </div>
        </ModalBackdrop>
      )}
    </Show>
  );
}
