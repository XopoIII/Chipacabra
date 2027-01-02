import { createSignal } from "solid-js";
import type { AppContext } from "./context";

export interface KeyboardApi {
  searchRef: (el: HTMLInputElement) => void;
  handleKeyDown: (event: KeyboardEvent) => void;
}

function isFieldTarget(event: KeyboardEvent): boolean {
  const target = event.target as HTMLElement | null;
  return (
    target?.tagName === "INPUT" || target?.tagName === "TEXTAREA" || target?.tagName === "SELECT"
  );
}

function handleDialogKey(ctx: AppContext, event: KeyboardEvent): boolean {
  if (ctx.aurConfirm[0]()) {
    if (event.key === "Escape") ctx.closeAurConfirm();
    return true;
  }
  if (ctx.skipDialogTarget[0]()) {
    if (event.key === "Escape" && ctx.skippingKey[0]() === null) ctx.skipDialogTarget[1](null);
    return true;
  }
  return false;
}

function handleGlobalShortcut(
  ctx: AppContext,
  event: KeyboardEvent,
  focusSearch: () => void,
): boolean {
  if (!(event.metaKey || event.ctrlKey)) return false;
  const key = event.key.toLowerCase();
  if (key === "k") {
    event.preventDefault();
    focusSearch();
    return true;
  }
  if (key === "r") {
    event.preventDefault();
    if (!ctx.busy()) void ctx.runCheck(true);
    return true;
  }
  if (key === ",") {
    event.preventDefault();
    ctx.openSettings();
    return true;
  }
  return false;
}

function handleEscapeKey(ctx: AppContext): void {
  if (ctx.updateDialogOpen[0]() && !ctx.selfUpdateBusy[0]()) {
    ctx.updateDialogOpen[1](false);
  } else if (ctx.doctorOpen[0]()) {
    ctx.doctorOpen[1](false);
  } else if (ctx.wslDetailsOpen[0]()) {
    ctx.wslDetailsOpen[1](false);
  } else if (ctx.sourceDialog[0]().open) {
    ctx.closeSourceDialog();
  } else if (ctx.pendingPlan[0]()) {
    ctx.closeUninstallPlan();
  } else if (ctx.pendingBatchPlan[0]()) {
    ctx.closeBatchUninstall();
  } else if (ctx.filterOpen[0]()) {
    ctx.filterOpen[1](false);
  } else if (ctx.inspectorMobileOpen[0]()) {
    ctx.inspectorMobileOpen[1](false);
  }
}

function handleNavigationKey(ctx: AppContext, event: KeyboardEvent, focusSearch: () => void): void {
  if (event.key === "/") {
    event.preventDefault();
    focusSearch();
  } else if (event.key === "1") {
    ctx.selectTab("updates");
  } else if (event.key === "2") {
    ctx.selectTab("system");
  } else if (event.key === "3") {
    ctx.selectTab("apps");
  } else if (event.key === "4") {
    ctx.selectTab("startup");
  } else if (event.key === "5") {
    ctx.selectTab("cleanup");
  } else if (event.key === "6") {
    ctx.selectTab("activity");
  } else if (event.key === "7") {
    ctx.openSettings();
  }
}

function handleKeyDownImpl(ctx: AppContext, focusSearch: () => void, event: KeyboardEvent): void {
  if (ctx.aurSession[0]()) return;
  if (handleDialogKey(ctx, event)) return;
  if (handleGlobalShortcut(ctx, event, focusSearch)) return;
  if (event.key === "Escape") {
    handleEscapeKey(ctx);
    return;
  }
  if (isFieldTarget(event)) return;
  handleNavigationKey(ctx, event, focusSearch);
}

export function createKeyboard(ctx: AppContext): KeyboardApi {
  const [searchInput, setSearchInput] = createSignal<HTMLInputElement | undefined>(undefined);
  const focusSearch = () => searchInput()?.focus();
  return {
    searchRef: (el) => setSearchInput(el),
    handleKeyDown: (event) => handleKeyDownImpl(ctx, focusSearch, event),
  };
}
