import { readFromApi as read } from "@/lib/api/read";

interface Teacher {
  id: string;
  name: string;
  image: string | null;
}

export interface Section {
  id: string;
  name: string;
  studentCount: number;
  /** How many students it can hold; null when it has no limit. Admissions will not offer past it. */
  capacity: number | null;
  classTeacher: Teacher | null;
}

export interface SchoolClass {
  id: string;
  name: string;
  /** One of `STAGES`, or null when the class is not placed in a stage. */
  stage: string | null;
  position: number;
  studentCount: number;
  /** Lines of the fee structure that apply to the class; they are removed with it. */
  feeCount: number;
  sections: Section[];
}

export const loadClasses = () =>
  read<SchoolClass[]>("/v1/classes", (p) => (p.classes as SchoolClass[]) ?? [], []);
