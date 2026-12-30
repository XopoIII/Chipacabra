import { render } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";

import App from "./App";
import { initI18n } from "./i18n";
// oxlint-disable-next-line import/no-unassigned-import -- Vite injects the app's global stylesheet from this side-effect import
import "./styles.css";

async function bootstrap() {
  try {
    initI18n(await invoke<string | null>("system_locale"));
  } catch {
    initI18n(null);
  }
  const root = document.querySelector("#root");
  if (!root) throw new Error("Missing #root element");
  render(() => <App />, root);
}

await bootstrap();
