import { t } from "../../i18n";
import { CopyIconButton } from "./CopyControls";
import type { CopyController } from "./types";

export function PackageIdRow(props: { packageId: string; copy: CopyController }) {
  return (
    <div class="meta-row">
      <span class="meta-key">{t("inspector.packageId")}</span>
      <span class="meta-val mono">
        {props.packageId}
        <CopyIconButton
          active={props.copy.copiedKey() === "pkg"}
          ariaLabel={t("inspector.copyPackageId")}
          onClick={() => props.copy.copyValue("pkg", props.packageId)}
        />
      </span>
    </div>
  );
}
