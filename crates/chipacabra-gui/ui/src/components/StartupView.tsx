import { For, Show, createMemo } from "solid-js";
import LoaderCircle from "lucide-solid/icons/loader-circle";
import { t } from "../i18n";
import type { StartupEntry, StartupReport } from "../types";

type StartupViewProps = {
  report: StartupReport | null;
  loading: boolean;
  error: string | null;
  query: string;
  advanced: boolean;
  focusedId: string | null;
  onFocus: (entry: StartupEntry) => void;
  onToggleAdvanced: () => void;
  onDetailedScan: () => void;
  onRetry: () => void;
};

function matchesQuery(entry: StartupEntry, needle: string): boolean {
  if (!needle) return true;
  return [
    entry.name,
    entry.source,
    entry.state,
    entry.trigger,
    entry.program ?? "",
    entry.command,
    entry.location,
    entry.publisher ?? "",
  ]
    .join(" ")
    .toLowerCase()
    .includes(needle);
}

function StartupControls(props: StartupViewProps & { visibleCount: number }) {
  return (
    <>
      <div class="startup-controls">
        <label class="startup-toggle">
          <input
            type="checkbox"
            checked={props.advanced}
            onChange={() => props.onToggleAdvanced()}
          />
          <span>{t("startup.advanced")}</span>
        </label>
        <button
          class="btn btn-sm"
          type="button"
          disabled={props.loading}
          title={t("startup.detailedHint")}
          onClick={() => props.onDetailedScan()}
        >
          <Show when={props.loading} fallback={t("startup.detailed")}>
            <LoaderCircle class="icon-svg spinner" aria-hidden="true" />
            {t("startup.detailedScanning")}
          </Show>
        </button>
        <Show when={props.report}>
          {(report) => (
            <span class="startup-summary">
              {t("startup.count", {
                visible: props.visibleCount,
                total: report().entries.length,
              })}
            </span>
          )}
        </Show>
        <Show when={props.report?.detailed}>
          <span class="startup-badge">{t("startup.detailedBadge")}</span>
        </Show>
        <Show when={props.error}>
          {(error) => (
            <>
              <span class="startup-error">{error()}</span>
              <button class="btn btn-sm" type="button" onClick={() => props.onRetry()}>
                {t("startup.retry")}
              </button>
            </>
          )}
        </Show>
      </div>
      <Show when={props.report && props.report.warnings.length > 0}>
        <output class="startup-warnings">
          <span class="startup-warnings-title">
            {t("startup.warnings", { n: props.report?.warnings.length ?? 0 })}
          </span>
          <For each={props.report?.warnings ?? []}>
            {(warning) => <span class="startup-warning">{warning}</span>}
          </For>
        </output>
      </Show>
    </>
  );
}

function StartupRow(props: { entry: StartupEntry; selected: boolean; onSelect: () => void }) {
  return (
    <div class={`item-row${props.selected ? " focused" : ""}`}>
      <button
        class="row-body"
        type="button"
        aria-label={props.entry.name}
        aria-pressed={props.selected ? "true" : "false"}
        onClick={props.onSelect}
      >
        <span class="row-info">
          <span class="row-title-line">
            <span class="row-name">{props.entry.name}</span>
            <span class={`startup-state startup-state-${props.entry.state}`}>
              {props.entry.state}
            </span>
            <Show when={props.entry.running === true}>
              <span class="startup-state startup-state-enabled">{t("startup.running")}</span>
            </Show>
            <Show when={props.entry.running === false}>
              <span class="startup-state">{t("startup.stopped")}</span>
            </Show>
            <Show when={props.entry.hidden}>
              <span class="startup-flag">{t("startup.flagHidden")}</span>
            </Show>
            <Show when={props.entry.orphaned}>
              <span class="startup-flag startup-flag-danger">{t("startup.flagOrphaned")}</span>
            </Show>
          </span>
          <span class="row-sub-line">
            <span class="row-sub-text">
              {props.entry.source} · {props.entry.trigger} · {props.entry.scope} ·{" "}
              {props.entry.program || props.entry.command || props.entry.location}
            </span>
          </span>
        </span>
      </button>
    </div>
  );
}

export function StartupView(props: StartupViewProps) {
  const visible = createMemo(() => {
    const report = props.report;
    if (!report) return [];
    const needle = props.query.trim().toLowerCase();
    return report.entries.filter(
      (entry) =>
        (props.advanced || (!entry.advanced && !entry.system)) && matchesQuery(entry, needle),
    );
  });

  return (
    <>
      <StartupControls {...props} visibleCount={visible().length} />
      <Show
        when={!props.loading || props.report !== null}
        fallback={
          <div class="scan-card">
            <div class="scan-head">
              <span class="scan-title">{t("startup.scanning")}</span>
            </div>
            <span class="scan-stage-label">{t("startup.scanning")}…</span>
          </div>
        }
      >
        <Show
          when={visible().length > 0}
          fallback={
            <div class="empty-state">
              <span class="empty-badge neutral">{t("startup.emptyBadge")}</span>
              <span class="empty-title">{t("startup.emptyTitle")}</span>
              <span class="empty-desc">{t("startup.empty")}</span>
            </div>
          }
        >
          <div class="list-stack">
            <For each={visible()} keyed={(entry) => entry.id}>
              {(entry) => (
                <StartupRow
                  entry={entry()}
                  selected={props.focusedId === entry().id}
                  onSelect={() => props.onFocus(entry())}
                />
              )}
            </For>
          </div>
        </Show>
      </Show>
    </>
  );
}
