import { scheduleBootstrap } from "./bootstrap";
import { createCheckActions } from "./check";
import { createCleanupActions } from "./cleanup";
import type { AppContext } from "./context";
import { createDeepLinkActions, setupDeepLinkEffect } from "./deepLink";
import { createDerived } from "./derived";
import { createDoctorActions } from "./doctor";
import { setupEvents } from "./events";
import { createGithubActions } from "./github";
import { createInspectorActions, setupInspectorBlockersEffect } from "./inspectorActions";
import { createInstallActions } from "./install";
import { createKeyboard } from "./keyboard";
import { createLinkActions } from "./linkActions";
import { createSelfUpdateActions } from "./selfUpdate";
import { createSkipActions } from "./skip";
import { createSourceLearningActions } from "./sourceLearning";
import { createStartupActions } from "./startup";
import { createState } from "./state";
import { createUninstallActions } from "./uninstall";
import { createViewSettings } from "./viewSettings";

export function createApp(): AppContext {
  const state = createState();
  const derived = createDerived(state);
  const ctx = { ...state, ...derived } as unknown as AppContext;
  Object.assign(
    ctx,
    createViewSettings(ctx),
    createCheckActions(ctx),
    createCleanupActions(ctx),
    createSkipActions(ctx),
    createUninstallActions(ctx),
    createInstallActions(ctx),
    createSelfUpdateActions(ctx),
    createDoctorActions(ctx),
    createGithubActions(ctx),
    createSourceLearningActions(ctx),
    createDeepLinkActions(ctx),
    createInspectorActions(ctx),
    createLinkActions(ctx),
    createKeyboard(ctx),
    createStartupActions(ctx),
  );
  setupDeepLinkEffect(ctx);
  setupInspectorBlockersEffect(ctx);
  setupEvents(ctx);
  scheduleBootstrap(ctx);
  return ctx;
}
