import { Show } from "solid-js";
import { CheckProgressCard } from "./CheckProgressCard";
import { HostUpdatesSection } from "./HostUpdatesSection";
import { IgnoredSection } from "./IgnoredSection";
import { SkippedSection } from "./SkippedSection";
import type { UpdatesViewProps } from "./types";
import { UpdatesEmptyStates } from "./UpdatesEmptyStates";
import { WslGroupsSection } from "./WslGroupsSection";

export function UpdatesView(props: UpdatesViewProps) {
  return (
    <>
      <Show when={props.phase === "checking"}>
        <CheckProgressCard progress={props.checkProgress} stages={props.checkStages} />
      </Show>

      <Show when={props.phase !== "checking"}>
        <HostUpdatesSection view={props} />
        <WslGroupsSection view={props} />
        <SkippedSection view={props} />
        <IgnoredSection view={props} />
        <UpdatesEmptyStates view={props} />
      </Show>
    </>
  );
}
