import { t } from "../../i18n";
import type { VersionEvidence } from "../../types";
import { CopyIconButton } from "./CopyControls";
import type { CopyController } from "./types";

export function VersionEvidenceRow(props: { evidence: VersionEvidence; copy: CopyController }) {
  const text = () =>
    `${props.evidence.installedSource ?? "unknown"} -> ${props.evidence.offeredSource}`;

  return (
    <div class="meta-row">
      <span class="meta-key">{t("inspector.versionEvidence")}</span>
      <span class="meta-val mono">
        {text()}
        <CopyIconButton
          active={props.copy.copiedKey() === "evidence"}
          ariaLabel={t("inspector.copyVersionEvidence")}
          onClick={() => props.copy.copyValue("evidence", text())}
        />
      </span>
    </div>
  );
}
