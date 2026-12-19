import { describe, expect, it } from "vitest";
import {
  KINDS,
  defaultKind,
  describeInstitution,
  isKindOf,
  kindOr,
  type InstitutionType,
} from "./kinds.js";
import { termsFor } from "./terms.js";
import { counted } from "./vocabulary/phrase.js";

describe("the kinds of institution", () => {
  it("gives every type a usual kind first, and no kind twice", () => {
    const seen = new Set<string>();
    for (const type of Object.keys(KINDS) as InstitutionType[]) {
      expect(KINDS[type].length, type).toBeGreaterThan(0);
      expect(defaultKind(type)).toBe(KINDS[type][0]?.id);
      for (const option of KINDS[type]) {
        expect(seen.has(option.id), option.id).toBe(false);
        seen.add(option.id);
        expect(option.label.length, option.id).toBeGreaterThan(0);
        expect(option.hint.length, option.id).toBeGreaterThan(0);
        expect(option.short.length, option.id).toBeGreaterThan(0);
        expect(option.short.length, option.id).toBeLessThanOrEqual(20);
      }
    }
  });

  it("knows which kind belongs to which type", () => {
    expect(isKindOf("college", "degree-college")).toBe(true);
    expect(isKindOf("school", "degree-college")).toBe(false);
    expect(isKindOf("university", "nonsense")).toBe(false);
  });

  it("falls back to the usual kind when the saved one does not fit", () => {
    expect(kindOr("college", "polytechnic")).toBe("polytechnic");
    expect(kindOr("college", "k12")).toBe("degree-college");
    expect(kindOr("school", undefined)).toBe("k12");
    expect(kindOr("school", "")).toBe("k12");
  });
});

describe("termsFor", () => {
  it("says class, student and section where nothing says otherwise", () => {
    const terms = termsFor({ type: "school", countryCode: "IN" });
    expect(terms.group).toEqual({ one: "Class", many: "Classes" });
    expect(terms.person.many).toBe("Students");
    expect(terms.section.one).toBe("Section");
    expect(terms.guardian.one).toBe("Guardian");
    expect(terms.staff.many).toBe("Teachers");
    expect(terms.notice.many).toBe("Notices");
  });

  it("falls back to that for a missing or unknown answer", () => {
    expect(termsFor({})).toEqual(termsFor({ type: "school" }));
    expect(termsFor({ type: "space academy", countryCode: "ZZ" })).toEqual(
      termsFor({ type: "school" }),
    );
    expect(termsFor({ type: "school", kind: "degree-college", countryCode: "IN" })).toEqual(
      termsFor({ type: "school", countryCode: "IN" }),
    );
  });

  it("follows the country for schools: grade, year or class", () => {
    expect(termsFor({ type: "school", countryCode: "US" }).group.one).toBe("Grade");
    expect(termsFor({ type: "school", countryCode: "us" }).group.many).toBe("Grades");
    expect(termsFor({ type: "school", countryCode: "AE" }).group.one).toBe("Grade");
    expect(termsFor({ type: "school", countryCode: "GB" }).group.one).toBe("Year");
    expect(termsFor({ type: "school", countryCode: "AU" }).group.many).toBe("Years");
    expect(termsFor({ type: "school", countryCode: "PK" }).group.many).toBe("Classes");
    expect(termsFor({ type: "school", countryCode: "BD" }).group.many).toBe("Classes");
  });

  it("names who looks after a section the way the place does", () => {
    expect(termsFor({ type: "school", countryCode: "IN" }).lead.one).toBe("Class teacher");
    expect(termsFor({ type: "school", countryCode: "GB" }).lead.one).toBe("Form tutor");
    expect(termsFor({ type: "school", countryCode: "US" }).lead.one).toBe("Homeroom teacher");
    expect(termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).lead.one).toBe(
      "Class coordinator",
    );
    expect(termsFor({ type: "university", countryCode: "GB" }).lead.one).toBe("Personal tutor");
    expect(termsFor({ type: "university", countryCode: "US" }).lead.one).toBe("Academic advisor");
    expect(termsFor({ type: "training", kind: "coaching", countryCode: "IN" }).lead.many).toBe(
      "Batch coordinators",
    );
  });

  it("calls children in England pupils, and their sections forms", () => {
    const terms = termsFor({ type: "school", countryCode: "GB" });
    expect(terms.person.many).toBe("Pupils");
    expect(terms.section.many).toBe("Forms");
    expect(termsFor({ type: "school", countryCode: "AU" }).person.many).toBe("Students");
  });

  it("says announcements where that is the word", () => {
    expect(termsFor({ type: "school", countryCode: "US" }).notice.many).toBe("Announcements");
    expect(termsFor({ type: "college", countryCode: "CA" }).notice.one).toBe("Announcement");
    expect(termsFor({ type: "school", countryCode: "GB" }).notice.many).toBe("Notices");
  });

  it("calls the children of a pre-school children, in any country", () => {
    for (const country of ["IN", "US", "GB"]) {
      const terms = termsFor({ type: "school", kind: "preschool", countryCode: country });
      expect(terms.person).toEqual({ one: "Child", many: "Children" });
    }
    expect(termsFor({ type: "school", kind: "preschool", countryCode: "US" }).group.many).toBe(
      "Classes",
    );
  });

  it("gives a college programmes and courses, spelt the local way", () => {
    const india = termsFor({ type: "college", kind: "degree-college", countryCode: "IN" });
    expect(india.group).toEqual({ one: "Programme", many: "Programmes" });
    expect(india.subject.many).toBe("Courses");
    expect(india.staff.many).toBe("Lecturers");
    const us = termsFor({ type: "college", kind: "community-college", countryCode: "US" });
    expect(us.group.many).toBe("Programs");
    expect(us.staff.many).toBe("Instructors");
  });

  it("keeps a junior college in the language of school", () => {
    const terms = termsFor({ type: "college", kind: "junior-college", countryCode: "IN" });
    expect(terms.group.many).toBe("Classes");
    expect(terms.subject.many).toBe("Subjects");
    expect(terms.staff.many).toBe("Lecturers");
  });

  it("says modules for a university in Britain and courses elsewhere", () => {
    expect(termsFor({ type: "university", countryCode: "GB" }).subject.many).toBe("Modules");
    expect(termsFor({ type: "university", countryCode: "IN" }).subject.many).toBe("Courses");
    expect(
      termsFor({ type: "university", kind: "affiliating-university", countryCode: "IN" }).group
        .many,
    ).toBe("Programmes");
  });

  it("gives training providers courses and batches", () => {
    const coaching = termsFor({ type: "training", kind: "coaching", countryCode: "IN" });
    expect(coaching.group.many).toBe("Courses");
    expect(coaching.section.many).toBe("Batches");
    expect(coaching.person.many).toBe("Students");
    expect(coaching.staff.many).toBe("Teachers");
    const skills = termsFor({ type: "training", kind: "skills", countryCode: "GB" });
    expect(skills.person.many).toBe("Learners");
    expect(skills.staff.many).toBe("Trainers");
    expect(skills.guardian.one).toBe("Emergency contact");
    expect(termsFor({ type: "training", kind: "language", countryCode: "IN" }).subject.many).toBe(
      "Modules",
    );
  });

  it("offers ready-made stages only where schooling comes in stages", () => {
    expect(termsFor({ type: "school", countryCode: "IN" }).hasStages).toBe(true);
    expect(termsFor({ type: "college", kind: "junior-college", countryCode: "IN" }).hasStages).toBe(
      true,
    );
    expect(termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).hasStages).toBe(
      false,
    );
    expect(termsFor({ type: "university", countryCode: "IN" }).hasStages).toBe(false);
    expect(termsFor({ type: "training", kind: "coaching", countryCode: "IN" }).hasStages).toBe(
      false,
    );
  });

  it("gives an example of a group where the name alone does not say", () => {
    expect(termsFor({ type: "school", countryCode: "IN" }).groupExample).toBe("");
    expect(
      termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).groupExample,
    ).toContain("B.Com");
    expect(
      termsFor({ type: "college", kind: "community-college", countryCode: "US" }).groupExample,
    ).toContain("associate");
  });

  it("has a plural for every noun", () => {
    for (const type of Object.keys(KINDS) as InstitutionType[]) {
      for (const option of KINDS[type]) {
        for (const country of ["IN", "US", "GB", "AE", "AU", ""]) {
          const terms = termsFor({ type, kind: option.id, countryCode: country });
          for (const word of Object.values(terms).filter(
            (value): value is { one: string; many: string } =>
              typeof value === "object" && value !== null && "one" in value,
          )) {
            expect(word.one.length, `${option.id}/${country}`).toBeGreaterThan(0);
            expect(word.many).not.toBe(word.one);
          }
        }
      }
    }
  });
});

const words = (type: string, kind: string, countryCode: string) =>
  termsFor({ type, kind, countryCode });

describe("the words that go with a person's number, their start and the timetable", () => {
  it("numbers people the way the institution does", () => {
    expect(words("school", "k12", "IN").idNumber).toBe("Admission no.");
    expect(words("college", "degree-college", "IN").idNumber).toBe("Roll no.");
    expect(words("university", "university", "GB").idNumber).toBe("Student ID");
    expect(words("training", "skills", "IN").idNumber).toBe("Enrolment no.");
    expect(words("training", "skills", "US").idNumber).toBe("Enrollment no.");
    expect(words("other", "other", "SG").idNumber).toBe("ID");
  });

  it("says when they started in the right words", () => {
    expect(words("school", "k12", "IN").joined).toBe("Admitted on");
    expect(words("college", "degree-college", "IN").joined).toBe("Enrolled on");
    expect(words("other", "other", "SG").joined).toBe("Joined on");
  });

  it("names a slot of the timetable", () => {
    expect(words("school", "k12", "IN").period.one).toBe("Period");
    expect(words("college", "degree-college", "IN").period.many).toBe("Lectures");
    expect(words("university", "university", "GB").period.one).toBe("Lecture");
    expect(words("training", "coaching", "IN").period.one).toBe("Session");
    expect(words("school", "preschool", "US").period.many).toBe("Activities");
  });

  it("does not call a grown-up's contact a guardian at a university", () => {
    expect(words("university", "university", "GB").guardian.one).toBe("Emergency contact");
    expect(words("college", "degree-college", "IN").guardian.one).toBe("Guardian");
    expect(words("school", "k12", "IN").guardian.one).toBe("Guardian");
  });

  it("names the family member who may look in, and the place", () => {
    expect(words("school", "k12", "IN").parent.one).toBe("Parent");
    expect(words("university", "university", "GB").parent.one).toBe("Family contact");
    expect(words("training", "coaching", "IN").parent.one).toBe("Parent");
    expect(words("training", "skills", "US").parent.one).toBe("Contact");
    expect(words("school", "k12", "IN").institution.one).toBe("School");
    expect(words("training", "coaching", "IN").institution.one).toBe("Centre");
    expect(words("college", "degree-college", "IN").institution.one).toBe("College");
  });
});

describe("counted", () => {
  it("puts a count before its noun", () => {
    const people = { one: "Student", many: "Students" };
    expect(counted(1, people)).toBe("1 student");
    expect(counted(0, people)).toBe("0 students");
    expect(counted(1200, people)).toBe("1,200 students");
  });
});

describe("describeInstitution", () => {
  it("names the kind when there is one to name", () => {
    expect(describeInstitution("college", "degree-college")).toBe("Degree college");
    expect(describeInstitution("training", "coaching")).toBe("Coaching centre");
    expect(describeInstitution("college", "polytechnic")).toBe("Polytechnic");
  });

  it("falls back to the type when a type has one kind or the kind is unknown", () => {
    expect(describeInstitution("other", "other")).toBe("Institution");
    expect(describeInstitution("university", "")).toBe("University");
    expect(describeInstitution(undefined, undefined)).toBe("Institution");
  });
});

describe("the examples that show what to type", () => {
  it("name sections, fees and subjects the way the institution would", () => {
    const school = words("school", "k12", "IN");
    expect(school.sectionExample).toBe("A, B, C");
    expect(school.feeExample).toBe("Tuition – Term 1");
    expect(words("college", "degree-college", "IN").feeExample).toBe("Tuition – Semester 1");
    expect(words("university", "university", "GB").feeExample).toBe("Tuition – Autumn term");
    expect(words("training", "coaching", "IN").sectionExample).toBe("Morning, Evening, Weekend");
    expect(words("training", "skills", "US").subjectExample).toContain("JavaScript");
    expect(words("school", "preschool", "US").feeExample).toBe("Tuition – October");
    expect(words("other", "other", "SG").sectionExample).toBe("Weekdays, Weekends");
  });

  it("gives every kind of institution all three", () => {
    for (const type of ["school", "college", "university", "training", "other"] as const) {
      for (const option of KINDS[type]) {
        const terms = words(type, option.id, "IN");
        expect(terms.sectionExample, option.id).not.toBe("");
        expect(terms.feeExample, option.id).not.toBe("");
        expect(terms.subjectExample, option.id).not.toBe("");
      }
    }
  });
});

describe("what a test of learning is called", () => {
  it("is an exam in schools, colleges and universities, and a test where students prepare for one", () => {
    expect(termsFor({ type: "school", countryCode: "IN" }).exam).toEqual({
      one: "Exam",
      many: "Exams",
    });
    expect(termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).exam.one).toBe(
      "Exam",
    );
    expect(termsFor({ type: "university", kind: "university", countryCode: "GB" }).exam.many).toBe(
      "Exams",
    );
    expect(termsFor({ type: "training", kind: "coaching", countryCode: "IN" }).exam).toEqual({
      one: "Test",
      many: "Tests",
    });
  });

  it("is an assessment for small children, courses and anywhere nothing more specific is known", () => {
    expect(termsFor({ type: "school", kind: "preschool", countryCode: "US" }).exam.many).toBe(
      "Assessments",
    );
    expect(termsFor({ type: "training", kind: "skills", countryCode: "US" }).exam.one).toBe(
      "Assessment",
    );
    expect(termsFor({ type: "other", countryCode: "SG" }).exam.one).toBe("Assessment");
    expect(termsFor({}).exam.one).toBe("Exam");
  });

  it("is never empty for any kind of institution", () => {
    for (const type of ["school", "college", "university", "training", "other"] as const) {
      for (const option of KINDS[type]) {
        const exam = termsFor({ type, kind: option.id, countryCode: "IN" }).exam;
        expect(exam.one, `${type}/${option.id}`).not.toBe("");
        expect(exam.many, `${type}/${option.id}`).not.toBe("");
      }
    }
  });
});

describe("what a stretch of the institution's work and the paper that sums it up are called", () => {
  it("is an academic year and a report card at a school", () => {
    const school = termsFor({ type: "school", countryCode: "IN" });
    expect(school.academicYear).toEqual({ one: "Academic year", many: "Academic years" });
    expect(school.reportCard).toEqual({ one: "Report card", many: "Report cards" });
  });

  it("is the results paper each country issues: a marksheet, a transcript, a grade report", () => {
    expect(
      termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).reportCard.one,
    ).toBe("Marksheet");
    expect(
      termsFor({ type: "college", kind: "degree-college", countryCode: "SG" }).reportCard.one,
    ).toBe("Progress report");
    expect(
      termsFor({ type: "university", kind: "university", countryCode: "US" }).reportCard.many,
    ).toBe("Grade reports");
    expect(
      termsFor({ type: "university", kind: "university", countryCode: "GB" }).reportCard.one,
    ).toBe("Transcript");
    expect(
      termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).academicYear.one,
    ).toBe("Academic year");
  });

  it("is a year and a progress report where people are trained and anywhere else", () => {
    for (const terms of [
      termsFor({ type: "training", kind: "skills", countryCode: "US" }),
      termsFor({ type: "training", kind: "coaching", countryCode: "IN" }),
      termsFor({ type: "other", countryCode: "SG" }),
    ]) {
      expect(terms.academicYear.one).toBe("Year");
      expect(terms.reportCard.one).toBe("Progress report");
    }
  });

  it("is never empty for any kind of institution", () => {
    for (const type of ["school", "college", "university", "training", "other"] as const) {
      for (const option of KINDS[type]) {
        const terms = termsFor({ type, kind: option.id, countryCode: "IN" });
        for (const noun of [terms.academicYear, terms.reportCard]) {
          expect(noun.one, `${type}/${option.id}`).not.toBe("");
          expect(noun.many, `${type}/${option.id}`).not.toBe("");
        }
      }
    }
  });
});

describe("the name of the part that takes people in", () => {
  it("is Admissions where people are admitted, and Enrolments for courses people sign up to", () => {
    expect(termsFor({ type: "school", countryCode: "IN" }).admissions).toBe("Admissions");
    expect(termsFor({ type: "school", kind: "preschool", countryCode: "US" }).admissions).toBe(
      "Admissions",
    );
    expect(
      termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }).admissions,
    ).toBe("Admissions");
    expect(termsFor({ type: "university", kind: "university", countryCode: "GB" }).admissions).toBe(
      "Admissions",
    );
    expect(termsFor({ type: "training", kind: "coaching", countryCode: "IN" }).admissions).toBe(
      "Admissions",
    );
    expect(termsFor({ type: "training", kind: "skills", countryCode: "US" }).admissions).toBe(
      "Enrollments",
    );
    expect(termsFor({ type: "training", kind: "language", countryCode: "SG" }).admissions).toBe(
      "Enrolments",
    );
  });

  it("is Enrolments after Enquiries where nothing more specific is known, and never empty", () => {
    expect(termsFor({ type: "other", countryCode: "SG" }).admissions).toBe("Enrolments");
    expect(termsFor({ type: "other", countryCode: "SG" }).leads).toBe("Enquiries");
    expect(termsFor({}).admissions).toBe("Admissions");
    for (const type of ["school", "college", "university", "training", "other"] as const) {
      for (const option of KINDS[type]) {
        expect(
          termsFor({ type, kind: option.id, countryCode: "IN" }).admissions,
          `${type}/${option.id}`,
        ).not.toBe("");
      }
    }
  });
});
