import type { SchoolStage, StageId } from "../types.js";

/** "Class 1" to "Class 5": a run of years named by a word and a number. */
const run = (word: string, from: number, to: number): string[] =>
  Array.from({ length: to - from + 1 }, (_, index) => `${word} ${from + index}`.trim());

/** "1st Class" to "6th Class", as Irish schools write them. */
const ordinal = (word: string, from: number, to: number): string[] =>
  Array.from({ length: to - from + 1 }, (_, index) => {
    const n = from + index;
    const suffix =
      n % 10 === 1 && n !== 11
        ? "st"
        : n % 10 === 2 && n !== 12
          ? "nd"
          : n % 10 === 3 && n !== 13
            ? "rd"
            : "th";
    return `${n}${suffix} ${word}`;
  });

const stage = (id: StageId, label: string, years: readonly string[]): SchoolStage => ({
  id,
  label,
  years,
});

/**
 * How each country's schools are laid out, from its education ministry: the stages and what each
 * year is called. A school can rename or skip any of them; these are what setting up proposes.
 */
export const STAGES = {
  /** India: CBSE and the state boards (NEP 2020 keeps the class names). */
  india: [
    stage("pre-primary", "Pre-primary", ["Nursery", "LKG", "UKG"]),
    stage("primary", "Primary", run("Class", 1, 5)),
    stage("middle", "Middle", run("Class", 6, 8)),
    stage("secondary", "Secondary", run("Class", 9, 10)),
    stage("senior-secondary", "Senior secondary", run("Class", 11, 12)),
  ],
  /** Pakistan and Bangladesh: matric and intermediate after class 10. */
  pakistan: [
    stage("pre-primary", "Early years", ["Playgroup", "Nursery", "Prep"]),
    stage("primary", "Primary", run("Class", 1, 5)),
    stage("middle", "Middle", run("Class", 6, 8)),
    stage("secondary", "Secondary", run("Class", 9, 10)),
    stage("senior-secondary", "Higher secondary", run("Class", 11, 12)),
  ],
  bangladesh: [
    stage("pre-primary", "Pre-primary", ["Play", "Nursery", "KG"]),
    stage("primary", "Primary", run("Class", 1, 5)),
    stage("middle", "Junior secondary", run("Class", 6, 8)),
    stage("secondary", "Secondary", run("Class", 9, 10)),
    stage("senior-secondary", "Higher secondary", run("Class", 11, 12)),
  ],
  /** Nepal: basic education to grade 8, secondary to grade 12. */
  nepal: [
    stage("pre-primary", "Early childhood", ["Nursery", "LKG", "UKG"]),
    stage("primary", "Basic", run("Grade", 1, 5)),
    stage("middle", "Lower secondary", run("Grade", 6, 8)),
    stage("secondary", "Secondary", run("Grade", 9, 10)),
    stage("senior-secondary", "Higher secondary", run("Grade", 11, 12)),
  ],
  /** Sri Lanka: O levels in grade 11, A levels in grades 12 and 13. */
  sriLanka: [
    stage("pre-primary", "Pre-school", ["Pre-school"]),
    stage("primary", "Primary", run("Grade", 1, 5)),
    stage("middle", "Junior secondary", run("Grade", 6, 9)),
    stage("secondary", "Senior secondary", run("Grade", 10, 11)),
    stage("senior-secondary", "Collegiate", run("Grade", 12, 13)),
  ],
  /** The United States: kindergarten to grade 12. */
  unitedStates: [
    stage("pre-primary", "Pre-K and kindergarten", ["Pre-K", "Kindergarten"]),
    stage("primary", "Elementary school", run("Grade", 1, 5)),
    stage("middle", "Middle school", run("Grade", 6, 8)),
    stage("secondary", "High school", run("Grade", 9, 12)),
  ],
  canada: [
    stage("pre-primary", "Kindergarten", ["Junior kindergarten", "Senior kindergarten"]),
    stage("primary", "Elementary", run("Grade", 1, 6)),
    stage("middle", "Intermediate", run("Grade", 7, 8)),
    stage("secondary", "Secondary", run("Grade", 9, 12)),
  ],
  /** England, Wales and Northern Ireland: key stages, years 1 to 13, sixth form. */
  britain: [
    stage("pre-primary", "Early years", ["Nursery", "Reception"]),
    stage("primary", "Primary", run("Year", 1, 6)),
    stage("secondary", "Secondary", run("Year", 7, 11)),
    stage("senior-secondary", "Sixth form", run("Year", 12, 13)),
  ],
  /** Ireland: infants and six classes, then the junior and senior cycles of post-primary. */
  ireland: [
    stage("pre-primary", "Infants", ["Junior Infants", "Senior Infants"]),
    stage("primary", "Primary", ordinal("Class", 1, 6)),
    stage("secondary", "Junior cycle", ordinal("Year", 1, 3)),
    stage("senior-secondary", "Senior cycle", ordinal("Year", 4, 6)),
  ],
  /** Australia: a foundation year (Prep, Kindergarten or Reception by state), then years 1 to 12. */
  australia: [
    stage("pre-primary", "Foundation", ["Foundation"]),
    stage("primary", "Primary", run("Year", 1, 6)),
    stage("secondary", "Secondary", run("Year", 7, 10)),
    stage("senior-secondary", "Senior secondary", run("Year", 11, 12)),
  ],
  /** New Zealand: years 1 to 13, with intermediate for years 7 and 8. */
  newZealand: [
    stage("primary", "Primary", run("Year", 1, 6)),
    stage("middle", "Intermediate", run("Year", 7, 8)),
    stage("secondary", "Secondary", run("Year", 9, 13)),
  ],
  /** South Africa: Grade R, then the GET and FET bands to grade 12. */
  southAfrica: [
    stage("pre-primary", "Foundation", ["Grade R"]),
    stage("primary", "Primary", run("Grade", 1, 7)),
    stage("secondary", "Senior phase", run("Grade", 8, 9)),
    stage("senior-secondary", "FET phase", run("Grade", 10, 12)),
  ],
  /** Kenya: the competency-based curriculum, pre-primary to senior school. */
  kenya: [
    stage("pre-primary", "Pre-primary", ["PP1", "PP2"]),
    stage("primary", "Primary", run("Grade", 1, 6)),
    stage("middle", "Junior school", run("Grade", 7, 9)),
    stage("secondary", "Senior school", run("Grade", 10, 12)),
  ],
  uganda: [
    stage("pre-primary", "Nursery", ["Baby class", "Middle class", "Top class"]),
    stage(
      "primary",
      "Primary",
      run("P", 1, 7).map((name) => name.replace(" ", "")),
    ),
    stage(
      "secondary",
      "O level",
      run("S", 1, 4).map((name) => name.replace(" ", "")),
    ),
    stage("senior-secondary", "A level", ["S5", "S6"]),
  ],
  tanzania: [
    stage("pre-primary", "Pre-primary", ["Pre-primary"]),
    stage("primary", "Primary", run("Standard", 1, 7)),
    stage("secondary", "O level", run("Form", 1, 4)),
    stage("senior-secondary", "A level", run("Form", 5, 6)),
  ],
  /** Nigeria: the 9-year basic education (primary and JSS), then senior secondary. */
  nigeria: [
    stage("pre-primary", "Nursery", ["Nursery 1", "Nursery 2", "Kindergarten"]),
    stage("primary", "Primary", run("Primary", 1, 6)),
    stage("middle", "Junior secondary", run("JSS", 1, 3)),
    stage("secondary", "Senior secondary", run("SS", 1, 3)),
  ],
  ghana: [
    stage("pre-primary", "Kindergarten", ["KG 1", "KG 2"]),
    stage("primary", "Primary", run("Basic", 1, 6)),
    stage("middle", "Junior high", run("JHS", 1, 3)),
    stage("secondary", "Senior high", run("SHS", 1, 3)),
  ],
  /** Singapore: primary 1 to 6, secondary 1 to 5, junior college. */
  singapore: [
    stage("pre-primary", "Kindergarten", ["K1", "K2"]),
    stage("primary", "Primary", run("Primary", 1, 6)),
    stage("secondary", "Secondary", run("Secondary", 1, 5)),
    stage("senior-secondary", "Junior college", ["JC1", "JC2"]),
  ],
  /** Malaysia: years 1 to 6, forms 1 to 5, and form six. */
  malaysia: [
    stage("pre-primary", "Preschool", ["Preschool"]),
    stage("primary", "Primary", run("Year", 1, 6)),
    stage("middle", "Lower secondary", run("Form", 1, 3)),
    stage("secondary", "Upper secondary", run("Form", 4, 5)),
    stage("senior-secondary", "Form six", ["Lower Six", "Upper Six"]),
  ],
  hongKong: [
    stage("pre-primary", "Kindergarten", ["K1", "K2", "K3"]),
    stage("primary", "Primary", ["P1", "P2", "P3", "P4", "P5", "P6"]),
    stage("secondary", "Junior secondary", ["S1", "S2", "S3"]),
    stage("senior-secondary", "Senior secondary", ["S4", "S5", "S6"]),
  ],
  /** The Philippines: K to 12, with junior and senior high school. */
  philippines: [
    stage("pre-primary", "Kindergarten", ["Kindergarten"]),
    stage("primary", "Elementary", run("Grade", 1, 6)),
    stage("secondary", "Junior high school", run("Grade", 7, 10)),
    stage("senior-secondary", "Senior high school", run("Grade", 11, 12)),
  ],
  /** The UAE: kindergarten and three cycles (Ministry of Education). */
  emirates: [
    stage("pre-primary", "Kindergarten", ["KG 1", "KG 2"]),
    stage("primary", "Cycle 1", run("Grade", 1, 4)),
    stage("middle", "Cycle 2", run("Grade", 5, 8)),
    stage("secondary", "Cycle 3", run("Grade", 9, 12)),
  ],
  /** Saudi Arabia and the Gulf: primary, intermediate and secondary. */
  gulf: [
    stage("pre-primary", "Kindergarten", ["KG 1", "KG 2"]),
    stage("primary", "Primary", run("Grade", 1, 6)),
    stage("middle", "Intermediate", run("Grade", 7, 9)),
    stage("secondary", "Secondary", run("Grade", 10, 12)),
  ],
  egypt: [
    stage("pre-primary", "Kindergarten", ["KG 1", "KG 2"]),
    stage("primary", "Primary", run("Primary", 1, 6)),
    stage("middle", "Preparatory", run("Prep", 1, 3)),
    stage("secondary", "Secondary", run("Secondary", 1, 3)),
  ],
  /** Jamaica and much of the Caribbean: grades 1 to 11, then sixth form. */
  caribbean: [
    stage("pre-primary", "Early childhood", ["Kindergarten"]),
    stage("primary", "Primary", run("Grade", 1, 6)),
    stage("secondary", "Secondary", run("Grade", 7, 11)),
    stage("senior-secondary", "Sixth form", ["Lower Sixth", "Upper Sixth"]),
  ],
} satisfies Record<string, readonly SchoolStage[]>;
