import type { Rule } from "../types.js";
import { noun } from "./base.js";
import { SAYS_ANNOUNCEMENT } from "./countries.js";

/**
 * Rules that cut across types: the words a registration answer fixes, and customs shared by every
 * kind of institution in a country. An answer the institution gave (how its year is divided)
 * outweighs any guess from its type or country.
 */
export const COMMON_RULES: readonly Rule[] = [
  {
    id: "announcements",
    when: { country: SAYS_ANNOUNCEMENT },
    set: { notice: noun("Announcement") },
  },

  { id: "terms.annual", when: { termSystem: ["annual"] }, set: { term: noun("Term") } },
  {
    id: "terms.annual.fees",
    when: { termSystem: ["annual"], type: ["school", "college", "university"] },
    set: { feeExample: "Tuition – Annual fee" },
  },
  {
    id: "terms.term",
    when: { termSystem: ["term"] },
    set: { term: noun("Term"), feeExample: "Tuition – Term 1" },
  },
  {
    id: "terms.term.britain-higher",
    when: { termSystem: ["term"], type: ["college", "university"], country: ["GB"] },
    set: { feeExample: "Tuition – Autumn term" },
  },
  {
    id: "terms.semester",
    when: { termSystem: ["semester"] },
    set: {
      term: noun("Semester"),
      feeExample: "Tuition – Semester 1",
      examExample: "Mid-semester, End-semester",
    },
  },
  {
    id: "terms.trimester",
    when: { termSystem: ["trimester"] },
    set: {
      term: noun("Trimester"),
      feeExample: "Tuition – Trimester 1",
      examExample: "Trimester 1, Final",
    },
  },
  {
    id: "terms.quarter",
    when: { termSystem: ["quarter"] },
    set: {
      term: noun("Quarter"),
      feeExample: "Tuition – Quarter 1",
      examExample: "Quarter 1, Final",
    },
  },
  { id: "terms.module", when: { termSystem: ["module"] }, set: { term: noun("Term") } },
  {
    id: "terms.module.fees",
    when: { termSystem: ["module"], type: ["school", "college", "university"] },
    set: { feeExample: "Tuition – Course fee" },
  },
];
