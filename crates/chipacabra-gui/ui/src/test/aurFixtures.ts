import type { AurSessionStart, AurSessionSummary, UpdateView } from "../types";

export const AUR_UPDATES: UpdateView[] = [
  {
    package: "yay-bin",
    provider: "aur",
    source: "paru",
    origin: "system",
    name: "yay-bin",
    version: "12.3.1-1",
    available: "12.4.0-1",
    currentReleased: null,
    availableReleased: null,
    devel: true,
    installDate: "2024-05-01",
    lastUpdated: new Date(2026, 11, 20, 12).getTime() / 1000,
    installPath: "/usr/bin/yay",
    versionEvidence: {
      installedVersion: "12.3.1-1",
      installedSource: "system-manager",
      offeredVersion: "12.4.0-1",
      offeredSource: "aur-helper",
    },
  },
  {
    package: "foo-git",
    provider: "aur",
    source: "paru",
    origin: "system",
    name: "foo-git",
    version: "r10.abc-1",
    available: "r10.abc-1",
    currentReleased: null,
    availableReleased: null,
  },
  {
    package: "bash",
    provider: "linux",
    source: "pacman",
    origin: "system",
    name: "bash",
    version: "5.2.037-1",
    available: "5.2.038-1",
    currentReleased: null,
    availableReleased: null,
    installDate: "2023-03-04",
    lastUpdated: new Date(2026, 0, 10, 12).getTime() / 1000,
  },
];

export const SESSION: AurSessionStart = {
  operationId: "op-1",
  helper: "yay",
  display: "yay -S yay-bin",
  packages: ["yay-bin"],
  all: false,
};

export const SUMMARY: AurSessionSummary = {
  helper: "yay",
  all: false,
  outcomes: [
    { package: "yay-bin", name: "yay-bin", from: "12.3.1-1", to: "12.4.0-1", kind: "updated" },
    { package: "foo-git", name: "foo-git", from: "r1", to: "r1", kind: "pending" },
    { package: "bad", name: "bad", from: "1", to: "2", kind: "failed" },
    { package: "skip", name: "skip", from: "1", to: "2", kind: "cancelled" },
  ],
  logPath: "/tmp/aur.log",
};
