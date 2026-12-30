import { describe, expect, it } from "vitest";
import type { LeftoverView } from "../../types";
import { resultText } from "./helpers";

const leftover: LeftoverView = {
  id: "orphan:app",
  kind: "orphanedApp",
  name: "OldApp",
  detail: "Stale",
  path: "/tmp/old",
  reason: null,
  sizeBytes: 0,
  risk: "safe",
};

describe("cleanup helpers", () => {
  it("formats maintenance outcomes", () => {
    expect(resultText(null).text).toBeTruthy();
    expect(
      resultText({
        provider: "storage",
        actionId: "storage:clean",
        cancelled: true,
        freedBytes: 0,
        removedItems: 0,
        warnings: [],
        output: null,
      }).text,
    ).toBeTruthy();
    expect(
      resultText({
        provider: "storage",
        actionId: "storage:clean",
        cancelled: false,
        freedBytes: 10,
        removedItems: 2,
        warnings: [],
        output: null,
      }).text,
    ).toBeTruthy();
    expect(
      resultText({
        provider: "storage",
        actionId: "storage:clean",
        cancelled: false,
        freedBytes: 10,
        removedItems: 0,
        warnings: [],
        output: null,
      }).text,
    ).toBeTruthy();
    expect(
      resultText({
        provider: "storage",
        actionId: "storage:clean",
        cancelled: false,
        freedBytes: 0,
        removedItems: 3,
        warnings: [],
        output: null,
      }).text,
    ).toBeTruthy();
    const warned = resultText({
      provider: "storage",
      actionId: "storage:clean",
      cancelled: false,
      freedBytes: 0,
      removedItems: 0,
      warnings: ["first warning"],
      output: "out",
    });
    expect(warned.text).toContain("first warning");
    expect(warned.detail).toBe("out");
    expect(leftover.id).toBe("orphan:app");
  });
});
