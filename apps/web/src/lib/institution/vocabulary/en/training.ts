import type { Rule } from "../types.js";
import { noun } from "./base.js";
import { BRITAIN, OCEANIA, SOUTH_ASIA, US_SPELLING } from "./countries.js";

const TRAINING = ["training"] as const;
const OTHER = ["other"] as const;

/** Modules that a place without terms and hostels names in its own way. */
const SESSION_BASED_MODULES = {
  homework: "Assignments",
  conduct: "Conduct",
  financialAid: "Financial aid",
  residence: "Residence",
  meals: "Meals",
  campuses: "Locations",
  academicYears: "Years & sessions",
};

/** Training providers, by kind, and the catch-all for any other place that teaches. */
export const TRAINING_RULES: readonly Rule[] = [
  {
    id: "training",
    when: { type: TRAINING },
    set: {
      idNumber: "Enrolment no.",
      joined: "Enrolled on",
      joinDate: "Enrolment date",
      period: noun("Session"),
      parent: noun("Contact"),
      institution: noun("Institute"),
      head: noun("Director"),
      person: noun("Learner"),
      group: noun("Course"),
      section: noun("Class", "Classes"),
      staff: noun("Instructor"),
      subject: noun("Module"),
      lead: noun("Course coordinator"),
      exam: noun("Assessment"),
      academicYear: noun("Year"),
      reportCard: noun("Progress report"),
      admissions: "Enrolments",
      hasStages: false,
      groupExample: "like an exam preparation course or a 12-week course",
      sectionExample: "Morning, Evening, Weekend",
      groupSample: "Exam preparation",
      typicalAge: 26,
      feeExample: "Course fee – Instalment 1",
      subjectExample: "Physics, Chemistry, Mathematics",
      eventExample: "Orientation, Demo day, Graduation",
      examExample: "Module test, Final assessment",
      modules: {
        ...SESSION_BASED_MODULES,
        timetable: "Sessions",
        curriculum: "Course plans",
      },
    },
  },
  {
    // Coaching and tuition in South Asia: batches, each with a coordinator.
    id: "training.south-asia",
    when: { type: TRAINING, country: SOUTH_ASIA },
    set: { section: noun("Batch", "Batches"), lead: noun("Batch coordinator") },
  },
  {
    id: "training.skills.south-asia",
    when: { type: TRAINING, kind: ["skills"], country: SOUTH_ASIA },
    set: {
      section: noun("Batch", "Batches"),
      lead: noun("Batch coordinator"),
      sectionExample: "Morning batch, Weekend batch",
    },
  },
  {
    id: "training.britain",
    when: { type: TRAINING, country: [...BRITAIN, "IE"] },
    set: { staff: noun("Tutor"), lead: noun("Course tutor") },
  },
  {
    // Australian and New Zealand registered training: trainers, units of competency.
    id: "training.oceania",
    when: { type: TRAINING, kind: ["skills"], country: OCEANIA },
    set: {
      person: noun("Student"),
      subject: noun("Unit"),
      groupSample: "Certificate III in Individual Support",
      groupExample: "like a Certificate III or a Diploma",
      subjectExample: "CHCCCS031, HLTWHS002, CHCDIV001",
    },
  },
  {
    id: "training.coaching",
    when: { type: TRAINING, kind: ["coaching"] },
    set: {
      person: noun("Student"),
      parent: noun("Parent"),
      institution: noun("Centre"),
      staff: noun("Teacher"),
      subject: noun("Subject"),
      exam: noun("Test"),
      admissions: "Admissions",
      groupSample: "Exam preparation",
      typicalAge: 17,
      examExample: "Weekly test, Mock test 1",
      eventExample: "Orientation, Results day, Parents' meeting",
    },
  },
  {
    id: "training.coaching.india",
    when: { type: TRAINING, kind: ["coaching"], country: ["IN"] },
    set: { groupSample: "JEE preparation" },
  },
  {
    id: "training.coaching.tuition",
    when: {
      type: TRAINING,
      kind: ["coaching"],
      country: ["SG", "MY", "HK", "AU", "NZ", "GB", "IE"],
    },
    set: {
      institution: noun("Tuition centre"),
      staff: noun("Tutor"),
      groupSample: "Secondary 3 Mathematics",
      examExample: "Topical test, Mock exam",
    },
  },
  {
    id: "training.coaching.america",
    when: { type: TRAINING, kind: ["coaching"], country: US_SPELLING },
    set: { groupSample: "SAT preparation", institution: noun("Center"), staff: noun("Tutor") },
  },
  {
    id: "training.skills",
    when: { type: TRAINING, kind: ["skills"] },
    set: {
      staff: noun("Trainer"),
      guardian: noun("Emergency contact"),
      section: noun("Cohort"),
      lead: noun("Cohort lead"),
      sectionExample: "Cohort 1, Cohort 2",
      groupSample: "Web development",
      typicalAge: 28,
      feeExample: "Course fee – Deposit",
      subjectExample: "JavaScript, SQL, Career skills",
    },
  },
  {
    id: "training.language",
    when: { type: TRAINING, kind: ["language"] },
    set: {
      groupSample: "English – Level 2",
      typicalAge: 24,
      subjectExample: "Speaking, Grammar, Writing",
    },
  },
  {
    id: "training.arts",
    when: { type: TRAINING, kind: ["arts-academy"] },
    set: {
      parent: noun("Parent"),
      groupSample: "Classical dance",
      typicalAge: 14,
      subjectExample: "Technique, Theory, Performance",
      eventExample: "Recital, Workshop, Annual show",
    },
  },
  {
    id: "training.sports",
    when: { type: TRAINING, kind: ["sports-academy"] },
    set: {
      parent: noun("Parent"),
      staff: noun("Coach", "Coaches"),
      subject: noun("Skill"),
      groupSample: "Football",
      typicalAge: 13,
      subjectExample: "Fitness, Technique, Match play",
      eventExample: "Trials, Tournament, Awards night",
    },
  },
  {
    id: "training.america",
    when: { type: TRAINING, country: US_SPELLING },
    set: {
      idNumber: "Enrollment no.",
      joinDate: "Enrollment date",
      admissions: "Enrollments",
    },
  },
  {
    id: "other",
    when: { type: OTHER },
    set: {
      idNumber: "ID",
      joined: "Joined on",
      joinDate: "Joining date",
      period: noun("Session"),
      parent: noun("Family member"),
      institution: noun("Centre"),
      head: noun("Director"),
      person: noun("Learner"),
      group: noun("Group"),
      section: noun("Section"),
      staff: noun("Instructor"),
      lead: noun("Lead"),
      exam: noun("Assessment"),
      academicYear: noun("Year"),
      reportCard: noun("Progress report"),
      // Where people only ask, the asking is the enquiry; joining is the enrolment.
      admissions: "Enrolments",
      leads: "Enquiries",
      hasStages: false,
      sectionExample: "Weekdays, Weekends",
      groupSample: "Beginners",
      typicalAge: 25,
      feeExample: "Course fee",
      subjectExample: "English, Computing, Art",
      eventExample: "Open house, Workshop, Showcase",
      examExample: "Check-in 1, Final review",
      modules: {
        ...SESSION_BASED_MODULES,
        curriculum: "Learning plans",
        internships: "Projects",
        events: "Events",
      },
    },
  },
  {
    id: "other.america",
    when: { type: OTHER, country: US_SPELLING },
    set: { institution: noun("Center") },
  },
];
