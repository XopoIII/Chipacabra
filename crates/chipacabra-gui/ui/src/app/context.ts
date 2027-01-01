import type { CheckApi } from "./check";
import type { CleanupApi } from "./cleanup";
import type { DeepLinkApi } from "./deepLink";
import type { DoctorApi } from "./doctor";
import type { AppDerived } from "./derived";
import type { GithubApi } from "./github";
import type { InspectorApi } from "./inspectorActions";
import type { InstallApi } from "./install";
import type { KeyboardApi } from "./keyboard";
import type { LinkApi } from "./linkActions";
import type { SelfUpdateApi } from "./selfUpdate";
import type { SkipApi } from "./skip";
import type { SourceLearningApi } from "./sourceLearning";
import type { StartupApi } from "./startup";
import type { AppState } from "./state";
import type { UninstallApi } from "./uninstall";
import type { ViewSettingsApi } from "./viewSettings";

export type AppContext = AppState &
  AppDerived &
  ViewSettingsApi &
  CheckApi &
  CleanupApi &
  SkipApi &
  UninstallApi &
  InstallApi &
  SelfUpdateApi &
  DoctorApi &
  GithubApi &
  SourceLearningApi &
  DeepLinkApi &
  InspectorApi &
  LinkApi &
  KeyboardApi &
  StartupApi;
