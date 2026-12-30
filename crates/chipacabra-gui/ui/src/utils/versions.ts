import { displayVersion } from "./formatting";

export type VersionBump = "major" | "minor" | "patch" | null;

function parseSemverParts(raw: string): [number, number, number] | null {
  const cleaned = displayVersion(raw).replace(/^v/iu, "");
  const match = cleaned.match(/^(\d+)(?:\.(\d+))?(?:\.(\d+))?/u);
  if (!match) return null;
  return [Number(match[1]), Number(match[2] ?? 0), Number(match[3] ?? 0)];
}

export function versionBump(current: string | null, available: string): VersionBump {
  if (!current) return null;
  const oldParts = parseSemverParts(current);
  const newParts = parseSemverParts(available);
  if (!oldParts || !newParts) return null;
  if (newParts[0] > oldParts[0]) return "major";
  if (newParts[0] === oldParts[0] && newParts[1] > oldParts[1]) return "minor";
  if (newParts[0] === oldParts[0] && newParts[1] === oldParts[1] && newParts[2] > oldParts[2]) {
    return "patch";
  }
  return null;
}
