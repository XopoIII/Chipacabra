import { createMemo } from "solid-js";
import type { AppState } from "./state";

export function createBusy(state: AppState) {
  const [phase] = state.phase;
  const [activeOperations] = state.activeOperations;
  const [uninstalling] = state.uninstalling;
  const [uninstallingBatch] = state.uninstallingBatch;
  const [planLoading] = state.planLoading;
  const [cleaningLeftover] = state.cleaningLeftover;
  const [cleanupProgress] = state.cleanupProgress;
  const [skippingKey] = state.skippingKey;
  const [restoringKey] = state.restoringKey;
  const [selfUpdateBusy] = state.selfUpdateBusy;
  const [cliUpdateBusy] = state.cliUpdateBusy;
  const [doctorFixing] = state.doctorFixing;

  const busy = createMemo(
    () =>
      phase() !== "ready" ||
      activeOperations().length > 0 ||
      uninstalling() !== null ||
      uninstallingBatch() !== null ||
      planLoading() ||
      cleaningLeftover() !== null ||
      cleanupProgress() !== null ||
      skippingKey() !== null ||
      restoringKey() !== null ||
      selfUpdateBusy() ||
      cliUpdateBusy() ||
      doctorFixing(),
  );

  const globalOperationActive = createMemo(() =>
    activeOperations().some((operation) => operation.global),
  );

  const hardBusy = createMemo(
    () =>
      phase() === "checking" ||
      globalOperationActive() ||
      selfUpdateBusy() ||
      cliUpdateBusy() ||
      doctorFixing(),
  );

  const cleanupBusy = createMemo(
    () =>
      hardBusy() ||
      cleaningLeftover() !== null ||
      cleanupProgress() !== null ||
      activeOperations().some(
        (operation) => operation.kind === "leftover" || operation.kind === "maintenance",
      ),
  );

  return { busy, globalOperationActive, hardBusy, cleanupBusy };
}

export type BusyMemos = ReturnType<typeof createBusy>;
