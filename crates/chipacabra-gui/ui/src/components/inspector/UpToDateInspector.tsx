import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpToDateView } from "../../types";
import { displayVersion, providerChipClass, upToDateKeyOf } from "../../utils";
import { AppHero } from "./AppHero";
import { PathMetaRow } from "./PathMetaRow";
import type { InspectorProps } from "./types";
import { RemoveRuleButton, UninstallButton } from "./UninstallButton";

export function UpToDateInspector(props: { view: InspectorProps; app: UpToDateView }) {
  const key = () => upToDateKeyOf(props.app);

  return (
    <>
      <AppHero name={props.app.name} icon={props.app.icon} publisher={props.app.publisher}>
        <span class={providerChipClass(props.app.provider)}>{props.app.provider}</span>
        <span class="chip fresh">{t("inspector.upToDateChip")}</span>
      </AppHero>

      <div class="inspector-actions">
        <RemoveRuleButton view={props.view} rule={props.app.profileRule} />
        <UninstallButton view={props.view} name={props.app.name} appKey={key()} />
      </div>

      <Show when={props.app.newerThanSource}>
        {(version) => (
          <div class="notes-card warn">
            <span class="notes-content">
              {t("inspector.newerThanSourceNote", { version: version() })}
            </span>
          </div>
        )}
      </Show>

      <div class="meta-section">
        <span class="meta-heading">{t("inspector.details")}</span>
        <div class="meta-table">
          <div class="meta-row">
            <span class="meta-key">{t("inspector.version")}</span>
            <span class="meta-val mono">{displayVersion(props.app.version)}</span>
          </div>
          <Show when={props.app.versionSource}>
            {(source) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.versionSource")}</span>
                <span class="meta-val mono">{source()}</span>
              </div>
            )}
          </Show>
          <Show when={props.app.newerThanSource}>
            {(version) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.sourceOffers")}</span>
                <span class="meta-val mono">{version()}</span>
              </div>
            )}
          </Show>
          <Show when={props.app.source}>
            {(src) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.source")}</span>
                <span class="meta-val mono">{src()}</span>
              </div>
            )}
          </Show>
          <Show when={props.app.installSource}>
            {(src) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.discovered")}</span>
                <span class="meta-val">{src()}</span>
              </div>
            )}
          </Show>
          <Show when={props.app.bundleId}>
            {(bid) => (
              <div class="meta-row">
                <span class="meta-key">{t("inspector.bundleId")}</span>
                <span class="meta-val mono">{bid()}</span>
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
    </>
  );
}
