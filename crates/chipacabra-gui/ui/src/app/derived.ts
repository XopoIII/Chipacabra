import { createBlocking } from "./blocking";
import { createBusy } from "./busy";
import { createStatusDerived } from "./derivedStatus";
import { createUpdatesDerived } from "./derivedUpdates";
import type { AppState } from "./state";

export function createDerived(state: AppState) {
  const blocking = createBlocking(state.activeOperations[0]);
  const busy = createBusy(state);
  const updates = createUpdatesDerived(state);
  const status = createStatusDerived({ state, blocking, busy, updates });
  return { ...blocking, ...busy, ...updates, ...status };
}

export type AppDerived = ReturnType<typeof createDerived>;
