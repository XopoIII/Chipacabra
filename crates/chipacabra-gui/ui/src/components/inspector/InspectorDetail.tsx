import { ActivityInspector } from "./ActivityInspector";
import { LeftoverInspector } from "./LeftoverInspector";
import { StartupInspector } from "./StartupInspector";
import type { CopyController, InspectorProps, ResolvedInspector } from "./types";
import { UnmanagedInspector } from "./UnmanagedInspector";
import { UpdateInspector } from "./UpdateInspector";
import { UpToDateInspector } from "./UpToDateInspector";

export function InspectorDetail(props: {
  current: NonNullable<ResolvedInspector>;
  view: InspectorProps;
  copy: CopyController;
}) {
  switch (props.current.kind) {
    case "update":
      return (
        <UpdateInspector
          view={props.view}
          copy={props.copy}
          update={props.current.item}
          isSkipped={false}
        />
      );
    case "skipped":
      return (
        <UpdateInspector
          view={props.view}
          copy={props.copy}
          update={props.current.item}
          isSkipped
        />
      );
    case "upToDate":
      return <UpToDateInspector view={props.view} app={props.current.item} />;
    case "unmanaged":
      return <UnmanagedInspector view={props.view} app={props.current.item} />;
    case "leftover":
      return <LeftoverInspector view={props.view} item={props.current.item} />;
    case "startup":
      return <StartupInspector view={props.view} entry={props.current.item} />;
    case "activity":
      return <ActivityInspector item={props.current.item} />;
    default:
      return null;
  }
}
