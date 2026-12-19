import { canDo, loadAccess } from "@/lib/auth/permissions";
import {
  loadOverview as loadAttendanceOverview,
  loadPosting as loadAttendancePosting,
} from "../../attendance/_lib/load";
import type {
  Overview as AttendanceOverview,
  Posting as AttendancePosting,
} from "../../attendance/_lib/types";
import { loadStageCounts } from "../../admissions/_lib/load";
import type { StageCounts } from "../../admissions/_lib/types";
import { loadFeeSummary } from "../../fees/_lib/load";
import type { FeeSummary } from "../../fees/_lib/types";

/**
 * The numbers the home screen shows, gathered once per render. Each figure is only loaded when the
 * viewer may see its module; the API gates every endpoint again regardless, and a module the viewer
 * may not see is simply absent from the board.
 */
export interface DashboardData {
  attendance: AttendanceOverview | null;
  posting: AttendancePosting | null;
  fees: FeeSummary | null;
  feesVisible: boolean;
  admissions: StageCounts | null;
}

export async function loadDashboard(): Promise<DashboardData> {
  // The three figures start with the permission check, not after it. A figure the viewer may not see
  // is asked for and refused by the API at once, which costs less than waiting a round trip for the
  // answer to a question the API will answer again anyway; it is left out of the board below.
  const [access, attendance, posting, fees, admissions] = await Promise.all([
    loadAccess(),
    loadAttendanceOverview(),
    loadAttendancePosting(),
    loadFeeSummary(),
    loadStageCounts(),
  ]);
  const permissions = access?.permissions ?? [];
  const canSeeAttendance = canDo(permissions, "attendance.view");
  const canSeeFees = canDo(permissions, "fees.view");
  const canSeeAdmissions = canDo(permissions, "admissions.view");

  return {
    attendance: canSeeAttendance ? attendance : null,
    posting: canSeeAttendance ? posting : null,
    fees: canSeeFees ? fees : null,
    feesVisible: canSeeFees,
    admissions: canSeeAdmissions ? admissions : null,
  };
}

export type { AttendanceOverview, AttendancePosting, FeeSummary, StageCounts };
