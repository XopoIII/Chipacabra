import { Show } from "solid-js";
import type { UpdateView } from "../../types";
import {
  cliCommandForUpdate,
  isPendingReboot,
  isSystemUpdate,
  keyOf,
  requiresRestart,
  versionBump,
} from "../../utils";
import { BlockersCard } from "./BlockersCard";
import { CliEquivalent } from "./CliEquivalent";
import { PackageMetadata } from "./PackageMetadata";
import { ReleaseNotesCard } from "./ReleaseNotesCard";
import type { CopyController, InspectorProps } from "./types";
import { UpdateActions } from "./UpdateActions";
import { UpdateHero } from "./UpdateHero";
import { UpdateNotices } from "./UpdateNotices";
import { UpdatePlanSection } from "./UpdatePlanSection";
import { VersionCard } from "./VersionCard";

export function UpdateInspector(props: {
  view: InspectorProps;
  copy: CopyController;
  update: UpdateView;
  isSkipped: boolean;
}) {
  const isSystem = () => isSystemUpdate(props.update);
  const pendingReboot = () => isPendingReboot(props.update);
  const restartRequired = () => requiresRestart(props.update);
  const bump = () => versionBump(props.update.version, props.update.available);
  const cli = () => cliCommandForUpdate(props.update);
  const key = () => keyOf(props.update);

  return (
    <>
      <UpdateHero
        update={props.update}
        bump={bump()}
        pendingReboot={pendingReboot()}
        restartRequired={restartRequired()}
      />
      <VersionCard update={props.update} bump={bump()} />
      <UpdateNotices
        update={props.update}
        pendingReboot={pendingReboot()}
        restartRequired={restartRequired()}
      />
      <BlockersCard
        update={props.update}
        blockers={props.view.blockers}
        busy={props.view.busy}
        onCloseBlockers={props.view.onCloseBlockers}
      />
      <ReleaseNotesCard update={props.update} onOpenUrl={props.view.onOpenUrl} />
      <UpdateActions
        update={props.update}
        view={props.view}
        isSkipped={props.isSkipped}
        isSystem={isSystem()}
        pendingReboot={pendingReboot()}
        appKey={key()}
      />
      <PackageMetadata update={props.update} copy={props.copy} view={props.view} />
      <Show when={props.update.plan}>
        {(plan) => <UpdatePlanSection plan={plan()} copy={props.copy} />}
      </Show>
      <CliEquivalent cli={cli()} copy={props.copy} />
    </>
  );
}
