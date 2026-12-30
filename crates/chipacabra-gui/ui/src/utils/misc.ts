import type { SourceDialogState } from "../types";

export const CLOSED_SOURCE_DIALOG: SourceDialogState = {
  open: false,
  name: "",
  candidates: [],
  packages: [],
  selected: null,
  selectedPackage: null,
  manualUrl: "",
  asset: "",
  preview: null,
  error: null,
};

/** Matches an app or update by its display name or package identifier only. */
export function matchesNameOrPackage(
  needle: string,
  name: string,
  packageId?: string | null,
): boolean {
  if (!needle) return true;
  return name.toLowerCase().includes(needle) || (packageId ?? "").toLowerCase().includes(needle);
}

export function mergeBy<T>(previous: T[], incoming: T[], keyFn: (item: T) => string): T[] {
  if (incoming.length === 0) return previous;
  const incomingKeys = new Set(incoming.map((item) => keyFn(item)));
  return [...previous.filter((item) => !incomingKeys.has(keyFn(item))), ...incoming];
}
