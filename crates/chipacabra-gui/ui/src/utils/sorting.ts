import { t, type TranslationKey } from "../i18n";
import type { UpdateSortMode, UpdateView } from "../types";
import { providerLabel } from "./providers";

export const UPDATE_SORT_ORDER: UpdateSortMode[] = [
  "default",
  "name",
  "installed",
  "available",
  "provider",
  "installDate",
  "lastUpdated",
];

/** Next sort mode in the deterministic cycle. */
export function nextUpdateSort(mode: UpdateSortMode): UpdateSortMode {
  const index = UPDATE_SORT_ORDER.indexOf(mode);
  return UPDATE_SORT_ORDER[(index + 1) % UPDATE_SORT_ORDER.length] ?? "default";
}

/** Translated label for a sort field shown on the cycle button. */
export function updateSortLabel(mode: UpdateSortMode): string {
  return t(`updates.sortField.${mode}` as TranslationKey);
}

function compareSortText(left: string, right: string): number {
  return left.localeCompare(right, undefined, { sensitivity: "base", numeric: true });
}

function compareOptionalAsc(
  left: string | null | undefined,
  right: string | null | undefined,
): number {
  if (left && right) return compareSortText(left, right);
  if (left) return -1;
  if (right) return 1;
  return 0;
}

function compareOptionalDescText(
  left: string | null | undefined,
  right: string | null | undefined,
): number {
  if (left && right) return compareSortText(right, left);
  if (left) return -1;
  if (right) return 1;
  return 0;
}

function compareOptionalDescNumber(
  left: number | null | undefined,
  right: number | null | undefined,
): number {
  if (left !== null && left !== undefined && right !== null && right !== undefined) {
    return right - left;
  }
  if (left !== null && left !== undefined) return -1;
  if (right !== null && right !== undefined) return 1;
  return 0;
}

/** Returns updates sorted for display without mutating the input array. */
export function sortUpdates(updates: UpdateView[], mode: UpdateSortMode): UpdateView[] {
  if (mode === "default") return updates;
  const copy = [...updates];
  copy.sort((left, right) => {
    let result = 0;
    switch (mode) {
      case "name":
        result = compareSortText(left.name, right.name);
        break;
      case "installed":
        result = compareOptionalAsc(left.version, right.version);
        break;
      case "available":
        result = compareOptionalAsc(left.available, right.available);
        break;
      case "provider":
        result = compareSortText(providerLabel(left), providerLabel(right));
        break;
      case "installDate":
        result = compareOptionalDescText(left.installDate, right.installDate);
        break;
      case "lastUpdated":
        result = compareOptionalDescNumber(left.lastUpdated, right.lastUpdated);
        break;
      default:
        result = 0;
    }
    if (result !== 0) return result;
    return (
      compareSortText(left.name, right.name) ||
      compareSortText(left.package, right.package) ||
      compareSortText(left.provider, right.provider)
    );
  });
  return copy;
}
