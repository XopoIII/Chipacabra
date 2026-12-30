import { For, Show, createEffect, createMemo, createSignal } from "solid-js";
import Check from "lucide-solid/icons/check";
import ChevronRight from "lucide-solid/icons/chevron-right";
import Trash from "lucide-solid/icons/trash";
import { t } from "../../i18n";
import type { InspectorTarget, UnmanagedView, WslAppView } from "../../types";
import { NO_SOURCE_FILTER, displayVersion, isLinuxPlatform, resolveText } from "../../utils";
import { AppTile } from "../AppTile";
import { APP_LIST_PAGE_SIZE, type AppsDockProps, type DockState } from "./types";

function WslRow(props: {
  app: WslAppView;
  selectedKeys: Set<string>;
  onToggleWslApp: (app: WslAppView) => void;
}) {
  const checked = () => props.selectedKeys.has(props.app.key);
  return (
    <div class={`item-row${checked() ? " checked" : ""}`}>
      {/* oxlint-disable jsx-a11y/prefer-tag-over-role -- custom styled button checkbox preserves existing row markup and styling */}
      <button
        class={`row-check${checked() ? " checked" : ""}`}
        type="button"
        role="checkbox"
        aria-checked={checked() ? "true" : "false"}
        aria-label={t("apps.selectAria", { name: props.app.name })}
        onClick={() => props.onToggleWslApp(props.app)}
      >
        <Check class="icon-svg" aria-hidden="true" />
      </button>
      {/* oxlint-enable jsx-a11y/prefer-tag-over-role -- custom styled button checkbox preserves existing row markup and styling */}
      <div class="row-body">
        <AppTile name={props.app.name} icon={null} size="md" />
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name" title={props.app.name}>
              {props.app.name}
            </span>
            <Show when={props.app.package.toLowerCase() !== props.app.name.toLowerCase()}>
              <span class="row-pkg-id" title={props.app.package}>
                {props.app.package}
              </span>
            </Show>
          </span>
          <span class="row-sub-line">
            <span class="row-sub-text">
              {props.app.distro} · {props.app.manager}
              {props.app.target ? ` · ${props.app.target}` : ""}
            </span>
          </span>
        </span>
        <span class="ver-col">
          <span class="chip fresh">{displayVersion(props.app.version)}</span>
          <Show when={props.app.available}>
            {(available) => <span class="chip accent">→ {displayVersion(available())}</span>}
          </Show>
        </span>
      </div>
    </div>
  );
}

function WslAccordion(props: {
  open: boolean;
  onToggle: () => void;
  apps: WslAppView[];
  visibleApps: WslAppView[];
  remaining: number;
  onShowMore: () => void;
  onScroll: (event: Event & { currentTarget: HTMLDivElement }) => void;
  allSelected: boolean;
  onToggleAll: () => void;
  selectedKeys: Set<string>;
  onToggleApp: (app: WslAppView) => void;
}) {
  return (
    <div class={`apps-accordion${props.open ? " open" : ""}`}>
      <div class="apps-accordion-head">
        <button
          class="apps-accordion-toggle"
          type="button"
          aria-expanded={props.open ? "true" : "false"}
          onClick={props.onToggle}
        >
          <span class={`group-caret${props.open ? " open" : ""}`}>
            <ChevronRight class="icon-svg" aria-hidden="true" />
          </span>
          <span class="group-title">
            {t(isLinuxPlatform() ? "apps.systemSection" : "apps.wslSection", {
              count: props.apps.length,
            })}
          </span>
        </button>
        <button class="btn btn-sm" type="button" onClick={props.onToggleAll}>
          {props.allSelected ? t("apps.clearSelection") : t("apps.selectAll")}
        </button>
      </div>
      <Show when={props.open}>
        <div class="apps-accordion-body" onScroll={props.onScroll}>
          <For each={props.visibleApps}>
            {(app) => (
              <WslRow
                app={app}
                selectedKeys={props.selectedKeys}
                onToggleWslApp={props.onToggleApp}
              />
            )}
          </For>
          <Show when={props.remaining > 0}>
            <div class="apps-list-footer">
              <span class="row-sub-text">
                {t("apps.shownCount", {
                  shown: props.visibleApps.length,
                  total: props.apps.length,
                })}
              </span>
              <button class="btn btn-sm" type="button" onClick={props.onShowMore}>
                {t("apps.showMore", { count: props.remaining })}
              </button>
            </div>
          </Show>
        </div>
      </Show>
    </div>
  );
}

function UnmanagedRow(props: {
  app: UnmanagedView;
  inspectorTarget: InspectorTarget | null;
  learning: string | null;
  busy: boolean;
  onFocusUnmanaged: (app: UnmanagedView) => void;
  onFindSource: (name: string) => void;
  onUninstallUnmanaged: (app: UnmanagedView) => void;
}) {
  const focused = () =>
    props.inspectorTarget?.kind === "unmanaged" && props.inspectorTarget.name === props.app.name;
  return (
    <div class={`item-row${focused() ? " focused" : ""}`}>
      <button
        class="row-body"
        type="button"
        aria-pressed={focused() ? "true" : "false"}
        onClick={() => props.onFocusUnmanaged(props.app)}
      >
        <AppTile name={props.app.name} icon={props.app.icon} size="md" />
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name">{props.app.name}</span>
            <Show when={props.app.version}>
              {(ver) => <span class="chip">{displayVersion(ver())}</span>}
            </Show>
          </span>
          <span class="row-sub-line">
            <span class="row-sub-text">
              {resolveText(props.app.reasonMessage, props.app.reason)}
            </span>
          </span>
        </span>
      </button>
      <Show when={props.app.uninstallable}>
        <button
          class="btn btn-sm btn-danger-ghost"
          type="button"
          aria-label={t("inspector.uninstallAria", { name: props.app.name })}
          title={t("inspector.uninstall")}
          disabled={props.busy}
          onClick={() => props.onUninstallUnmanaged(props.app)}
        >
          <span class="btn-icon">
            <Trash class="icon-svg" aria-hidden="true" />
          </span>
          {t("inspector.uninstall")}
        </button>
      </Show>
      <button
        class="btn btn-sm"
        type="button"
        disabled={props.learning !== null || props.busy}
        onClick={() => props.onFindSource(props.app.name)}
      >
        {props.learning === props.app.name ? t("apps.searching") : t("apps.findSource")}
      </button>
    </div>
  );
}

function UnmanagedAccordion(props: {
  open: boolean;
  onToggle: () => void;
  apps: UnmanagedView[];
  inspectorTarget: InspectorTarget | null;
  learning: string | null;
  busy: boolean;
  onFocusUnmanaged: (app: UnmanagedView) => void;
  onFindSource: (name: string) => void;
  onUninstallUnmanaged: (app: UnmanagedView) => void;
}) {
  return (
    <div class={`apps-accordion${props.open ? " open" : ""}`}>
      <div class="apps-accordion-head">
        <button
          class="apps-accordion-toggle"
          type="button"
          aria-expanded={props.open ? "true" : "false"}
          onClick={props.onToggle}
        >
          <span class={`group-caret${props.open ? " open" : ""}`}>
            <ChevronRight class="icon-svg" aria-hidden="true" />
          </span>
          <span class="group-title">
            {t("apps.unmanagedSection", { count: props.apps.length })}
          </span>
        </button>
      </div>
      <Show when={props.open}>
        <div class="apps-accordion-body">
          <For each={props.apps}>
            {(app) => (
              <UnmanagedRow
                app={app}
                inspectorTarget={props.inspectorTarget}
                learning={props.learning}
                busy={props.busy}
                onFocusUnmanaged={props.onFocusUnmanaged}
                onFindSource={props.onFindSource}
                onUninstallUnmanaged={props.onUninstallUnmanaged}
              />
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}

function isOnlyProviderFilter(providerFilter: Set<string>, provider: string): boolean {
  return providerFilter.size === 1 && providerFilter.has(provider);
}

function nextOpenSection(
  state: DockState,
  providerFilter: Set<string>,
): "wsl" | "unmanaged" | undefined {
  const { subTab, needle, wslVisible, unmanagedVisible } = state;
  const onlyWsl = isOnlyProviderFilter(providerFilter, "wsl");
  const onlyUnmanaged = isOnlyProviderFilter(providerFilter, NO_SOURCE_FILTER);
  if (subTab === "wsl" || onlyWsl) return wslVisible ? "wsl" : undefined;
  if (subTab === "unmanaged" || onlyUnmanaged) return unmanagedVisible ? "unmanaged" : undefined;
  if (subTab === "all" && providerFilter.size === 0 && needle) {
    if (wslVisible && !unmanagedVisible) return "wsl";
    if (unmanagedVisible && !wslVisible) return "unmanaged";
  }
  return undefined;
}

export function AppsDock(props: AppsDockProps) {
  const [openSection, setOpenSection] = createSignal<"wsl" | "unmanaged" | null>(null);
  const [visibleWslCount, setVisibleWslCount] = createSignal(APP_LIST_PAGE_SIZE);

  const showWsl = () =>
    (props.subTab === "all" || props.subTab === "wsl") && props.wslApps.length > 0;
  const showUnmanaged = () =>
    (props.subTab === "all" || props.subTab === "unmanaged") && props.unmanaged.length > 0;

  const wslList = createMemo(() =>
    props.wslApps.toSorted(
      (left, right) =>
        left.distro.localeCompare(right.distro) || left.name.localeCompare(right.name),
    ),
  );
  const visibleWslList = createMemo(() => wslList().slice(0, visibleWslCount()));
  const remainingWslCount = createMemo(() =>
    Math.max(0, wslList().length - visibleWslList().length),
  );
  const showMoreWsl = () =>
    setVisibleWslCount((current) => Math.min(wslList().length, current + APP_LIST_PAGE_SIZE));
  const handleWslScroll = (event: Event & { currentTarget: HTMLDivElement }) => {
    const el = event.currentTarget;
    if (remainingWslCount() > 0 && el.scrollTop + el.clientHeight >= el.scrollHeight - 160) {
      showMoreWsl();
    }
  };

  createEffect(
    () => ({
      subTab: props.subTab,
      provider: [...props.providerFilter].toSorted().join(","),
      providerFilter: props.providerFilter,
      needle: props.query.trim(),
      wslVisible: showWsl(),
      unmanagedVisible: showUnmanaged(),
    }),
    (state) => {
      setVisibleWslCount(APP_LIST_PAGE_SIZE);
      setOpenSection((current) => {
        const cleaned =
          current === "wsl" && !state.wslVisible
            ? null
            : current === "unmanaged" && !state.unmanagedVisible
              ? null
              : current;
        const next = nextOpenSection(state, state.providerFilter);
        return next === undefined ? cleaned : next;
      });
    },
  );

  const toggleSection = (section: "wsl" | "unmanaged") => {
    setOpenSection(openSection() === section ? null : section);
  };

  return (
    <Show when={showWsl() || showUnmanaged()}>
      <section class="apps-dock">
        <Show when={showWsl()}>
          <WslAccordion
            open={openSection() === "wsl"}
            onToggle={() => toggleSection("wsl")}
            apps={props.wslApps}
            visibleApps={visibleWslList()}
            remaining={remainingWslCount()}
            onShowMore={showMoreWsl}
            onScroll={handleWslScroll}
            allSelected={props.allWslSelected}
            onToggleAll={props.onToggleAllWslApps}
            selectedKeys={props.selectedKeys}
            onToggleApp={props.onToggleWslApp}
          />
        </Show>
        <Show when={showUnmanaged()}>
          <UnmanagedAccordion
            open={openSection() === "unmanaged"}
            onToggle={() => toggleSection("unmanaged")}
            apps={props.unmanaged}
            inspectorTarget={props.inspectorTarget}
            learning={props.learning}
            busy={props.busy}
            onFocusUnmanaged={props.onFocusUnmanaged}
            onFindSource={props.onFindSource}
            onUninstallUnmanaged={props.onUninstallUnmanaged}
          />
        </Show>
      </section>
    </Show>
  );
}
