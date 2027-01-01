import { afterEach, describe, expect, it, vi } from "vitest";
import {
  TEXT_SIZE_STORAGE_KEY,
  applyTextSize,
  normalizeTextSize,
  readStoredTextSize,
} from "./utils";

afterEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.textSize;
  vi.restoreAllMocks();
});

describe("text size presets", () => {
  it("reads, normalizes, and applies text size presets", () => {
    expect(readStoredTextSize()).toBe("standard");
    expect(normalizeTextSize("huge")).toBe("standard");
    applyTextSize("large");
    expect(document.documentElement.dataset.textSize).toBe("large");
    expect(localStorage.getItem(TEXT_SIZE_STORAGE_KEY)).toBe("large");
    expect(readStoredTextSize()).toBe("large");
    applyTextSize("extra-large");
    expect(document.documentElement.dataset.textSize).toBe("extra-large");
    expect(readStoredTextSize()).toBe("extra-large");
    applyTextSize("standard");
    expect(document.documentElement.dataset.textSize).toBeUndefined();
    expect(readStoredTextSize()).toBe("standard");
    localStorage.setItem(TEXT_SIZE_STORAGE_KEY, "invalid");
    expect(readStoredTextSize()).toBe("standard");
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });
    expect(readStoredTextSize()).toBe("standard");
    expect(() => applyTextSize("large")).not.toThrow();
  });
});
