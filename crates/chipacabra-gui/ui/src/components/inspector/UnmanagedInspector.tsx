import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UnmanagedView } from "../../types";
import { displayVersion, resolveText } from "../../utils";
import { AppHero } from "./AppHero";
import { PathMetaRow } from "./PathMetaRow";
import type { InspectorProps } from "./types";
import { UninstallButton } from "./UninstallButton";

export function UnmanagedInspector(props: { view: InspectorProps; app: UnmanagedView }) {
  return (
    <>
      <AppHero name={props.app.name} icon={props.app.icon} publisher={props.app.publisher}>
        <span class="chip warn">{t("inspector.noSourceChip")}</span>
      </AppHero>

      <div class="inspector-actions">
        <button
          class="btn btn-primary"
          type="button"
          disabled={props.view.learning !== null || props.view.busy}
          onClick={() => props.view.onFindSource(props.app.name)}
        >
          {props.view.learning === props.app.name
            ? t("apps.searching")
            : t("inspector.findUpdateSource")}
        </button>
        <Show when={props.app.uninstallable}>
          <UninstallButton view={props.view} name={props.app.name} appKey={props.app.key ?? ""} />
        </Show>
      </div>

      <div class="meta-section">
        <span class="meta-heading">{t("inspector.whyUnmanaged")}</span>
        <div class="notes-card">
          <span class="settings-line muted">
            {resolveText(props.app.reasonMessage, props.app.reason)}
          </span>
        </div>
      </div>

      <Show when={props.app.version || props.app.installPath}>
        <div class="meta-section">
          <span class="meta-heading">{t("inspector.installation")}</span>
          <div class="meta-table">
            <Show when={props.app.version}>
              {(ver) => (
                <div class="meta-row">
                  <span class="meta-key">{t("inspector.version")}</span>
                  <span class="meta-val mono">{displayVersion(ver())}</span>
                </div>
              )}
            </Show>
            <Show when={props.app.installPath}>
              {(path) => (
                <PathMetaRow
                  label={t("inspector.location")}
                  path={path()}
                  onReveal={props.view.onRevealPath}
                />
              )}
            </Show>
          </div>
        </div>
      </Show>
    </>
  );
}
