import type { JSX } from "@solidjs/web";
import { createSignal, onSettled } from "solid-js";
import { trapDialogFocus } from "../../utils/focus";

/** Shared modal backdrop and card wrapper used by the dialog components. */
export function ModalBackdrop(props: {
  label: string;
  onClose?: () => void;
  compact?: boolean;
  cardClass?: string;
  children: JSX.Element;
}) {
  const [backdrop, setBackdrop] = createSignal<HTMLDivElement>();
  onSettled(() => {
    const element = backdrop();
    if (!element) return;
    return trapDialogFocus(element);
  });

  const cardClass = () =>
    `modal-card${props.compact ? " compact" : ""}${props.cardClass ? ` ${props.cardClass}` : ""}`;

  return (
    // oxlint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-noninteractive-element-interactions -- Clicking the backdrop dismisses the modal; Escape is handled globally
    <div
      ref={(element) => {
        setBackdrop(element);
      }}
      class="modal-backdrop"
      // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role -- Native <dialog> would alter the app's modal layout and styling
      role="dialog"
      aria-modal="true"
      aria-label={props.label}
      onClick={(event) => {
        if (event.target === event.currentTarget) props.onClose?.();
      }}
    >
      <div class={cardClass()}>{props.children}</div>
    </div>
  );
}
