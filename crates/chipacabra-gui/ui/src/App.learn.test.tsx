import { afterEach, beforeEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

import {
  SAMPLE_UPDATES,
  byText,
  click,
  flush,
  host,
  invokeMap,
  mountApp,
  setupAppHarness,
  teardownAppHarness,
} from "./test/appHarness";
import type { CheckView } from "./types";

beforeEach(() => setupAppHarness(mocks));
afterEach(teardownAppHarness);
function learnSourcePreviews() {
  const packagePreview = {
    provider: "winget",
    id: "Loose.App",
    existing: false,
    existingRuleId: null,
    confidence: null,
    confidenceLevel: null,
    confidenceSource: "package",
    installedVersion: "1.0",
    offeredVersion: null,
    repo: null,
    plan: {
      command: "winget upgrade --id Loose.App --exact --silent",
      mechanism: {
        key: "plan.mechanism.delegated",
        params: { tool: "winget" },
        fallback: "Delegated to winget",
      },
      verification: [
        {
          key: "plan.verify.managerTrust",
          params: { tool: "winget" },
          fallback: "Delegated to winget package verification",
        },
      ],
      requiresAdmin: true,
    },
  };
  const githubPreview = {
    provider: "github",
    id: "org/app",
    existing: true,
    existingRuleId: "org/app",
    confidence: 88,
    confidenceLevel: "high",
    confidenceSource: "heuristic",
    installedVersion: "1.0",
    offeredVersion: "v2.0",
    installedNewerThanOffered: true,
    repo: {
      fullName: "org/app",
      description: "App repo",
      stars: 42,
      latestTag: "v2.0",
      latestReleased: "2026-02-01",
      compatibleAssets: ["app.dmg", "app.zip"],
      selectedAsset: "app.dmg",
      warning: "unsigned",
    },
    plan: {
      command: null,
      mechanism: {
        key: "plan.mechanism.directDownload",
        params: { source: "GitHub Releases (org/app)" },
        fallback: "Verified direct download from GitHub Releases (org/app)",
      },
      verification: [
        {
          key: "plan.verify.sha256",
          fallback: "SHA-256 checksum (when published by source)",
        },
      ],
      requiresAdmin: false,
    },
  };
  return { packagePreview, githubPreview };
}

function setupLearnMocks() {
  const rule = { name: "OrgApp", provider: "github", id: "org/app" };
  invokeMap.check_updates = (): CheckView => ({
    updates: [
      {
        ...SAMPLE_UPDATES[0]!,
        name: "OrgApp",
        package: "org/app",
        provider: "github",
        profileRule: rule,
      },
    ],
    skipped: [
      {
        ...SAMPLE_UPDATES[1]!,
        name: "OrgApp",
        provider: "github",
        profileRule: rule,
      },
    ],
    upToDate: [
      {
        key: "uptodate:github:org/app",
        name: "ManagedApp",
        version: "1.0",
        provider: "github",
        source: "org/app",
        profileRule: { ...rule, name: "ManagedApp" },
      },
    ],
    errors: [],
    leftovers: [],
    unmanaged: [{ name: "Loose", reason: "No source" }],
    checkId: 21,
    wslPending: false,
  });
  invokeMap.search_sources = (): unknown[] => [
    {
      fullName: "org/app",
      description: "App repo",
      stars: 42,
      score: 88,
      confidenceLevel: "high",
      language: "Rust",
      pushedAt: "2026-01-01T00:00:00Z",
      archived: false,
      fork: false,
    },
  ];
  invokeMap.search_package_sources = (): unknown[] => [
    { name: "Loose", id: "Loose.App", version: "1.0", source: "winget" },
  ];
  const { packagePreview, githubPreview } = learnSourcePreviews();
  invokeMap.preview_source = vi.fn((args?: Record<string, unknown>) =>
    args?.provider === "github" ? githubPreview : packagePreview,
  );
}

async function removeUpdateInspectorRule(): Promise<void> {
  click(byText(host, "button.row-body", "OrgApp"));
  await flush();
  let resolveRemove!: (value: unknown) => void;
  invokeMap.remove_source_rule = vi.fn(
    () =>
      new Promise((resolve) => {
        resolveRemove = resolve;
      }),
  );
  click(byText(host, ".inspector button", "Remove source rule"));
  await flush();
  click(byText(host, ".inspector button", "Remove source rule"));
  resolveRemove(null);
  await flush();
  expect(invokeMap.remove_source_rule).toHaveBeenCalledWith({
    profilePath: null,
    name: "OrgApp",
    provider: "github",
  });
}

async function removeUpToDateInspectorRule(): Promise<void> {
  // Remove a learned rule from the up-to-date Inspector.
  invokeMap.remove_source_rule = vi.fn().mockResolvedValue(null);
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  click(byText(host, "button.row-body", "ManagedApp"));
  await flush();
  click(byText(host, ".inspector button", "Remove source rule"));
  await flush();
  expect(invokeMap.remove_source_rule).toHaveBeenCalledWith({
    profilePath: null,
    name: "ManagedApp",
    provider: "github",
  });
}

async function previewLearnDialog(): Promise<void> {
  // Open Find source for Loose: initial package preview, candidate confidence and GitHub preview.
  click(byText(host, "button.nav-item", "Apps"));
  await flush();
  click(byText(host, ".apps-accordion-toggle", "No update source"));
  await flush();
  click(byText(host, "button", "Find source"));
  await flush();
  expect(host.textContent).toContain("Package manager candidate (winget)");
  expect(host.textContent).toContain("winget upgrade --id Loose.App --exact --silent");
  expect(host.textContent).toContain("Administrator privileges required");
  click(byText(host, ".candidate-card", "org/app"));
  await flush();
  expect(host.textContent).toContain("Match: high confidence (88/100)");
  expect(host.textContent).toContain("Existing github rule: org/app");
  expect(host.textContent).toContain("Installed: 1.0");
  expect(host.textContent).toContain("Source offers: v2.0");
  expect(host.textContent).toContain(
    "Installed 1.0 is newer than the source offers (v2.0). Chipacabra will not offer a downgrade.",
  );
  expect(host.textContent).toContain("Verification plan");
  expect(host.textContent).toContain("SHA-256 checksum (when published by source)");
  expect(host.textContent).toContain("unsigned");
  expect(host.textContent).toContain("Latest release: v2.0 (2026-02-01)");

  // Remove the existing rule while the dialog stays open and re-previews.
  invokeMap.remove_source_rule = vi.fn().mockResolvedValue({
    key: "unmanaged:test",
    name: "Loose",
    reason: "No source",
  });
  click(byText(host, ".source-preview button", "Remove rule"));
  await flush();
  await flush();
  expect(invokeMap.remove_source_rule).toHaveBeenCalledWith({
    profilePath: null,
    name: "Loose",
    provider: "github",
  });
  expect(
    (invokeMap.preview_source as unknown as { mock: { calls: unknown[] } }).mock.calls.length,
  ).toBe(3);

  // Failed removal shows the error inside the open dialog.
  invokeMap.remove_source_rule = vi.fn().mockRejectedValue(new Error("remove failed"));
  click(byText(host, ".source-preview button", "Remove rule"));
  await flush();
  expect(host.textContent).toContain("remove failed");
}

it("previews learn sources with confidence, plan and removes learned rules", async () => {
  setupLearnMocks();

  mountApp();
  await flush();

  await removeUpdateInspectorRule();
  await removeUpToDateInspectorRule();
  await previewLearnDialog();
  click(byText(host, ".modal-footer button", "Cancel"));
  await flush();
  expect(
    host.querySelector('.modal-backdrop[aria-label="Choose update source for Loose"]'),
  ).toBeNull();
});
