import type { GuardianRelation, StudentSummary, YearOutcome } from "@/lib/directory/students";

export interface Guardian {
  id: string;
  name: string;
  relation: GuardianRelation;
  phone: string;
  email: string;
  isPrimary: boolean;
}

/** One year of a student's time at the institution: where they were, and what became of them. */
export interface StudentYear {
  yearId: string;
  yearName: string;
  className: string;
  sectionName: string;
  outcome: YearOutcome;
  /** Where they went, for those who moved up or stayed on. */
  movedTo: string;
}

/** A student with everything the panel shows. */
export interface Student extends StudentSummary {
  admissionDate: string | null;
  address: string;
  guardians: Guardian[];
  /** Earlier years, newest first. */
  history: StudentYear[];
}

/** The row of a list that stands for a student, from the whole record. */
export function summaryOf(student: Student): StudentSummary {
  const lead = student.guardians.find((item) => item.isPrimary) ?? student.guardians[0];
  return {
    id: student.id,
    admissionNumber: student.admissionNumber,
    firstName: student.firstName,
    lastName: student.lastName,
    gender: student.gender,
    dateOfBirth: student.dateOfBirth,
    classId: student.classId,
    className: student.className,
    sectionId: student.sectionId,
    sectionName: student.sectionName,
    status: student.status,
    guardianName: lead?.name ?? null,
    guardianPhone: lead?.phone || null,
  };
}
