import { invoke } from "@tauri-apps/api/core";
import type { DoctorCheck, DoctorFixReport } from "../types";
import type { AppContext } from "./context";

export interface DoctorApi {
  loadDoctor: () => Promise<void>;
  fixDoctorAll: () => Promise<void>;
}

async function loadDoctorImpl(ctx: AppContext): Promise<void> {
  try {
    ctx.doctorChecks[1](await invoke<DoctorCheck[]>("doctor_checks"));
  } catch {
    // Diagnostics are optional.
  }
}

async function fixDoctorAllImpl(ctx: AppContext): Promise<void> {
  ctx.doctorFixing[1](true);
  ctx.doctorFixError[1](null);
  ctx.doctorFixReport[1](null);
  try {
    const report = await invoke<DoctorFixReport>("doctor_fix", { profilePath: null });
    ctx.doctorChecks[1](report.checks);
    ctx.doctorFixReport[1](report);
    if (report.shouldRecheck) {
      void ctx.runCheck(true, true);
    }
  } catch (error) {
    ctx.doctorFixError[1](String(error));
  } finally {
    ctx.doctorFixing[1](false);
  }
}

export function createDoctorActions(ctx: AppContext): DoctorApi {
  return {
    loadDoctor: () => loadDoctorImpl(ctx),
    fixDoctorAll: () => fixDoctorAllImpl(ctx),
  };
}
