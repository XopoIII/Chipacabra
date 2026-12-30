import { Show } from "solid-js";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { displayVersion, formatDateOnly, providerLabel, sourceLabel } from "../../utils";
import { PackageIdRow } from "./PackageIdRow";
import { PathMetaRow } from "./PathMetaRow";
import type { CopyController, InspectorProps } from "./types";
import { VersionEvidenceRow } from "./VersionEvidenceRow";

export function PackageMetadata(props: {
  update: UpdateView;
  copy: CopyController;
  view: InspectorProps;
}) {
  const hasRawDiff = () =>
    Boolean(
      (props.update.version && displayVersion(props.update.version) !== props.update.version) ||
      displayVersion(props.update.available) !== props.update.available,
    );

  return (
    <div class="meta-section">
      <span class="meta-heading">{t("inspector.packageMetadata")}</span>
      <div class="meta-table">
        <PackageIdRow packageId={props.update.package} copy={props.copy} />
        <div class="meta-row">
          <span class="meta-key">{t("inspector.source")}</span>
          <span class="meta-val">
            {providerLabel(props.update)}
            {sourceLabel(props.update) ? ` · ${sourceLabel(props.update)}` : ""}
          </span>
        </div>
        <div class="meta-row">
          <span class="meta-key">{t("inspector.installedDate")}</span>
          <span class="meta-val">{props.update.installDate ?? t("inspector.unknown")}</span>
        </div>
        <div class="meta-row">
          <span class="meta-key">{t("inspector.lastUpdated")}</span>
          <span class="meta-val">
            {props.update.lastUpdated === null || props.update.lastUpdated === undefined
              ? t("inspector.unknown")
              : formatDateOnly(props.update.lastUpdated)}
          </span>
        </div>
        <Show when={props.update.installSource}>
          {(src) => (
            <div class="meta-row">
              <span class="meta-key">{t("inspector.discovered")}</span>
              <span class="meta-val">{src()}</span>
            </div>
          )}
        </Show>
        <Show when={props.update.bundleId}>
          {(bid) => (
            <div class="meta-row">
              <span class="meta-key">{t("inspector.bundleId")}</span>
              <span class="meta-val mono">{bid()}</span>
            </div>
          )}
        </Show>
        <Show when={props.update.installPath}>
          {(path) => (
            <PathMetaRow
              label={t("inspector.location")}
              path={path()}
              onReveal={props.view.onRevealPath}
              copy={{
                active: props.copy.copiedKey() === "location",
                ariaLabel: t("inspector.copyLocation"),
                onClick: () => props.copy.copyValue("location", path()),
              }}
            />
          )}
        </Show>
        <Show when={hasRawDiff()}>
          <div class="meta-row">
            <span class="meta-key">{t("inspector.rawVersions")}</span>
            <span class="meta-val mono">
              {props.update.version ?? "—"} → {props.update.available}
            </span>
          </div>
        </Show>
        <Show when={props.update.versionEvidence}>
          {(evidence) => <VersionEvidenceRow evidence={evidence()} copy={props.copy} />}
        </Show>
      </div>
    </div>
  );
}
