import { Show } from "solid-js";
import ExternalLink from "lucide-solid/icons/external-link";
import { t } from "../../i18n";
import type { UpdateView } from "../../types";
import { ReleaseNotes } from "../ReleaseNotes";

export function ReleaseNotesCard(props: { update: UpdateView; onOpenUrl: (url: string) => void }) {
  return (
    <Show when={props.update.releaseNotes || props.update.releaseUrl}>
      <div class="meta-section">
        <span class="meta-heading">{t("inspector.releaseNotes")}</span>
        <div class="notes-card">
          <Show
            when={props.update.releaseNotes}
            fallback={<span class="settings-line muted">{t("inspector.noInlineNotes")}</span>}
          >
            {(notes) => <ReleaseNotes text={notes()} onOpenUrl={props.onOpenUrl} />}
          </Show>
          <Show when={props.update.releaseUrl}>
            {(url) => (
              <button class="btn btn-sm" type="button" onClick={() => props.onOpenUrl(url())}>
                <span class="btn-icon">
                  <ExternalLink class="icon-svg" aria-hidden="true" />
                </span>
                {t("inspector.openReleasePage")}
              </button>
            )}
          </Show>
        </div>
      </div>
    </Show>
  );
}
