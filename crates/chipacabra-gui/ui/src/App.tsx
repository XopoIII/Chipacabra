import { Show } from "solid-js";
import { AppActionDialogs } from "./app/AppActionDialogs";
import { SidebarSection, ToolbarSection } from "./app/AppChrome";
import { AppNotices } from "./app/AppNotices";
import { AppSettingsDialogs } from "./app/AppSettingsDialogs";
import { AppDock, AppViews } from "./app/AppViews";
import { ActionBar } from "./app/ActionBar";
import { createApp } from "./app/controller";

function App() {
  const app = createApp();
  const isMac = /Mac/iu.test(navigator.platform || navigator.userAgent);
  const hideInspector = () => app.activeTab[0]() === "settings";
  return (
    <div class={`window${isMac ? " mac" : ""}${hideInspector() ? " no-inspector" : ""}`}>
      <Show when={isMac}>
        <div class="rail-drag" data-tauri-drag-region />
      </Show>
      <SidebarSection app={app} />
      <main class="workspace">
        <ToolbarSection app={app} />
        <div class="stage">
          <AppNotices app={app} />
          <AppViews app={app} />
        </div>
        <AppDock app={app} />
        <ActionBar app={app} />
      </main>
      <AppSettingsDialogs app={app} />
      <AppActionDialogs app={app} />
    </div>
  );
}

export default App;
