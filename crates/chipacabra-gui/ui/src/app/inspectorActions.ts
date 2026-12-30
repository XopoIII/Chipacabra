import { createEffect } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { BlockerView, UpdateView } from "../types";
import { keyOf } from "../utils";
import type { AppContext } from "./context";

export interface InspectorApi {
  closeInspectorBlockers: (update: UpdateView) => Promise<void>;
}

async function loadBlockerViews(ctx: AppContext, key: string, request: number): Promise<void> {
  try {
    const blockers = await invoke<BlockerView[] | null>("detect_blockers", { key });
    if (request === ctx.refs.blockerRequest) {
      ctx.inspectorBlockers[1](Array.isArray(blockers) ? blockers : []);
    }
  } catch {
    if (request === ctx.refs.blockerRequest) ctx.inspectorBlockers[1]([]);
  }
}

export function setupInspectorBlockersEffect(ctx: AppContext): void {
  createEffect(
    () => {
      const current = ctx.resolvedInspector();
      if (!current || (current.kind !== "update" && current.kind !== "skipped")) return null;
      return keyOf(current.item);
    },
    (key: string | null) => {
      ctx.refs.blockerRequest += 1;
      const request = ctx.refs.blockerRequest;
      if (!key) {
        ctx.inspectorBlockers[1]([]);
        return;
      }
      void loadBlockerViews(ctx, key, request);
    },
  );
}

async function closeInspectorBlockersImpl(ctx: AppContext, update: UpdateView): Promise<void> {
  try {
    await invoke("close_blockers", { key: keyOf(update) });
    ctx.inspectorBlockers[1]([]);
    await ctx.installKeys([keyOf(update)]);
  } catch (error) {
    ctx.installError[1](String(error));
  }
}

export function createInspectorActions(ctx: AppContext): InspectorApi {
  return {
    closeInspectorBlockers: (update) => closeInspectorBlockersImpl(ctx, update),
  };
}
