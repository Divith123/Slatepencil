import { apiArea } from "@/lib/api/client";
import type { ImportReport } from "@/routes/_components/import/spreadsheet-import-panel";
import type { Guardian, Student } from "./types";

const FALLBACK = "Something went wrong. Try again.";

const send = apiArea("/v1/students", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);

async function readStudent(response: Response): Promise<Student> {
  return ((await response.json()) as { student: Student }).student;
}

export async function fetchStudent(id: string): Promise<Student> {
  return readStudent(await send(`/${encodeURIComponent(id)}`));
}

export interface StudentInput {
  firstName?: string;
  lastName?: string;
  admissionNumber?: string;
  gender?: string | null;
  dateOfBirth?: string | null;
  admissionDate?: string | null;
  address?: string;
  classId?: string | null;
  sectionId?: string | null;
}

export async function createStudent(input: StudentInput): Promise<Student> {
  return readStudent(await send("", { method: "POST", body: json(input) }));
}

export async function updateStudent(id: string, changes: StudentInput): Promise<Student> {
  return readStudent(
    await send(`/${encodeURIComponent(id)}`, { method: "PATCH", body: json(changes) }),
  );
}

export async function deleteStudents(ids: string[]): Promise<void> {
  await send("/delete", { method: "POST", body: json({ ids }) });
}

export type GuardianInput = Partial<Omit<Guardian, "id" | "isPrimary">> & { isPrimary?: boolean };

export async function addGuardian(studentId: string, input: GuardianInput): Promise<Student> {
  return readStudent(
    await send(`/${encodeURIComponent(studentId)}/guardians`, {
      method: "POST",
      body: json(input),
    }),
  );
}

export async function updateGuardian(guardianId: string, changes: GuardianInput): Promise<Student> {
  return readStudent(
    await send(`/guardians/${encodeURIComponent(guardianId)}`, {
      method: "PATCH",
      body: json(changes),
    }),
  );
}

export async function removeGuardian(guardianId: string): Promise<Student> {
  return readStudent(
    await send(`/guardians/${encodeURIComponent(guardianId)}`, { method: "DELETE" }),
  );
}

export async function importStudents(
  rows: Record<string, string | number>[],
  options: { createMissingClasses: boolean; dryRun: boolean; repeat: boolean },
): Promise<ImportReport> {
  const response = await send("/import", { method: "POST", body: json({ rows, ...options }) });
  return (await response.json()) as ImportReport;
}
