import type { LanguagePreference } from "../../i18n";
import type {
  CliUpdateInfo,
  ConflictPick,
  DeviceLogin,
  GistSummary,
  GithubStatus,
  IconColor,
  SelfUpdateInfo,
  SelfUpdateProgress,
  SyncConflict,
  SyncInfo,
  TextSize,
  ThemeMode,
  TouchIdStatus,
} from "../../types";

export type SettingsDialogProps = {
  open: boolean;
  theme: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  textSize: TextSize;
  onTextSizeChange: (size: TextSize) => void;
  iconColor: IconColor;
  onIconColorChange: (color: IconColor) => void;
  closeToTray: boolean;
  minimizeToTray: boolean;
  onCloseToTrayChange: (enabled: boolean) => void;
  onMinimizeToTrayChange: (enabled: boolean) => void;
  language: LanguagePreference;
  onLanguageChange: (language: LanguagePreference) => void;
  githubStatus: GithubStatus | null;
  githubError: string | null;
  githubBusy: boolean;
  githubLogin: DeviceLogin | null;
  githubTokenInput: string;
  githubTokenOpen: boolean;
  onTokenInput: (val: string) => void;
  onToggleTokenOpen: () => void;
  onStartLogin: () => void;
  onCancelLogin: () => void;
  onOpenBrowser: (url: string) => void;
  onSaveToken: () => void;
  onLogout: () => void;
  syncInfo: SyncInfo | null;
  syncBusy: boolean;
  syncMessage: string | null;
  syncConflicts: SyncConflict[];
  syncConfirmDelete: boolean;
  gistInput: string;
  gists: GistSummary[];
  touchId: TouchIdStatus | null;
  touchIdBusy: boolean;
  touchIdError: string | null;
  onEnableTouchId: () => void;
  onOpenFullDiskAccess: () => void;
  onGistInput: (val: string) => void;
  onRefreshGists: () => void;
  onUseGist: (id: string) => void;
  onEnableSync: () => void;
  onLinkGist: () => void;
  onSyncNow: () => void;
  onResolveConflicts: (picks: ConflictPick[]) => void;
  onDisconnectSync: () => void;
  onRequestDeleteSync: (val: boolean) => void;
  onDeleteSync: () => void;
  selfUpdate: SelfUpdateInfo | null;
  selfUpdateBusy: boolean;
  selfUpdateMessage: string | null;
  selfUpdateError: string | null;
  selfUpdateProgress: SelfUpdateProgress | null;
  onCheckSelfUpdate: () => void;
  onInstallSelfUpdate: () => void;
  cliUpdate: CliUpdateInfo | null;
  cliUpdateBusy: boolean;
  cliUpdateMessage: string | null;
  cliUpdateError: string | null;
  cliUpdateProgress: SelfUpdateProgress | null;
  onCheckCliUpdate: () => void;
  onInstallCliUpdate: () => void;
  ignoredProviders: Set<string>;
  availableProviders: string[];
  onToggleIgnoredProvider: (provider: string) => void;
  onClose: () => void;
};
