import FolderOpen from "lucide-solid/icons/folder-open";
import { t } from "../../i18n";
import { CopyIconButton } from "./CopyControls";

export type PathCopy = {
  active: boolean;
  ariaLabel: string;
  onClick: () => void;
};

export function PathMetaRow(props: {
  label: string;
  path: string;
  onReveal: (path: string) => void;
  copy?: PathCopy;
}) {
  return (
    <div class="meta-row">
      <span class="meta-key">{props.label}</span>
      <span class="meta-val mono">
        {props.path}
        <button
          class="meta-link-btn"
          type="button"
          aria-label={t("inspector.revealInFileManager")}
          onClick={() => props.onReveal(props.path)}
        >
          <span class="btn-icon">
            <FolderOpen class="icon-svg" aria-hidden="true" />
          </span>
        </button>
        {props.copy ? (
          <CopyIconButton
            active={props.copy.active}
            ariaLabel={props.copy.ariaLabel}
            onClick={props.copy.onClick}
          />
        ) : null}
      </span>
    </div>
  );
}
