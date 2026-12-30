import type { UpdateView } from "../../types";
import { keyOf } from "../../utils";
import type { UpdatesViewProps } from "./types";
import { UpdateRow } from "./UpdateRow";

export function ViewUpdateRow(props: {
  view: UpdatesViewProps;
  update: UpdateView;
  disableCheck?: boolean;
}) {
  const key = () => keyOf(props.update);

  return (
    <UpdateRow
      update={props.update}
      checked={props.view.selected.has(key())}
      focused={
        props.view.inspectorTarget?.kind === "update" && props.view.inspectorTarget.key === key()
      }
      removing={props.view.uninstalling?.key === key()}
      skipping={props.view.skippingKey === key()}
      busy={props.view.busy}
      disableCheck={props.disableCheck}
      systemMode={props.view.systemMode}
      onToggleCheck={() => props.view.onToggleCheck(props.update)}
      onFocus={() => props.view.onFocusUpdate(props.update)}
      onQuickUpdate={() => props.view.onQuickUpdate(props.update)}
      onSkip={() => props.view.onSkip(props.update)}
    />
  );
}
