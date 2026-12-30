import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import type { ActiveOperation, MaintenanceAction } from "../types";
import { createBlocking, matchesOperation } from "./blocking";

function op(providers: string[]): ActiveOperation {
  return {
    id: "op",
    kind: "maintenance",
    label: "maintenance",
    global: false,
    keys: [],
    identities: [],
    paths: [],
    providers,
  };
}

function maintenanceAction(overrides: Partial<MaintenanceAction> = {}): MaintenanceAction {
  return {
    id: "apt:Ubuntu:clean",
    provider: "wsl",
    target: null,
    kind: "clean",
    titleKey: "cleanup.title",
    descriptionKey: "cleanup.desc",
    command: null,
    paths: [],
    sizeBytes: null,
    requiresAdmin: false,
    ...overrides,
  };
}

function blockingFor(providers: string[]) {
  return createBlocking(createSignal<ActiveOperation[]>([op(providers)])[0]);
}

describe("blocking", () => {
  it("maps maintenance providers to operation providers", () => {
    expect(blockingFor(["wsl:Ubuntu"]).maintenanceOperationBlocked(maintenanceAction())).toBe(true);
    expect(
      blockingFor(["flatpak"]).maintenanceOperationBlocked(
        maintenanceAction({ provider: "flatpak-runtime", id: "flatpak:clean" }),
      ),
    ).toBe(true);
    expect(
      blockingFor(["storage"]).maintenanceOperationBlocked(
        maintenanceAction({ provider: "storage", id: "storage:clean" }),
      ),
    ).toBe(true);
    expect(blockingFor(["storage"]).maintenanceOperationBlocked(maintenanceAction())).toBe(false);
  });

  it("matches targets by keys, identities, providers and overlapping paths", () => {
    const operation: ActiveOperation = {
      ...op(["winget"]),
      keys: ["winget:Zed"],
      identities: ["bundle:dev.zed.zed"],
      paths: ["/Applications/Zed.app"],
    };
    expect(matchesOperation(operation, { keys: ["winget:Zed"] })).toBe(true);
    expect(matchesOperation(operation, { identities: ["BUNDLE:DEV.ZED.ZED"] })).toBe(true);
    expect(matchesOperation(operation, { providers: ["winget"] })).toBe(true);
    expect(matchesOperation(operation, { paths: ["/Applications/Zed.app/Contents"] })).toBe(true);
    expect(matchesOperation(operation, { keys: ["other"] })).toBe(false);
    expect(matchesOperation({ ...operation, global: true }, {})).toBe(true);
  });
});
