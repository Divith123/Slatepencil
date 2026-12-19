import type { Terms } from "../types.js";
import { STAGES } from "./stages.js";

const noun = (one: string, many = `${one}s`) => ({ one, many });

/**
 * The words of a school, the commonest institution, in plain international English. Every
 * institution starts from these; the rules change what differs. A word missing from a rule is
 * this one, so this list is complete by construction.
 */
export const BASE: Omit<Terms, "type" | "kind"> = {
  person: noun("Student"),
  group: noun("Class", "Classes"),
  section: noun("Section"),
  guardian: noun("Guardian"),
  staff: noun("Teacher"),
  subject: noun("Subject"),
  lead: noun("Class teacher"),
  notice: noun("Notice"),
  period: noun("Period"),
  parent: noun("Parent"),
  institution: noun("School"),
  head: noun("Principal"),
  exam: noun("Exam"),
  academicYear: noun("Academic year"),
  term: noun("Term"),
  reportCard: noun("Report card"),

  idNumber: "Admission no.",
  joined: "Admitted on",
  joinDate: "Admission date",
  admissions: "Admissions",
  leads: "Admission leads",

  hasStages: true,
  schoolStages: STAGES.india,

  groupExample: "",
  sectionExample: "A, B, C",
  groupSample: "Class 5",
  typicalAge: 10,
  feeExample: "Tuition – Term 1",
  subjectExample: "Mathematics, English, Science",
  eventExample: "Sports day, Open day, Parents' evening",
  examExample: "Term 1, Unit test 2, Final",

  modules: {
    timetable: "Timetable",
    curriculum: "Curriculum",
    homework: "Homework",
    conduct: "Behaviour",
    learningSupport: "Learning support",
    financialAid: "Scholarships",
    internships: "Internships",
    events: "Events & clubs",
    residence: "Hostel",
    meals: "Canteen",
    campuses: "Campuses",
    academicYears: "Academic years",
  },
};

export { noun };
