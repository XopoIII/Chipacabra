import { For } from "solid-js";
import Monitor from "lucide-solid/icons/monitor";
import Moon from "lucide-solid/icons/moon";
import Sun from "lucide-solid/icons/sun";
import { t } from "../../i18n";
import type { TextSize } from "../../types";
import { BrandMark } from "../BrandMark";
import type { SettingsDialogProps } from "./settingsTypes";

function ThemePicker(props: Pick<SettingsDialogProps, "theme" | "onThemeChange">) {
  return (
    <div class="segmented" role="radiogroup" aria-label={t("settings.colorThemeAria")}>
      <For
        each={[
          { mode: "system" as const, label: t("settings.themeSystem") },
          { mode: "dark" as const, label: t("settings.themeDark") },
          { mode: "light" as const, label: t("settings.themeLight") },
        ]}
      >
        {(entry) => (
          <button
            class={`segment-btn${props.theme === entry.mode ? " active" : ""}`}
            type="button"
            // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Segmented buttons are styled as radios; native inputs would alter markup
            role="radio"
            aria-checked={props.theme === entry.mode ? "true" : "false"}
            onClick={() => props.onThemeChange(entry.mode)}
          >
            <span class="btn-icon">
              {entry.mode === "system" ? (
                <Monitor class="icon-svg" aria-hidden="true" />
              ) : entry.mode === "dark" ? (
                <Moon class="icon-svg" aria-hidden="true" />
              ) : (
                <Sun class="icon-svg" aria-hidden="true" />
              )}
            </span>
            {entry.label}
          </button>
        )}
      </For>
    </div>
  );
}

function TextSizePicker(props: Pick<SettingsDialogProps, "textSize" | "onTextSizeChange">) {
  const options: { size: TextSize; label: string }[] = [
    { size: "standard", label: t("settings.textSizeStandard") },
    { size: "large", label: t("settings.textSizeLarge") },
    { size: "extra-large", label: t("settings.textSizeExtraLarge") },
  ];
  return (
    <div class="segmented" role="radiogroup" aria-label={t("settings.textSizeAria")}>
      <For each={options}>
        {(entry) => (
          <button
            class={`segment-btn${props.textSize === entry.size ? " active" : ""}`}
            type="button"
            // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Segmented buttons are styled as radios; native inputs would alter markup
            role="radio"
            aria-checked={props.textSize === entry.size ? "true" : "false"}
            onClick={() => props.onTextSizeChange(entry.size)}
          >
            {entry.label}
          </button>
        )}
      </For>
    </div>
  );
}

function IconColorPicker(props: Pick<SettingsDialogProps, "iconColor" | "onIconColorChange">) {
  return (
    <div class="icon-color-row">
      <span class="icon-color-preview" aria-hidden="true">
        <BrandMark color={props.iconColor} size={30} badge />
      </span>
      <div
        class="segmented icon-color-picker"
        role="radiogroup"
        aria-label={t("settings.iconColorAria")}
      >
        <For
          each={[
            {
              color: "auto" as const,
              label: t("settings.iconColorAuto"),
              swatch: "currentColor",
            },
            {
              color: "mint" as const,
              label: t("settings.iconColorMint"),
              swatch: "#38d9a9",
            },
            {
              color: "coral" as const,
              label: t("settings.iconColorCoral"),
              swatch: "#e06c58",
            },
            {
              color: "blue" as const,
              label: t("settings.iconColorBlue"),
              swatch: "#61afef",
            },
          ]}
        >
          {(entry) => (
            <button
              class={`segment-btn${props.iconColor === entry.color ? " active" : ""}`}
              type="button"
              // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Segmented buttons are styled as radios; native inputs would alter markup
              role="radio"
              aria-checked={props.iconColor === entry.color ? "true" : "false"}
              onClick={() => props.onIconColorChange(entry.color)}
            >
              <span
                class={`icon-swatch${entry.color === "auto" ? " auto" : ""}`}
                style={entry.color === "auto" ? undefined : { background: entry.swatch }}
                aria-hidden="true"
              />
              {entry.label}
            </button>
          )}
        </For>
      </div>
    </div>
  );
}

export function SettingsAppearance(
  props: Pick<
    SettingsDialogProps,
    "theme" | "onThemeChange" | "textSize" | "onTextSizeChange" | "iconColor" | "onIconColorChange"
  >,
) {
  return (
    <section class="settings-card">
      <div class="settings-title">{t("settings.appearance")}</div>
      <ThemePicker theme={props.theme} onThemeChange={props.onThemeChange} />
      <div class="settings-subtitle">{t("settings.textSize")}</div>
      <TextSizePicker textSize={props.textSize} onTextSizeChange={props.onTextSizeChange} />
      <p class="settings-line muted">{t("settings.textSizeHint")}</p>
      <div class="settings-subtitle">{t("settings.iconColor")}</div>
      <IconColorPicker iconColor={props.iconColor} onIconColorChange={props.onIconColorChange} />
    </section>
  );
}
