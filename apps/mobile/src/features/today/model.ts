type TaskModule = "fees" | "attendance" | "notices" | "staff" | "admissions";

/** One task on Today: what `GET /v1/tasks` calls a my-task, with the module that owns it. */
export interface TodayTask {
  id: string;
  title: string;
  preview: string;
  module: TaskModule;
  dueOn: string | null;
  state: "open" | "waiting" | "done";
  waitingOn?: string;
  /** Lines shown when the row opens out; none means it does not open. */
  details: readonly { label: string; value: string }[];
}

export type Bucket = "needs" | "soon" | "waiting" | "done";

/** Which of the four groups a task belongs to; derived, never stored. */
export function bucketOf(task: TodayTask, today: string): Bucket {
  if (task.state === "done") return "done";
  if (task.state === "waiting") return "waiting";
  return task.dueOn === null || task.dueOn <= today ? "needs" : "soon";
}

export interface Deadline {
  id: string;
  title: string;
  dueOn: string;
}

interface Measure {
  value: number;
  of: number;
}

export interface TodayData {
  today: string;
  readAt: Date;
  /** Null when the person may not see fees. */
  collected: Measure | null;
  /** Null when the person may not see attendance. */
  registers: Measure | null;
  tasks: readonly TodayTask[];
  deadlines: readonly Deadline[];
}

/** A task as the API sends it. */
export interface ApiTask {
  id: string;
  title: string;
  body: string;
  status: "todo" | "in-progress" | "done";
  dueOn: string | null;
  overdue: boolean;
  targetType: "student" | "staff" | "applicant";
  recordName: string;
}

const MODULE_OF: Record<ApiTask["targetType"], TaskModule> = {
  student: "attendance",
  staff: "staff",
  applicant: "admissions",
};

export function toTodayTask(task: ApiTask): TodayTask {
  const details = [
    ...(task.recordName ? [{ label: "About", value: task.recordName }] : []),
    ...(task.overdue ? [{ label: "Status", value: "Overdue" }] : []),
  ];
  return {
    id: task.id,
    title: task.title,
    preview: task.body.split("\n")[0]?.slice(0, 120) ?? "",
    module: MODULE_OF[task.targetType],
    dueOn: task.dueOn,
    state: task.status === "done" ? "done" : "open",
    details,
  };
}

interface FeeSummary {
  charged: number;
  collected: number;
}
interface AttendanceOverview {
  rows: { students: number; marked: number }[];
}

export function measuresOf(
  fees: FeeSummary | null,
  attendance: AttendanceOverview | null,
): Pick<TodayData, "collected" | "registers"> {
  return {
    collected: fees && fees.charged > 0 ? { value: fees.collected, of: fees.charged } : null,
    registers: attendance
      ? {
          value: attendance.rows.filter((row) => row.students > 0 && row.marked >= row.students)
            .length,
          of: attendance.rows.filter((row) => row.students > 0).length,
        }
      : null,
  };
}
