import type { InspectorTarget, LeftoverKind, LeftoverView, MaintenanceAction } from "../../types";

export type LeftoverGroup = {
  kind: LeftoverKind;
  title: string;
  items: LeftoverView[];
  totalBytes: number;
};

export type ResultEntry = {
  ok: boolean;
  text: string;
  detail?: string | null;
};

export type MaintenanceGroup = {
  provider: string;
  actions: MaintenanceAction[];
};

export type ConfirmPath = {
  actionId: string;
  path: string;
};

export type RunningAction = {
  actionId: string;
  path: string | null;
};

export type CleanupViewProps = {
  loading?: boolean;
  leftovers: LeftoverView[];
  totalBytes: number;
  providers: { provider: string; count: number }[];
  inspectorTarget: InspectorTarget | null;
  confirmId: string | null;
  busy: boolean;
  isLeftoverBlocked?: (item: LeftoverView) => boolean;
  isActionBlocked?: (action: MaintenanceAction, path?: string | null) => boolean;
  onFocus: (item: LeftoverView) => void;
  onRequestDelete: (id: string | null) => void;
  onConfirmDelete: (item: LeftoverView) => void;
  onConfirmDeleteAll: (items: LeftoverView[]) => void;
  onCleaned?: () => void;
  onActionFinished?: () => void;
};
