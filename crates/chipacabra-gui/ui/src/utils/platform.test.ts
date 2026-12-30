import { describe, expect, it, vi } from "vitest";
import { isLinuxPlatform } from "./platform";

describe("platform", () => {
  it("detects Linux platforms and tolerates missing navigator", () => {
    vi.stubGlobal("navigator", undefined);
    expect(isLinuxPlatform()).toBe(false);
    vi.stubGlobal("navigator", { platform: "Linux x86_64", userAgent: "" });
    expect(isLinuxPlatform()).toBe(true);
    vi.unstubAllGlobals();
  });
});
