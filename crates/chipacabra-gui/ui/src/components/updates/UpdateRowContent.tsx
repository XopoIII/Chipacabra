import { Show } from "solid-js";
import ArrowRight from "lucide-solid/icons/arrow-right";
import { t } from "../../i18n";
import {
  displayPackageId,
  displayVersion,
  isPendingReboot,
  providerChipClass,
  providerLabel,
  requiresRestart,
  versionBump,
} from "../../utils";
import { AppTile } from "../AppTile";
import type { UpdateRowProps } from "./UpdateRow";
import { UpdateRowMetaLine } from "./UpdateRowMetaLine";

export function UpdateRowContent(props: { row: UpdateRowProps }) {
  const bump = () => versionBump(props.row.update.version, props.row.update.available);
  const showPkgId = () =>
    props.row.update.package.toLowerCase() !== props.row.update.name.toLowerCase();
  const pendingReboot = () => isPendingReboot(props.row.update);
  const restartRequired = () => requiresRestart(props.row.update);

  return (
    <>
      <AppTile name={props.row.update.name} icon={props.row.update.icon} size="md" />
      <span class="row-info">
        <span class="row-title-line">
          <span class="row-name" title={props.row.update.name}>
            {props.row.update.name}
          </span>
          <Show when={showPkgId()}>
            <span class="row-pkg-id" title={props.row.update.package}>
              {displayPackageId(props.row.update.package)}
            </span>
          </Show>
        </span>
        <span class="row-sub-line">
          <span class={providerChipClass(props.row.update.provider)}>
            {providerLabel(props.row.update)}
          </span>
          <span class="ver-pair">
            <span class="ver-old">{displayVersion(props.row.update.version)}</span>
            <span class="ver-arrow">
              <ArrowRight class="icon-svg" aria-hidden="true" />
            </span>
            <span class={`ver-new${bump() === "major" ? " major" : ""}`}>
              {displayVersion(props.row.update.available)}
            </span>
          </span>
          <Show when={props.row.update.availableReleased}>
            {(date) => <span class="ver-date">{date()}</span>}
          </Show>
          <Show when={bump() === "major"}>
            <span class="chip warn">{t("update.major")}</span>
          </Show>
          <Show when={props.row.update.devel}>
            <span class="chip warn">{t("update.newCommit")}</span>
          </Show>
          <Show when={pendingReboot()}>
            <span class="chip warn">{t("update.restartPending")}</span>
          </Show>
          <Show when={restartRequired()}>
            <span class="chip">{t("update.restartRequired")}</span>
          </Show>
        </span>
        <UpdateRowMetaLine update={props.row.update} />
      </span>
    </>
  );
}
