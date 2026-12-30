import { For, Show, createSignal, onCleanup } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
// oxlint-disable-next-line import/no-unassigned-import -- xterm requires its stylesheet as a side-effect import
import "@xterm/xterm/css/xterm.css";
import { t } from "../i18n";
import type { AurSessionStart, AurSessionSummary } from "../types";
import { ModalBackdrop } from "./dialogs/ModalBackdrop";

export type AurConfirmState = {
  all: boolean;
  count: number;
  helpers: string[];
  helper: string | null;
};

/** Confirmation dialog for an interactive AUR helper update. */
export function AurConfirmDialog(props: {
  pending: AurConfirmState | null;
  busy: boolean;
  onSelectHelper: (helper: string) => void;
  onConfirm: () => void;
  onClose: () => void;
}) {
  return (
    <Show when={props.pending}>
      {(pending) => (
        <ModalBackdrop label={t("aur.confirmTitle", { count: String(pending().count) })}>
          <div class="modal-head">
            <div>
              <div class="modal-title">
                {pending().all
                  ? t("aur.confirmAllTitle")
                  : t("aur.confirmTitle", { count: String(pending().count) })}
              </div>
            </div>
          </div>
          <div class="modal-body">
            <p class="plan-note warn">{t("aur.confirmWarning")}</p>
            <Show when={pending().helpers.length > 1}>
              <div class="section-bar">
                <span class="section-label">{t("aur.helperLabel")}</span>
              </div>
              <div class="aur-helper-list" role="radiogroup" aria-label={t("aur.helperLabel")}>
                <For each={pending().helpers}>
                  {(helper) => (
                    <button
                      class={`btn btn-sm${
                        pending().helper === helper ? " btn-primary" : " btn-ghost"
                      }`}
                      type="button"
                      // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Helper choices are styled buttons; native radio inputs would alter the markup
                      role="radio"
                      aria-checked={pending().helper === helper ? "true" : "false"}
                      disabled={props.busy}
                      onClick={() => props.onSelectHelper(helper)}
                    >
                      {helper}
                    </button>
                  )}
                </For>
              </div>
            </Show>
            <Show when={pending().helpers.length === 1}>
              <p class="plan-note">
                {t("aur.helperSingle", { helper: pending().helpers.join(", ") })}
              </p>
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
              class="btn btn-primary"
              type="button"
              disabled={props.busy || !pending().helper}
              onClick={props.onConfirm}
            >
              {t("aur.runInTerminal")}
            </button>
          </div>
        </ModalBackdrop>
      )}
    </Show>
  );
}

function setupTerminal(
  host: HTMLDivElement,
  onFinished: (summary: AurSessionSummary) => void,
  onFailed: (message: string) => void,
): () => void {
  let disposed = false;
  const unlisteners: Array<() => void> = [];
  const listenerPromises: Array<Promise<void>> = [];
  const track = (promise: Promise<() => void>) => {
    listenerPromises.push(
      promise.then((unlisten) => {
        if (disposed) {
          unlisten();
          return undefined;
        }
        unlisteners.push(unlisten);
        return undefined;
      }),
    );
  };

  const terminal = new Terminal({
    cursorBlink: true,
    convertEol: true,
    fontSize: 13,
    fontFamily: "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace",
    theme: {
      background: "#1e2127",
      foreground: "#abb2bf",
      cursor: "#528bff",
      selectionBackground: "#3e4451",
    },
  });
  const fit = new FitAddon();
  terminal.loadAddon(fit);
  terminal.open(host);
  try {
    fit.fit();
  } catch {
    // The host may not be laid out yet.
  }
  const input = terminal.onData((data) => {
    void invoke("aur_terminal_write", { data }).catch(() => {});
  });
  const sendSize = () => {
    const dims = fit.proposeDimensions();
    if (dims && Number.isFinite(dims.cols) && Number.isFinite(dims.rows)) {
      void invoke("aur_terminal_resize", { cols: dims.cols, rows: dims.rows }).catch(() => {});
    }
  };
  let observer: ResizeObserver | undefined;
  if (typeof ResizeObserver !== "undefined") {
    observer = new ResizeObserver(() => {
      try {
        fit.fit();
      } catch {
        // Ignore transient layout errors.
      }
      sendSize();
    });
    observer.observe(host);
  }
  sendSize();
  track(
    listen<number[]>("aur-terminal-output", (event) => {
      terminal.write(new Uint8Array(event.payload));
    }),
  );
  track(
    listen<AurSessionSummary>("aur-terminal-finished", (event) => {
      onFinished(event.payload);
    }),
  );
  track(
    listen<string>("aur-terminal-failed", (event) => {
      onFailed(String(event.payload));
    }),
  );
  void Promise.all(listenerPromises).then(() => {
    if (!disposed) {
      void invoke("aur_terminal_attach").catch(() => {});
    }
    return undefined;
  });
  terminal.focus();

  return () => {
    disposed = true;
    observer?.disconnect();
    input.dispose();
    for (const unlisten of unlisteners) unlisten();
    terminal.dispose();
    void invoke("aur_terminal_close").catch(() => {});
  };
}

/** Embedded xterm.js view attached to the backend PTY session. */
export function AurTerminal(props: {
  session: AurSessionStart;
  onFinished: (summary: AurSessionSummary) => void;
  onFailed: (message: string) => void;
}) {
  const [closing, setClosing] = createSignal(false);
  const [cleanupTerminal, setCleanupTerminal] = createSignal<(() => void) | undefined>();
  onCleanup(() => {
    cleanupTerminal()?.();
  });

  function cancelSession() {
    setClosing(true);
    void invoke("aur_terminal_close").catch(() => {});
  }

  return (
    <ModalBackdrop label={props.session.display} cardClass="aur-terminal-card">
      <div class="modal-head">
        <div>
          <div class="modal-title mono">{props.session.display}</div>
          <div class="modal-subtitle">{t("aur.terminalHint")}</div>
        </div>
      </div>
      <div class="modal-body">
        <div
          ref={(element) => {
            setCleanupTerminal(() => setupTerminal(element, props.onFinished, props.onFailed));
          }}
          class="aur-terminal-host"
        />
      </div>
      <div class="modal-footer">
        <button class="btn btn-danger" type="button" disabled={closing()} onClick={cancelSession}>
          {closing() ? t("aur.terminalCancelling") : t("aur.terminalClose")}
        </button>
      </div>
    </ModalBackdrop>
  );
}
