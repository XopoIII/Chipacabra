import { createEffect } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { DeepLink, UpdateView } from "../types";
import { keyOf } from "../utils";
import type { AppContext } from "./context";

export interface DeepLinkApi {
  consumeDeepLink: () => Promise<void>;
}

type UpdateDeepLink = Extract<DeepLink, { action: "update" }>;
type DeepLinkMatch = { match: UpdateView; skippedMatch: boolean };

function findDeepLinkMatch(ctx: AppContext, target: UpdateDeepLink): DeepLinkMatch | null {
  const wantedPackage = target.package.toLowerCase();
  const pool = [...ctx.updates[0](), ...ctx.skipped[0]()];
  const match = pool.find(
    (update) =>
      update.provider === target.provider && update.package.toLowerCase() === wantedPackage,
  );
  if (!match) return null;
  const skippedMatch = ctx.skipped[0]().some((update) => keyOf(update) === keyOf(match));
  return { match, skippedMatch };
}

function focusDeepLinkUpdateImpl(ctx: AppContext, target: UpdateDeepLink): boolean {
  const found = findDeepLinkMatch(ctx, target);
  if (!found) return false;
  ctx.selectTab(found.match.origin === "system" ? "system" : "updates");
  ctx.focusInspector({
    kind: found.skippedMatch ? "skipped" : "update",
    key: keyOf(found.match),
  });
  return true;
}

async function consumeDeepLinkImpl(ctx: AppContext): Promise<void> {
  let link: DeepLink | null;
  try {
    link = await invoke<DeepLink | null>("take_deep_link");
  } catch {
    return;
  }
  if (!link) return;
  if (link.action === "check") {
    ctx.selectTab("updates");
    if (ctx.phase[0]() === "ready" && !ctx.busy()) void ctx.runCheck();
    return;
  }
  if (focusDeepLinkUpdateImpl(ctx, link)) {
    ctx.pendingDeepLink[1](null);
    return;
  }
  ctx.pendingDeepLink[1](link);
  ctx.selectTab("updates");
  if (ctx.phase[0]() === "ready" && !ctx.busy()) void ctx.runCheck();
}

export function setupDeepLinkEffect(ctx: AppContext): void {
  createEffect(
    () => {
      const target = ctx.pendingDeepLink[0]();
      if (!target) return null;
      const found = findDeepLinkMatch(ctx, target);
      return found ? { found } : null;
    },
    (resolved: { found: DeepLinkMatch } | null) => {
      if (!resolved) return;
      ctx.pendingDeepLink[1](null);
      ctx.selectTab(resolved.found.match.origin === "system" ? "system" : "updates");
      ctx.focusInspector({
        kind: resolved.found.skippedMatch ? "skipped" : "update",
        key: keyOf(resolved.found.match),
      });
    },
  );
}

export function createDeepLinkActions(ctx: AppContext): DeepLinkApi {
  return {
    consumeDeepLink: () => consumeDeepLinkImpl(ctx),
  };
}
