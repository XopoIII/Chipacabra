import type { IconColor, ThemeMode } from "../types";

export const THEME_STORAGE_KEY = "chipacabra.theme";
export const ICON_COLOR_STORAGE_KEY = "chipacabra.iconColor";

export function readStoredTheme(): ThemeMode {
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "dark" || saved === "light" || saved === "system") return saved;
  } catch {
    // Storage may be unavailable in restricted environments.
  }
  return "system";
}

export function applyTheme(mode: ThemeMode) {
  const root = document.documentElement;
  if (mode === "system") {
    delete root.dataset.theme;
  } else {
    root.dataset.theme = mode;
  }
  try {
    localStorage.setItem(THEME_STORAGE_KEY, mode);
  } catch {
    // Ignore storage write failures.
  }
}

export function normalizeIconColor(value: string | null | undefined): IconColor {
  if (value === "auto" || value === "mint" || value === "coral" || value === "blue") {
    return value;
  }
  return "auto";
}

export function readStoredIconColor(): IconColor {
  try {
    return normalizeIconColor(localStorage.getItem(ICON_COLOR_STORAGE_KEY));
  } catch {
    return "auto";
  }
}

export function storeIconColor(color: IconColor) {
  try {
    localStorage.setItem(ICON_COLOR_STORAGE_KEY, color);
  } catch {
    // Ignore storage write failures.
  }
}

export function isEffectiveDarkTheme(mode: ThemeMode): boolean {
  if (mode === "dark") return true;
  if (mode === "light") return false;
  try {
    return window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? true;
  } catch {
    return true;
  }
}
