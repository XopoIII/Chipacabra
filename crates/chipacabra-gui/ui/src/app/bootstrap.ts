import type { AppContext } from "./context";

async function initializeApp(ctx: AppContext): Promise<void> {
  void ctx.loadActiveOperations();
  void ctx.loadHistory();
  void ctx.loadDoctor();
  void ctx.loadTouchId();
  void ctx.loadQuarantine();
  void ctx.checkSelfUpdate({ manual: false });
  void ctx.checkCliUpdate({ manual: false });
  const [resumed, pendingTrayCheck] = await Promise.all([
    ctx.resumeActiveInstall(),
    ctx.takePendingTrayCheck(),
  ]);
  if (resumed) {
    void ctx.hydrateCheckViews(true);
    void ctx.consumeDeepLink();
    return;
  }
  if (pendingTrayCheck) {
    void ctx.runCheck();
    void ctx.consumeDeepLink();
    return;
  }
  const hydrated = await ctx.hydrateCheckViews();
  if (!hydrated) void ctx.runCheck();
  else if (ctx.checkFromCacheStale[0]()) void ctx.runCheck(false, true);
  void ctx.consumeDeepLink();
}

export function scheduleBootstrap(ctx: AppContext): void {
  queueMicrotask(() => {
    void ctx.loadWindowSettings();
    void ctx.loadViewSettings().finally(() => {
      void initializeApp(ctx);
    });
  });
}
