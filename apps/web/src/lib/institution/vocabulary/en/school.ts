import type { Rule } from "../types.js";
import { noun } from "./base.js";
import {
  BRITAIN,
  EAST_AFRICA,
  GULF,
  NORTH_AMERICA,
  PRIMARY_HEAD_TEACHER,
  PRIMARY_PUPILS,
  SAYS_LEVEL,
  SCHOOL_SEMESTERS,
  SOUTH_ASIA,
  US_SPELLING,
  WEST_AFRICA,
} from "./countries.js";

const SCHOOL = ["school"] as const;
const school = (id: string, country: readonly string[], set: Rule["set"]): Rule => ({
  id: `school.${id}`,
  when: { type: SCHOOL, country },
  set,
});

/**
 * Schools, country by country. The base words are those of a school in India; each row says what a
 * country's schools call things, from its education ministry where it publishes them: the year a
 * child is in, its divisions, the head, the teacher who looks after a group, how the year is split
 * and what a child's number and report are called.
 */
export const SCHOOL_RULES: readonly Rule[] = [
  school("south-asia", SOUTH_ASIA, { eventExample: "Sports day, Diwali, Parents' evening" }),
  school("pakistan", ["PK"], {
    eventExample: "Sports day, Eid holidays, Parent-teacher meeting",
  }),
  school("bangladesh", ["BD"], {
    head: noun("Head teacher"),
    eventExample: "Sports day, Pohela Boishakh, Parents' meeting",
  }),
  school("nepal", ["NP"], {
    group: noun("Grade"),
    groupSample: "Grade 5",
    eventExample: "Sports week, Dashain holidays, Parents' day",
  }),
  school("sri-lanka", ["LK"], {
    group: noun("Grade"),
    section: noun("Class", "Classes"),
    groupSample: "Grade 5",
    sectionExample: "A, B, C",
    eventExample: "Sports meet, Vesak, Parents' day",
  }),

  // The United States: grades and homerooms, two semesters, report cards and a student ID.
  school("united-states", ["US"], {
    group: noun("Grade"),
    groupSample: "Grade 5",
    lead: noun("Homeroom teacher"),
    term: noun("Semester"),
    idNumber: "Student ID",
    joined: "Enrolled on",
    joinDate: "Enrollment date",
    eventExample: "Field day, Thanksgiving break, Parent-teacher conference",
    examExample: "Quarter 1 test, Midterm, Final",
  }),
  school("canada", ["CA"], {
    group: noun("Grade"),
    groupSample: "Grade 5",
    lead: noun("Homeroom teacher"),
    idNumber: "Student number",
    joined: "Enrolled on",
    joinDate: "Enrolment date",
    reportCard: noun("Report card"),
    eventExample: "Terry Fox Run, March break, Parent-teacher interviews",
    examExample: "Unit test, Midterm, Final exam",
  }),
  {
    id: "school.american-spelling",
    when: { type: SCHOOL, country: US_SPELLING },
    set: { modules: { conduct: "Behavior" } },
  },

  // Britain: pupils in years and forms, a headteacher, form tutors, three terms, lessons.
  school("britain", BRITAIN, {
    person: noun("Pupil"),
    group: noun("Year"),
    section: noun("Form"),
    lead: noun("Form tutor"),
    head: noun("Headteacher"),
    period: noun("Lesson"),
    reportCard: noun("School report"),
    groupSample: "Year 5",
    sectionExample: "5R, 5S, 5T",
    eventExample: "Sports day, Half term, Parents' evening",
    examExample: "Autumn assessment, Mocks, End-of-year exams",
  }),
  school("ireland", ["IE"], {
    person: noun("Pupil"),
    period: noun("Lesson"),
    reportCard: noun("School report"),
    groupSample: "4th Class",
    eventExample: "Sports day, Midterm break, Parent-teacher meeting",
    examExample: "Christmas tests, Mocks, Summer exams",
  }),
  school("australia", ["AU"], {
    group: noun("Year"),
    section: noun("Class", "Classes"),
    groupSample: "Year 5",
    sectionExample: "5A, 5B, 5C",
    idNumber: "Student ID",
    joined: "Enrolled on",
    joinDate: "Enrolment date",
    period: noun("Lesson"),
    reportCard: noun("Report"),
    admissions: "Enrolments",
    eventExample: "Swimming carnival, Book Week, Parent-teacher interviews",
    examExample: "Term 1 assessment, NAPLAN practice, Semester exam",
  }),
  school("new-zealand", ["NZ"], {
    group: noun("Year"),
    section: noun("Class", "Classes"),
    lead: noun("Form teacher"),
    groupSample: "Year 5",
    sectionExample: "Room 5, Room 6",
    idNumber: "Student ID",
    joined: "Enrolled on",
    joinDate: "Enrolment date",
    period: noun("Lesson"),
    reportCard: noun("Report"),
    admissions: "Enrolments",
    eventExample: "Athletics day, Matariki, Parent-teacher interviews",
    examExample: "Term 1 assessment, Mock exams, End-of-year exams",
  }),

  // Southern, eastern and western Africa.
  school("south-africa", ["ZA"], {
    person: noun("Learner"),
    group: noun("Grade"),
    section: noun("Class", "Classes"),
    groupSample: "Grade 5",
    sectionExample: "5A, 5B, 5C",
    eventExample: "Sports day, Heritage Day, Parents' evening",
    examExample: "Term 1 test, June exams, Final exams",
  }),
  school("east-africa", EAST_AFRICA, {
    section: noun("Stream"),
    head: noun("Head teacher"),
    period: noun("Lesson"),
    sectionExample: "East, West, North",
    groupSample: "P5",
    eventExample: "Sports day, Visiting day, Parents' meeting",
    examExample: "Beginning of term, Mid-term, End of term",
  }),
  school("kenya", ["KE"], {
    person: noun("Learner"),
    head: noun("Principal"),
    group: noun("Grade"),
    groupSample: "Grade 5",
    reportCard: noun("Report form"),
  }),
  school("tanzania", ["TZ"], { groupSample: "Standard 5" }),
  school("west-africa", WEST_AFRICA, {
    head: noun("Principal"),
    section: noun("Arm"),
    sectionExample: "A, B, C",
    lead: noun("Form teacher"),
    reportCard: noun("Report sheet"),
    groupSample: "Primary 5",
    eventExample: "Inter-house sports, Mid-term break, PTA meeting",
    examExample: "First CA, Second CA, End-of-term exam",
  }),
  school("ghana", ["GH"], {
    section: noun("Stream"),
    head: noun("Headteacher"),
    lead: noun("Class teacher"),
    reportCard: noun("Terminal report"),
    groupSample: "Basic 5",
  }),

  // South-east and east Asia.
  school("singapore-hong-kong", SAYS_LEVEL, {
    group: noun("Level"),
    section: noun("Class", "Classes"),
    sectionExample: "5A, 5B, 5C",
    idNumber: "Student ID",
    joined: "Enrolled on",
    joinDate: "Enrolment date",
  }),
  school("singapore", ["SG"], {
    lead: noun("Form teacher"),
    groupSample: "Primary 5",
    reportCard: noun("Report book"),
    eventExample: "Sports day, Racial Harmony Day, Parent-teacher meeting",
    examExample: "Weighted assessment 1, Mid-year exam, End-of-year exam",
  }),
  school("hong-kong", ["HK"], {
    groupSample: "P5",
    eventExample: "Sports day, Lunar New Year holiday, Parents' day",
    examExample: "First term test, First term exam, Final exam",
  }),
  school("malaysia", ["MY"], {
    group: noun("Year"),
    section: noun("Class", "Classes"),
    groupSample: "Year 5",
    sectionExample: "5 Amanah, 5 Bestari",
    idNumber: "Student ID",
    eventExample: "Sports day, Hari Raya holidays, PIBG meeting",
    examExample: "Mid-year exam, Trial exam, Final exam",
  }),
  // The Philippines (DepEd): learners in grades and sections, a class adviser, four quarters, the LRN.
  school("philippines", ["PH"], {
    person: noun("Learner"),
    group: noun("Grade"),
    lead: noun("Class adviser"),
    term: noun("Quarter"),
    idNumber: "LRN",
    joined: "Enrolled on",
    joinDate: "Enrollment date",
    reportCard: noun("Report card"),
    groupSample: "Grade 5",
    sectionExample: "Sampaguita, Rizal",
    eventExample: "Foundation day, Brigada Eskwela, Parent-teacher conference",
    examExample: "First quarter exam, Second quarter exam, Final exam",
  }),

  // The Gulf, Egypt and Jordan.
  school("middle-east", [...GULF, "EG", "JO"], {
    group: noun("Grade"),
    groupSample: "Grade 5",
    idNumber: "Student ID",
    eventExample: "Sports day, National Day, Parents' meeting",
    examExample: "Mid-term exam, End-of-term exam, Final exam",
  }),
  school("egypt", ["EG"], { section: noun("Class", "Classes"), groupSample: "Primary 5" }),
  school("semesters", SCHOOL_SEMESTERS, {
    term: noun("Semester"),
    feeExample: "Tuition – Semester 1",
  }),

  // The Caribbean.
  school("caribbean", ["JM", "TT", "BB", "BS", "GY", "BZ"], {
    group: noun("Grade"),
    lead: noun("Form teacher"),
    groupSample: "Grade 5",
    eventExample: "Sports day, Mid-term break, PTA meeting",
  }),
  {
    id: "school.north-america.events",
    when: { type: SCHOOL, country: NORTH_AMERICA, kind: ["preschool"] },
    set: { eventExample: "Picture day, Fall festival, Parent-teacher conference" },
  },

  {
    // An English primary school divides a year into classes; forms are a secondary school's.
    id: "school.britain.primary",
    when: { type: SCHOOL, kind: ["primary"], country: BRITAIN },
    set: {
      section: noun("Class", "Classes"),
      lead: noun("Class teacher"),
      sectionExample: "Oak, Ash, Willow",
    },
  },
  {
    id: "school.primary.head-teacher",
    when: { type: SCHOOL, kind: ["primary"], country: PRIMARY_HEAD_TEACHER },
    set: { head: noun("Head teacher") },
  },
  {
    id: "school.primary.pupils",
    when: { type: SCHOOL, kind: ["primary"], country: PRIMARY_PUPILS },
    set: { person: noun("Pupil") },
  },
  {
    id: "school.ghana.secondary",
    when: { type: SCHOOL, kind: ["secondary"], country: ["GH"] },
    set: { head: noun("Head of school") },
  },
  {
    id: "school.preschool",
    when: { type: SCHOOL, kind: ["preschool"] },
    set: {
      person: noun("Child", "Children"),
      group: noun("Class", "Classes"),
      section: noun("Section"),
      // A small child's day is not cut into periods.
      period: noun("Activity", "Activities"),
      // Small children are not examined; how they are getting on is assessed.
      exam: noun("Assessment"),
      head: noun("Head"),
      reportCard: noun("Progress report"),
      sectionExample: "Room A, Room B",
      groupSample: "Nursery",
      typicalAge: 4,
      feeExample: "Tuition – October",
      subjectExample: "Circle time, Story time, Art and craft",
      eventExample: "Annual day, Picnic, Parents' meeting",
      examExample: "Term 1 review, Year-end review",
    },
  },
  {
    id: "school.preschool.rooms",
    when: { type: SCHOOL, kind: ["preschool"], country: [...BRITAIN, "AU", "NZ"] },
    set: { group: noun("Room"), groupSample: "Toddler room", sectionExample: "" },
  },
];
