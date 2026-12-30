import { t } from "../../i18n";
import type { Activity } from "../../types";
import { activityTooltip } from "../../utils";
import { AppHero } from "./AppHero";

export function ActivityInspector(props: { item: Activity }) {
  return (
    <>
      <AppHero name={props.item.name}>
        <span class={`chip ${props.item.ok ? "fresh" : "danger"}`}>
          {props.item.ok ? t("inspector.succeeded") : t("inspector.failed")}
        </span>
      </AppHero>
      <div class="meta-section">
        <span class="meta-heading">{t("inspector.details")}</span>
        <div class="notes-card">
          <div class="notes-content">{activityTooltip(props.item)}</div>
        </div>
      </div>
    </>
  );
}
