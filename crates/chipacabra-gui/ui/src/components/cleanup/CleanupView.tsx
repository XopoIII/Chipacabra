import { createMaintenanceController } from "./createMaintenanceController";
import { LeftoversSection } from "./LeftoversSection";
import { MaintenanceSection } from "./MaintenanceSection";
import type { CleanupViewProps } from "./types";

export function CleanupView(props: CleanupViewProps) {
  const controller = createMaintenanceController(props);

  return (
    <>
      <LeftoversSection view={props} />
      <MaintenanceSection view={props} controller={controller} />
    </>
  );
}
