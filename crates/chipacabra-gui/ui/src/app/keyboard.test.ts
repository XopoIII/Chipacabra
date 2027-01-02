import { createSignal } from "solid-js";
import { describe, expect, it, vi } from "vitest";
import type { AppContext } from "./context";
import { createKeyboard } from "./keyboard";

function flush(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
}

function makeContext(overrides: Partial<Record<string, unknown>> = {}): {
  ctx: AppContext;
  calls: { closeSource: number; closePlan: number; closeBatch: number; closeAur: number };
} {
  const calls = { closeSource: 0, closePlan: 0, closeBatch: 0, closeAur: 0 };
  const base: Record<string, unknown> = {
    aurSession: createSignal<null>(null),
    aurConfirm: createSignal<null>(null),
    skipDialogTarget: createSignal<null>(null),
    skippingKey: createSignal<null>(null),
    busy: () => false,
    runCheck: vi.fn(),
    updateDialogOpen: createSignal(false),
    selfUpdateBusy: createSignal(false),
    doctorOpen: createSignal(false),
    wslDetailsOpen: createSignal(false),
    sourceDialog: createSignal({ open: false }),
    pendingPlan: createSignal(null),
    pendingBatchPlan: createSignal(null),
    filterOpen: createSignal(false),
    inspectorMobileOpen: createSignal(false),
    closeSourceDialog: () => {
      calls.closeSource += 1;
    },
    closeUninstallPlan: () => {
      calls.closePlan += 1;
    },
    closeBatchUninstall: () => {
      calls.closeBatch += 1;
    },
    closeAurConfirm: () => {
      calls.closeAur += 1;
    },
    selectTab: vi.fn(),
    openSettings: vi.fn(),
  };
  const ctx = { ...base, ...overrides } as unknown as AppContext;
  return { ctx, calls };
}

function press(ctx: AppContext, event: KeyboardEvent): void {
  createKeyboard(ctx).handleKeyDown(event);
}

describe("createKeyboard", () => {
  it("closes every escape-driven surface", async () => {
    const doctor = makeContext({ doctorOpen: createSignal(true) });
    press(doctor.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(doctor.ctx.doctorOpen[0]()).toBe(false);

    const wsl = makeContext({ wslDetailsOpen: createSignal(true) });
    press(wsl.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(wsl.ctx.wslDetailsOpen[0]()).toBe(false);

    const source = makeContext({ sourceDialog: createSignal({ open: true }) });
    press(source.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(source.calls.closeSource).toBe(1);

    const plan = makeContext({ pendingPlan: createSignal({ key: "k", plan: {} }) });
    press(plan.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(plan.calls.closePlan).toBe(1);

    const batch = makeContext({ pendingBatchPlan: createSignal([{ key: "k" }]) });
    press(batch.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(batch.calls.closeBatch).toBe(1);

    const filter = makeContext({ filterOpen: createSignal(true) });
    press(filter.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(filter.ctx.filterOpen[0]()).toBe(false);

    const mobile = makeContext({ inspectorMobileOpen: createSignal(true) });
    press(mobile.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(mobile.ctx.inspectorMobileOpen[0]()).toBe(false);
  });

  it("routes dialog keys and ignores shortcuts without a modifier", async () => {
    const aur = makeContext({ aurConfirm: createSignal({ keys: ["a"] }) });
    press(aur.ctx, new KeyboardEvent("keydown", { key: "Enter" }));
    await flush();
    expect(aur.calls.closeAur).toBe(0);
    press(aur.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(aur.calls.closeAur).toBe(1);

    const skip = makeContext({
      skipDialogTarget: createSignal({ key: "k" }),
      skippingKey: createSignal(null),
    });
    press(skip.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(skip.ctx.skipDialogTarget[0]()).toBeNull();

    const session = makeContext({ aurSession: createSignal({ operationId: "op" }) });
    press(session.ctx, new KeyboardEvent("keydown", { key: "Escape" }));
    await flush();
    expect(session.ctx.filterOpen[0]()).toBe(false);

    const unhandled = makeContext();
    press(unhandled.ctx, new KeyboardEvent("keydown", { key: "x", metaKey: true }));
    press(unhandled.ctx, new KeyboardEvent("keydown", { key: "x" }));
    await flush();
    expect(unhandled.ctx.selectTab).not.toHaveBeenCalled();
  });

  it("handles search focus, navigation and refresh shortcuts", async () => {
    const runCheck = vi.fn();
    const ctx = makeContext({ runCheck });
    const keyboard = createKeyboard(ctx.ctx);
    const input = document.createElement("input");
    document.body.append(input);
    keyboard.searchRef(input);
    await flush();
    const slash = new KeyboardEvent("keydown", { key: "/", bubbles: true, cancelable: true });
    keyboard.handleKeyDown(slash);
    expect(document.activeElement).toBe(input);
    expect(slash.defaultPrevented).toBe(true);

    keyboard.handleKeyDown(new KeyboardEvent("keydown", { key: "2" }));
    expect(ctx.ctx.selectTab).toHaveBeenCalledWith("system");

    keyboard.handleKeyDown(new KeyboardEvent("keydown", { key: "7" }));
    expect(ctx.ctx.openSettings).toHaveBeenCalledTimes(1);

    keyboard.handleKeyDown(new KeyboardEvent("keydown", { key: ",", metaKey: true }));
    expect(ctx.ctx.openSettings).toHaveBeenCalledTimes(2);

    keyboard.handleKeyDown(new KeyboardEvent("keydown", { key: "r", metaKey: true }));
    expect(runCheck).toHaveBeenCalledWith(true);

    keyboard.handleKeyDown(new KeyboardEvent("keydown", { key: "k", ctrlKey: true }));
    expect(document.activeElement).toBe(input);

    input.focus();
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "/", bubbles: true }));
    expect(document.activeElement).toBe(input);
    input.remove();
  });
});
