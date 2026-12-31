import { Show } from "solid-js";
import { CheckProgressCard } from "./CheckProgressCard";
import { HostUpdatesSection } from "./HostUpdatesSection";
import { IgnoredSection } from "./IgnoredSection";
import { SkippedSection } from "./SkippedSection";
import type { UpdatesViewProps } from "./types";
import { UpdatesEmptyStates } from "./UpdatesEmptyStates";
import { WslGroupsSection } from "./WslGroupsSection";

export function UpdatesView(props: UpdatesViewProps) {
  const hasCachedContent = () =>
    props.updates.length > 0 ||
    props.skipped.length > 0 ||
    props.ignoredUpdates.length > 0 ||
    props.wslGroups.length > 0 ||
    props.hostFiltered.length > 0;

  return (
    <>
      <Show when={props.loading}>
        <CheckProgressCard progress={props.checkProgress} stages={props.checkStages} />
      </Show>

      <Show when={!props.loading || hasCachedContent()}>
        <HostUpdatesSection view={props} />
        <WslGroupsSection view={props} />
        <SkippedSection view={props} />
        <IgnoredSection view={props} />
        <UpdatesEmptyStates view={props} />
      </Show>
    </>
  );
}
