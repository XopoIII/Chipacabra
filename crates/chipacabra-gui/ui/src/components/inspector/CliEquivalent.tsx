import { t } from "../../i18n";
import { CopyLabeledButton } from "./CopyControls";
import type { CopyController } from "./types";

export function CliEquivalent(props: { cli: string; copy: CopyController }) {
  return (
    <div class="meta-section">
      <span class="meta-heading">{t("inspector.cliEquivalent")}</span>
      <div class="cli-box">
        <span class="cli-code" title={props.cli}>
          {props.cli}
        </span>
        <CopyLabeledButton
          active={props.copy.copiedKey() === "cli"}
          ariaLabel={t("inspector.copyCli")}
          onClick={() => props.copy.copyValue("cli", props.cli)}
        />
      </div>
    </div>
  );
}
