export type YearStatus = "upcoming" | "current" | "completed" | "archived";

export type TermStatus = "upcoming" | "active" | "completed";

export interface Term {
  id: string;
  name: string;
  type: string;
  sequence: number;
  /** `YYYY-MM-DD`. */
  startDate: string;
  endDate: string;
  status: TermStatus;
}

export interface AcademicYear {
  id: string;
  name: string;
  startDate: string;
  endDate: string;
  status: YearStatus;
  closedAt: string | null;
  reopenedAt: string | null;
  counts: { periods: number; events: number };
}

interface YearActivity {
  id: string;
  action: "created" | "made_current" | "closed" | "reopened" | "archived" | "restored";
  reason: string;
  actorName: string;
  createdAt: string;
}

export interface YearDetail extends AcademicYear {
  periods: Term[];
  activity: YearActivity[];
}

interface ClosureItem {
  id: string;
  label: string;
  detail: string;
  severity: "blocker" | "warning";
  ok: boolean;
}

export interface ClosureReport {
  items: ClosureItem[];
  canClose: boolean;
  status: YearStatus;
  reopened: boolean;
}

/** A name and dates, to offer when adding a year. */
export interface YearSuggestion {
  name: string;
  startDate: string;
  endDate: string;
}

export interface YearInput {
  name?: string;
  startDate?: string;
  endDate?: string;
}

export interface TermInput {
  name?: string;
  startDate?: string;
  endDate?: string;
  status?: TermStatus;
}

/** A closed year is read-only until it is reopened. */
export const isLocked = (year: Pick<AcademicYear, "closedAt" | "reopenedAt">): boolean =>
  year.closedAt !== null && year.reopenedAt === null;

/** Where a group of students goes when a year is started. */
export type Destination =
  | { kind: "move"; classId: string; sectionId: string | null }
  | { kind: "repeat" }
  | { kind: "graduate" };

interface Unit {
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string;
  students: number;
}

export interface SetupUnit extends Unit {
  destination: Destination;
}

export interface RolloverSetup {
  institutionType: string;
  current: { id: string; name: string; startDate: string; endDate: string } | null;
  upcoming: { id: string; name: string; startDate: string; endDate: string }[];
  units: SetupUnit[];
  classes: {
    id: string;
    name: string;
    sections: { id: string; name: string; capacity: number | null }[];
  }[];
}

type Outcome = "promoted" | "repeated" | "graduated" | "left";

export interface RolloverPreview {
  from: { id: string; name: string };
  to: { id: string; name: string };
  units: (Unit & { label: string; goesTo: string; counts: Record<Outcome, number> })[];
  totals: Record<Outcome, number> & { students: number };
  warnings: string[];
  problems: string[];
}

export interface RolloverPlan {
  toYearId: string;
  moves: { classId: string; sectionId: string | null; to: Destination }[];
  exceptions: { studentId: string; action: "repeat" | "leave" }[];
}
