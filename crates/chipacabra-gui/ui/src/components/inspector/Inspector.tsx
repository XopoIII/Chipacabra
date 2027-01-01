import { Show, createEffect, createSignal } from "solid-js";
import X from "lucide-solid/icons/x";
import { t } from "../../i18n";
import { InspectorDetail } from "./InspectorDetail";
import { InspectorOverview } from "./InspectorOverview";
import type { CopyController, InspectorProps, ResolvedInspector } from "./types";

function kickerText(item: ResolvedInspector): string {
  if (!item) return t("inspector.kicker.overview");
  switch (item.kind) {
    case "update":
      return t("inspector.kicker.update");
    case "skipped":
      return t("inspector.kicker.skipped");
    case "upToDate":
      return t("inspector.kicker.upToDate");
    case "unmanaged":
      return t("inspector.kicker.unmanaged");
    case "leftover":
      return t("inspector.kicker.leftover");
    case "startup":
      return t("inspector.kicker.startup");
    case "activity":
      return t("inspector.kicker.activity");
  }
}

export function Inspector(props: InspectorProps) {
  const [copiedKey, setCopiedKey] = createSignal<string | null>(null);

  createEffect(
    () => copiedKey(),
    (id) => {
      if (id === null) return;
      const timer = setTimeout(() => {
        setCopiedKey((current) => (current === id ? null : current));
      }, 1400);
      return () => clearTimeout(timer);
    },
  );

  function copyValue(id: string, value: string) {
    void navigator.clipboard?.writeText(value);
    setCopiedKey(id);
  }

  const copy: CopyController = { copiedKey, copyValue };
  const kicker = () => kickerText(props.resolved);

  return (
    <aside class={`inspector${props.openMobile ? " open" : ""}`} aria-label={t("inspector.aria")}>
      <div class="inspector-head">
        <span class="inspector-kicker">{kicker()}</span>
        <button
          class="icon-btn inspector-close"
          type="button"
          aria-label={t("inspector.close")}
          onClick={props.onCloseMobile}
        >
          <X class="icon-svg" aria-hidden="true" />
        </button>
      </div>

      <div class="inspector-scroll">
        <Show when={props.resolved} keyed fallback={<InspectorOverview view={props} />}>
          {(current) => <InspectorDetail current={current} view={props} copy={copy} />}
        </Show>
      </div>
    </aside>
  );
}
