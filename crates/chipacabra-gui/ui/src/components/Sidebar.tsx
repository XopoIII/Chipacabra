import { Show } from "solid-js";
import type { LucideIcon } from "lucide-solid";
import ActivityIcon from "lucide-solid/icons/activity";
import CircleArrowUp from "lucide-solid/icons/circle-arrow-up";
import Box from "lucide-solid/icons/box";
import Cpu from "lucide-solid/icons/cpu";
import ListStart from "lucide-solid/icons/list-start";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import Settings from "lucide-solid/icons/settings";
import Sparkles from "lucide-solid/icons/sparkles";
import Undo2 from "lucide-solid/icons/undo-2";
import { t, type TranslationKey } from "../i18n";
import type { CheckProgress, DoctorCheck, IconColor, NavTab, QuarantineEntry } from "../types";
import { formatBytes, progressLabel, resolveText } from "../utils";
import { BrandMark } from "./BrandMark";

type SidebarProps = {
  iconColor: IconColor;
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  updatesCount: number;
  systemCount: number;
  appsCount: number;
  startupCount: string | number;
  leftoversCount: number;
  leftoverBytes: number;
  activityCount: number;
  wslChecking: boolean;
  wslProgress: CheckProgress;
  wslDetailsOpen: boolean;
  onOpenWslDetails: () => void;
  quarantine: QuarantineEntry[];
  busy: boolean;
  onUndoLast: () => void;
  doctorChecks: DoctorCheck[];
  doctorOpen: boolean;
  onOpenDoctor: () => void;
  onOpenSettings: () => void;
  updateAvailableVersion?: string | null;
  updateBusy?: boolean;
  onOpenUpdate?: () => void;
};

type DoctorState = "ok" | "warn" | "bad";

function doctorCheckLabel(check: DoctorCheck): string {
  return resolveText(check.labelMessage, check.label);
}

function doctorCheckDetail(check: DoctorCheck): string {
  return resolveText(check.detailMessage, check.detail);
}

function doctorState(checks: DoctorCheck[]): DoctorState {
  if (checks.some((check) => check.status === "fail")) return "bad";
  if (checks.some((check) => check.status === "warn")) return "warn";
  return "ok";
}

function doctorStatusLabel(state: DoctorState): string {
  return t(
    state === "bad"
      ? "doctor.status.fail"
      : state === "warn"
        ? "doctor.status.warn"
        : "doctor.status.ok",
  );
}

function doctorTooltip(checks: DoctorCheck[]): string {
  return checks
    .map((check) => {
      const status = t(`doctor.status.${check.status}` as TranslationKey);
      return `${status.toUpperCase()}: ${doctorCheckLabel(check)}: ${doctorCheckDetail(check)}`;
    })
    .join("\n");
}

function SidebarBrand(
  props: Pick<SidebarProps, "iconColor" | "updateAvailableVersion" | "updateBusy" | "onOpenUpdate">,
) {
  return (
    <div class="brand">
      <span class="brand-mark" aria-hidden="true">
        <BrandMark color={props.iconColor} size={28} badge />
      </span>
      <span class="brand-text">
        <span class="brand-name">Chipacabra</span>
        <span class="brand-sub">v0.35.1</span>
      </span>
      <Show when={(props.updateAvailableVersion || props.updateBusy) && props.onOpenUpdate}>
        <button
          class={`brand-update-btn${props.updateBusy ? " busy" : ""}`}
          type="button"
          aria-label={
            props.updateBusy
              ? t("brand.updatingTitle")
              : t("brand.updateAria", { version: props.updateAvailableVersion ?? "" })
          }
          title={
            props.updateBusy
              ? t("brand.updatingTitle")
              : t("brand.updateTitle", { version: props.updateAvailableVersion ?? "" })
          }
          onClick={() => props.onOpenUpdate?.()}
        >
          <Show
            when={!props.updateBusy}
            fallback={<LoaderCircle class="icon-svg spinner" aria-hidden="true" />}
          >
            <CircleArrowUp class="icon-svg" aria-hidden="true" />
          </Show>
        </button>
      </Show>
    </div>
  );
}

function NavItem(props: {
  active: boolean;
  icon: LucideIcon;
  labelKey: TranslationKey;
  badge: string | number;
  badgeClass?: string;
  onSelect: () => void;
}) {
  const Icon = props.icon;
  return (
    <button
      class={`nav-item${props.active ? " active" : ""}`}
      type="button"
      aria-current={props.active ? "page" : undefined}
      onClick={props.onSelect}
    >
      <span class="nav-icon">
        <Icon class="icon-svg" aria-hidden="true" />
      </span>
      <span class="nav-label">{t(props.labelKey)}</span>
      <span class={`nav-badge${props.badgeClass ? ` ${props.badgeClass}` : ""}`}>
        {props.badge}
      </span>
    </button>
  );
}

function SidebarNav(
  props: Pick<
    SidebarProps,
    | "activeTab"
    | "onSelectTab"
    | "updatesCount"
    | "systemCount"
    | "appsCount"
    | "startupCount"
    | "leftoversCount"
    | "leftoverBytes"
    | "activityCount"
  >,
) {
  return (
    <nav class="nav-list">
      <NavItem
        active={props.activeTab === "updates"}
        icon={CircleArrowUp}
        labelKey="nav.updates"
        badge={props.updatesCount}
        badgeClass={props.updatesCount > 0 ? "accent" : undefined}
        onSelect={() => props.onSelectTab("updates")}
      />
      <NavItem
        active={props.activeTab === "system"}
        icon={Cpu}
        labelKey="nav.system"
        badge={props.systemCount}
        badgeClass={props.systemCount > 0 ? "accent" : undefined}
        onSelect={() => props.onSelectTab("system")}
      />
      <NavItem
        active={props.activeTab === "apps"}
        icon={Box}
        labelKey="nav.apps"
        badge={props.appsCount}
        onSelect={() => props.onSelectTab("apps")}
      />
      <NavItem
        active={props.activeTab === "startup"}
        icon={ListStart}
        labelKey="nav.startup"
        badge={props.startupCount}
        onSelect={() => props.onSelectTab("startup")}
      />
      <NavItem
        active={props.activeTab === "cleanup"}
        icon={Sparkles}
        labelKey="nav.cleanup"
        badge={props.leftoverBytes > 0 ? formatBytes(props.leftoverBytes) : props.leftoversCount}
        badgeClass={props.leftoversCount > 0 ? "warn" : undefined}
        onSelect={() => props.onSelectTab("cleanup")}
      />
      <NavItem
        active={props.activeTab === "activity"}
        icon={ActivityIcon}
        labelKey="nav.activity"
        badge={props.activityCount}
        onSelect={() => props.onSelectTab("activity")}
      />
    </nav>
  );
}

function SidebarFooter(
  props: Pick<
    SidebarProps,
    | "activeTab"
    | "wslChecking"
    | "wslProgress"
    | "wslDetailsOpen"
    | "onOpenWslDetails"
    | "quarantine"
    | "busy"
    | "onUndoLast"
    | "doctorChecks"
    | "doctorOpen"
    | "onOpenDoctor"
    | "onOpenSettings"
  >,
) {
  const latestQuarantine = () => props.quarantine.at(-1);
  const currentDoctorState = () => doctorState(props.doctorChecks);

  return (
    <div class="rail-footer">
      <Show when={props.wslChecking}>
        <button
          class="rail-action"
          type="button"
          aria-label={t("nav.wslProgressAria", { percent: props.wslProgress.percent })}
          title={t("nav.wslProgressTitle", {
            label: progressLabel(props.wslProgress),
            percent: props.wslProgress.percent,
          })}
          aria-haspopup="dialog"
          aria-expanded={props.wslDetailsOpen ? "true" : "false"}
          onClick={props.onOpenWslDetails}
        >
          <span class="rail-action-icon spinner" aria-hidden="true">
            <LoaderCircle class="icon-svg" />
          </span>
          <span class="rail-action-text">{t("nav.wslScan")}</span>
          <span class="rail-action-meta">{props.wslProgress.percent}%</span>
        </button>
      </Show>

      <Show when={props.quarantine.length > 0}>
        <button
          class="rail-action undo-rail"
          type="button"
          aria-label={t("nav.undoLastAria")}
          title={t("nav.undoTitle", { label: latestQuarantine()?.label ?? "" })}
          disabled={props.busy}
          onClick={props.onUndoLast}
        >
          <span class="rail-action-icon">
            <Undo2 class="icon-svg" aria-hidden="true" />
          </span>
          <span class="rail-action-text">{t("nav.undoCleanup")}</span>
        </button>
      </Show>

      <Show when={props.doctorChecks.length > 0}>
        <button
          class="rail-action"
          type="button"
          aria-label={t("nav.doctorAria")}
          aria-haspopup="dialog"
          aria-expanded={props.doctorOpen ? "true" : "false"}
          title={doctorTooltip(props.doctorChecks)}
          onClick={props.onOpenDoctor}
        >
          <span class="rail-action-icon">
            <span
              class={`doctor-dot${currentDoctorState() === "ok" ? "" : ` ${currentDoctorState()}`}`}
            />
          </span>
          <span class="rail-action-text">{t("nav.doctor")}</span>
          <span class="rail-action-meta">{doctorStatusLabel(currentDoctorState())}</span>
        </button>
      </Show>

      <button
        class={`rail-action${props.activeTab === "settings" ? " active" : ""}`}
        type="button"
        aria-label={t("nav.settings")}
        aria-current={props.activeTab === "settings" ? "page" : undefined}
        title={t("nav.settings")}
        onClick={props.onOpenSettings}
      >
        <span class="rail-action-icon">
          <Settings class="icon-svg" aria-hidden="true" />
        </span>
        <span class="rail-action-text">{t("nav.settings")}</span>
      </button>
    </div>
  );
}

export function Sidebar(props: SidebarProps) {
  return (
    <aside class="rail" aria-label={t("nav.aria")}>
      <SidebarBrand
        iconColor={props.iconColor}
        updateAvailableVersion={props.updateAvailableVersion}
        updateBusy={props.updateBusy}
        onOpenUpdate={props.onOpenUpdate}
      />
      <SidebarNav
        activeTab={props.activeTab}
        onSelectTab={props.onSelectTab}
        updatesCount={props.updatesCount}
        systemCount={props.systemCount}
        appsCount={props.appsCount}
        startupCount={props.startupCount}
        leftoversCount={props.leftoversCount}
        leftoverBytes={props.leftoverBytes}
        activityCount={props.activityCount}
      />
      <div class="rail-spacer" />
      <SidebarFooter
        activeTab={props.activeTab}
        wslChecking={props.wslChecking}
        wslProgress={props.wslProgress}
        wslDetailsOpen={props.wslDetailsOpen}
        onOpenWslDetails={props.onOpenWslDetails}
        quarantine={props.quarantine}
        busy={props.busy}
        onUndoLast={props.onUndoLast}
        doctorChecks={props.doctorChecks}
        doctorOpen={props.doctorOpen}
        onOpenDoctor={props.onOpenDoctor}
        onOpenSettings={props.onOpenSettings}
      />
    </aside>
  );
}
