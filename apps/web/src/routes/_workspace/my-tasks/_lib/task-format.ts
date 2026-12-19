import type { RecordRef } from "@/routes/_components/records/activity/data/activity-api";

/** One open task of the signed-in person's, with the record it was made on. */
export interface MyTask {
  id: string;
  title: string;
  body: string;
  status: "todo" | "in-progress" | "done";
  dueOn: string | null;
  overdue: boolean;
  targetType: "student" | "staff" | "applicant";
  targetId: string;
  recordName: string;
  canEdit: boolean;
}

/** The address a record opens at, and what the API calls its kind in one. */
export const TARGETS: Record<
  MyTask["targetType"],
  { segment: RecordRef["segment"]; href: (id: string) => string }
> = {
  student: { segment: "students", href: (id) => `/students/${id}` },
  staff: { segment: "staff", href: (id) => `/staff/${id}` },
  applicant: { segment: "applicants", href: (id) => `/admissions/${id}` },
};

export type TaskBucket = "overdue" | "today" | "comingUp" | "noDate";

export const BUCKETS: readonly { id: TaskBucket; title: string }[] = [
  { id: "overdue", title: "Overdue" },
  { id: "today", title: "Today" },
  { id: "comingUp", title: "Coming up" },
  { id: "noDate", title: "No due date" },
];

/** Where each open task sits against the institution's day; late work keeps the order it came in. */
export function groupTasks(tasks: readonly MyTask[], today: string): Record<TaskBucket, MyTask[]> {
  const groups: Record<TaskBucket, MyTask[]> = {
    overdue: [],
    today: [],
    comingUp: [],
    noDate: [],
  };
  for (const task of tasks) {
    if (task.dueOn === null) groups.noDate.push(task);
    else if (task.overdue) groups.overdue.push(task);
    else if (task.dueOn === today) groups.today.push(task);
    else groups.comingUp.push(task);
  }
  return groups;
}

/**
 * What needs the person today (spec 11.5 "Needs me"): late work first, then what falls due today,
 * the first few of them, and how many more there are.
 */
export function needsMeToday(
  tasks: readonly MyTask[],
  today: string,
  limit: number,
): { shown: MyTask[]; more: number } {
  const groups = groupTasks(tasks, today);
  const all = groups.overdue.concat(groups.today);
  return { shown: all.slice(0, limit), more: Math.max(0, all.length - limit) };
}
