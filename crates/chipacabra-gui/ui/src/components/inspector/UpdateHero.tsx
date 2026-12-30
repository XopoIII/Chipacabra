import { Show } from "solid-js";
import { t, type TranslationKey } from "../../i18n";
import type { UpdateView } from "../../types";
import { providerChipClass, providerLabel, type VersionBump } from "../../utils";
import { AppHero } from "./AppHero";

function bumpLabel(bump: "major" | "minor" | "patch"): string {
  return t(`update.bump.${bump}` as TranslationKey);
}

export function UpdateHero(props: {
  update: UpdateView;
  bump: VersionBump;
  pendingReboot: boolean;
  restartRequired: boolean;
}) {
  return (
    <AppHero name={props.update.name} icon={props.update.icon} publisher={props.update.publisher}>
      <span class={providerChipClass(props.update.provider)}>{providerLabel(props.update)}</span>
      <Show when={props.bump}>
        {(kind) => (
          <span class={`chip${kind() === "major" ? " warn" : " accent"}`}>{bumpLabel(kind())}</span>
        )}
      </Show>
      <Show when={props.pendingReboot}>
        <span class="chip warn">{t("update.restartPending")}</span>
      </Show>
      <Show when={props.restartRequired}>
        <span class="chip">{t("update.restartRequired")}</span>
      </Show>
    </AppHero>
  );
}
