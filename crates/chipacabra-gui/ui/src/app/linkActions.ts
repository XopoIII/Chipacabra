import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import type { AppContext } from "./context";

export interface LinkApi {
  revealPath: (path: string) => Promise<void>;
  openExternalUrl: (url: string) => Promise<void>;
}

async function revealPathImpl(ctx: AppContext, path: string): Promise<void> {
  try {
    await invoke("reveal_path", { path });
  } catch (error) {
    ctx.pushActivity({
      name: t("activity.revealPath"),
      ok: false,
      detail: String(error),
      tooltip: `${path}\n${String(error)}`,
    });
  }
}

async function openExternalUrlImpl(ctx: AppContext, url: string): Promise<void> {
  try {
    await invoke("open_url", { url });
  } catch (error) {
    ctx.pushActivity({
      name: t("activity.openLink"),
      ok: false,
      detail: String(error),
      tooltip: `${url}\n${String(error)}`,
    });
  }
}

export function createLinkActions(ctx: AppContext): LinkApi {
  return {
    revealPath: (path) => revealPathImpl(ctx, path),
    openExternalUrl: (url) => openExternalUrlImpl(ctx, url),
  };
}
