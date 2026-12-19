import type { Rule } from "../types.js";
import { noun } from "./base.js";
import {
  BRITISH_HIGHER,
  COURSE_AND_UNIT,
  NORTH_AMERICA,
  SAYS_GRADE,
  SAYS_MARKSHEET,
  SAYS_MATRIC,
  SAYS_MODULE,
  SAYS_YEAR,
  SOUTH_ASIA,
  UNIVERSITY_PRESIDENT,
  US_SPELLING,
} from "./countries.js";

const COLLEGE = ["college"] as const;
const UNIVERSITY = ["university"] as const;
const HIGHER = ["college", "university"] as const;

/** What colleges and universities share: grown-ups enrolled on programmes, taught courses. */
const HIGHER_COMMON = {
  joined: "Enrolled on",
  joinDate: "Enrolment date",
  person: noun("Student"),
  group: noun("Programme"),
  section: noun("Section"),
  subject: noun("Course"),
  staff: noun("Lecturer"),
  hasStages: false,
  sectionExample: "Year 1, Year 2, Year 3",
  term: noun("Semester"),
  examExample: "Mid-semester, End-semester",
  modules: { curriculum: "Syllabus", homework: "Assignments" },
};

const higher = (id: string, when: Rule["when"], set: Rule["set"]): Rule => ({ id, when, set });

/**
 * Colleges and universities. The words differ by tradition more than by country: a Commonwealth
 * university has a vice-chancellor and lecturers, an American one a president and professors; a
 * British student takes modules, an Australian one units, a New Zealand one papers. Each row says
 * one such custom; the countries that share it are named in `countries.ts`.
 */
export const HIGHER_RULES: readonly Rule[] = [
  higher(
    "college",
    { type: COLLEGE },
    {
      ...HIGHER_COMMON,
      idNumber: "Roll no.",
      period: noun("Lecture"),
      institution: noun("College"),
      lead: noun("Class coordinator"),
      reportCard: noun("Progress report"),
      groupSample: "B.Com",
      groupExample: "like B.Com or B.Tech",
      typicalAge: 19,
      feeExample: "Tuition – Semester 1",
      subjectExample: "Financial Accounting, Data Structures",
      eventExample: "Freshers' day, Annual fest, Convocation",
      modules: { ...HIGHER_COMMON.modules, conduct: "Discipline" },
    },
  ),
  higher(
    "college.polytechnic",
    { type: COLLEGE, kind: ["polytechnic"] },
    {
      groupSample: "Diploma in Civil Engineering",
      groupExample: "like a Diploma in Mechanical Engineering",
    },
  ),
  higher(
    "college.community",
    { type: COLLEGE, kind: ["community-college"] },
    {
      groupSample: "Associate of Arts",
      groupExample: "like an associate degree or a certificate",
    },
  ),
  // The last two school years: classes and sections, taught by lecturers.
  higher(
    "college.junior",
    { type: COLLEGE, kind: ["junior-college"] },
    {
      group: noun("Class", "Classes"),
      subject: noun("Subject"),
      reportCard: noun("Report card"),
      hasStages: true,
      groupExample: "",
      sectionExample: "Arts, Science, Commerce",
      groupSample: "Class 11",
      typicalAge: 16,
      subjectExample: "English, Economics, Political Science",
      term: noun("Term"),
      examExample: "Unit test 1, Term 1, Final",
    },
  ),
  higher(
    "college.junior.grade-countries",
    { type: COLLEGE, kind: ["junior-college"], country: SAYS_GRADE },
    {
      group: noun("Grade"),
      groupSample: "Grade 11",
    },
  ),
  higher(
    "college.junior.year-countries",
    { type: COLLEGE, kind: ["junior-college"], country: SAYS_YEAR },
    {
      group: noun("Year"),
      groupSample: "Year 12",
    },
  ),
  // A sixth-form college in Britain: students in year 12 and 13, a personal tutor, subjects.
  higher(
    "college.junior.britain",
    { type: COLLEGE, kind: ["junior-college"], country: ["GB"] },
    {
      lead: noun("Personal tutor"),
      staff: noun("Teacher"),
      sectionExample: "12A, 12B, 13A",
    },
  ),
  higher(
    "college.junior.singapore",
    { type: COLLEGE, kind: ["junior-college"], country: ["SG"] },
    {
      group: noun("Level"),
      section: noun("Class", "Classes"),
      lead: noun("Civics tutor"),
      staff: noun("Tutor"),
      groupSample: "JC1",
      sectionExample: "24S01, 24A01",
    },
  ),
  higher(
    "college.junior.america",
    { type: COLLEGE, kind: ["junior-college"], country: NORTH_AMERICA },
    {
      guardian: noun("Guardian"),
      head: noun("Principal"),
      staff: noun("Teacher"),
    },
  ),
  higher(
    "college.further-education",
    { type: COLLEGE, kind: ["community-college"], country: BRITISH_HIGHER },
    {
      group: noun("Course"),
      subject: noun("Unit"),
      lead: noun("Personal tutor"),
      staff: noun("Lecturer"),
      groupSample: "Level 3 Diploma in Business",
      groupExample: "like a Level 3 Diploma or an access course",
      term: noun("Term"),
    },
  ),
  higher(
    "college.nigeria.polytechnic",
    { type: COLLEGE, kind: ["polytechnic"], country: ["NG", "GH"] },
    {
      head: noun("Rector"),
      idNumber: "Matric no.",
      groupSample: "ND Computer Science",
      groupExample: "like an ND or HND",
    },
  ),
  higher(
    "college.india.polytechnic",
    { type: COLLEGE, kind: ["polytechnic"], country: ["IN"] },
    {
      groupExample: "like a Diploma in Mechanical Engineering or an ITI trade",
    },
  ),
  higher(
    "college.america",
    { type: COLLEGE, country: NORTH_AMERICA },
    {
      head: noun("President"),
      guardian: noun("Emergency contact"),
      staff: noun("Instructor"),
      lead: noun("Academic advisor"),
      idNumber: "Student ID",
      reportCard: noun("Grade report"),
      eventExample: "Orientation, Spring break, Commencement",
    },
  ),

  higher(
    "university",
    { type: UNIVERSITY },
    {
      ...HIGHER_COMMON,
      idNumber: "Student ID",
      period: noun("Lecture"),
      // Grown-ups: the person to call in an emergency, and the family who may look in, are not "parents".
      parent: noun("Family contact"),
      guardian: noun("Emergency contact"),
      institution: noun("University"),
      head: noun("Vice-chancellor"),
      lead: noun("Academic advisor"),
      reportCard: noun("Grade report"),
      groupSample: "B.Sc. Physics",
      groupExample: "like B.Sc. Physics or MBA",
      typicalAge: 20,
      feeExample: "Tuition – Semester 1",
      subjectExample: "Algorithms, Databases, Statistics",
      eventExample: "Orientation week, Convocation, Open day",
      modules: {
        ...HIGHER_COMMON.modules,
        conduct: "Conduct",
        learningSupport: "Accessibility support",
      },
    },
  ),
  higher(
    "university.president",
    { type: UNIVERSITY, country: UNIVERSITY_PRESIDENT },
    {
      head: noun("President"),
    },
  ),
  higher(
    "university.south-asia",
    { type: UNIVERSITY, country: SOUTH_ASIA },
    {
      idNumber: "Enrolment no.",
      lead: noun("Mentor"),
      eventExample: "Orientation, Annual fest, Convocation",
    },
  ),
  higher(
    "higher.marksheet",
    { type: HIGHER, country: SAYS_MARKSHEET },
    {
      reportCard: noun("Marksheet"),
    },
  ),
  higher(
    "higher.british",
    { type: HIGHER, country: BRITISH_HIGHER },
    {
      reportCard: noun("Transcript"),
      lead: noun("Personal tutor"),
      groupSample: "BSc Physics",
      groupExample: "like BSc Physics or MA History",
      eventExample: "Freshers' week, Reading week, Graduation",
    },
  ),
  higher(
    "university.britain",
    { type: UNIVERSITY, country: ["GB"] },
    {
      feeExample: "Tuition – Autumn term",
      term: noun("Term"),
    },
  ),
  higher("higher.modules", { type: HIGHER, country: SAYS_MODULE }, { subject: noun("Module") }),
  higher(
    "higher.units",
    { type: HIGHER, country: COURSE_AND_UNIT },
    {
      group: noun("Course"),
      subject: noun("Unit"),
      groupExample: "like a Bachelor of Science or a Diploma of Nursing",
    },
  ),
  higher(
    "university.new-zealand",
    { type: UNIVERSITY, country: ["NZ"] },
    { subject: noun("Paper") },
  ),
  higher("higher.matric", { type: HIGHER, country: SAYS_MATRIC }, { idNumber: "Matric no." }),
  higher(
    "higher.nigeria",
    { type: HIGHER, country: ["NG"] },
    {
      lead: noun("Course adviser"),
      reportCard: noun("Statement of result"),
      eventExample: "Matriculation, Convocation, Departmental week",
    },
  ),
  higher(
    "higher.ghana",
    { type: HIGHER, country: ["GH"] },
    {
      idNumber: "Index no.",
      eventExample: "Matriculation, Congregation, SRC week",
    },
  ),
  higher(
    "higher.kenya",
    { type: HIGHER, country: ["KE", "UG", "TZ"] },
    {
      idNumber: "Registration no.",
      eventExample: "Orientation week, Graduation, Cultural week",
    },
  ),
  higher(
    "higher.south-africa",
    { type: HIGHER, country: ["ZA"] },
    {
      idNumber: "Student number",
      eventExample: "Orientation week, Graduation, Heritage Day",
    },
  ),
  higher(
    "higher.philippines",
    { type: HIGHER, country: ["PH"] },
    {
      idNumber: "Student number",
      lead: noun("Class adviser"),
      staff: noun("Professor"),
      reportCard: noun("Grade report"),
      groupSample: "BS Nursing",
      groupExample: "like BS Nursing or AB Communication",
      eventExample: "Foundation week, Intramurals, Commencement",
    },
  ),
  higher(
    "university.america",
    { type: UNIVERSITY, country: NORTH_AMERICA },
    {
      staff: noun("Professor"),
      groupSample: "B.S. Biology",
      groupExample: "like a B.S. in Biology or an MBA",
      eventExample: "Orientation, Homecoming, Commencement",
    },
  ),
  higher(
    "higher.american-spelling",
    { type: HIGHER, country: US_SPELLING },
    {
      group: noun("Program"),
      joinDate: "Enrollment date",
    },
  ),
  higher("higher.canada", { type: HIGHER, country: ["CA"] }, { group: noun("Program") }),
];
