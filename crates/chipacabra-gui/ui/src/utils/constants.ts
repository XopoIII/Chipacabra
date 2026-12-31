export const NO_SOURCE_FILTER = "__no_source";

export const TILE_COLORS = ["#61afef", "#98c379", "#c678dd", "#56b6c2", "#d19a66", "#e06c75"];

export const ECOSYSTEM_PROVIDERS = new Set(["npm", "nvm", "cargo", "pip", "pipx", "gem", "go"]);

export const SYSTEM_PROVIDERS = new Set([
  "winget",
  "msstore",
  "scoop",
  "chocolatey",
  "brew",
  "macports",
  "appstore",
  "sparkle",
  "firstparty",
  "steam",
  "office",
  "visual-studio",
  "windows-update",
  "macos-update",
  "linux",
  "aur",
  "firmware",
  "flatpak-runtime",
  "drivers",
  "nvidia",
  "intel",
  "realtek",
  "hp",
]);

/** Providers whose updates belong to the operating system. */
export const SYSTEM_ORIGIN_PROVIDERS = new Set([
  "linux",
  "aur",
  "drivers",
  "windows-update",
  "macos-update",
  "firmware",
  "flatpak-runtime",
]);

/** Localized labels for provider ids that should not be shown raw. */
export const LOCALIZED_PROVIDERS = new Set([
  "windows-update",
  "macos-update",
  "linux",
  "aur",
  "firmware",
  "flatpak-runtime",
  "drivers",
]);
