import { Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { AppTile } from "../AppTile";

export function AppHero(props: {
  name: string;
  icon?: string | null;
  publisher?: string | null;
  children?: JSX.Element;
}) {
  return (
    <div class="inspector-hero">
      <AppTile name={props.name} icon={props.icon} size="lg" />
      <div class="inspector-hero-text">
        <span class="inspector-title">{props.name}</span>
        <Show when={props.publisher}>
          {(pub) => <span class="inspector-publisher">{pub()}</span>}
        </Show>
        <div class="inspector-chips">{props.children}</div>
      </div>
    </div>
  );
}
