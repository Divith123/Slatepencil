import { describe, expect, it } from "vitest";
import { KINDS, type InstitutionType } from "../kinds.js";
import { TERM_SYSTEMS } from "../registration.js";
import { termsFor } from "../terms.js";
import { ENGLISH } from "./en/index.js";
import { CONCEPTS, phrase, template } from "./phrase.js";
import { profileOf, rulesFor, vocabularyFor } from "./resolve.js";
import type { Terms } from "./types.js";

const school = termsFor({ type: "school", countryCode: "IN" });
const university = termsFor({ type: "university", countryCode: "US" });
const coaching = termsFor({ type: "training", kind: "coaching", countryCode: "US" });
const language = termsFor({ type: "training", kind: "language", countryCode: "IN" });

describe("a phrase", () => {
  it("says each concept in the institution's word", () => {
    expect(phrase("That {person} was not found.", school)).toBe("That student was not found.");
    expect(phrase("That {person} was not found.", language)).toBe("That learner was not found.");
    expect(phrase("{Person.many} owing", university)).toBe("Students owing");
    expect(phrase("Add {a section} to each {group}.", language)).toBe(
      "Add a batch to each course.",
    );
    expect(phrase("{A exam} is due.", coaching)).toBe("A test is due.");
    expect(phrase("Set up {an academicYear}", language)).toBe("Set up a year");
  });

  it("keeps acronyms and fixes the article", () => {
    expect(phrase("No {person} has the {idNumber} 12.", university)).toBe(
      "No student has the student ID 12.",
    );
    expect(phrase("Name {a lead}.", university)).toBe("Name an academic advisor.");
    expect(phrase("Only {a institution}.", university)).toBe("Only a university.");
  });

  it("refuses a name that is not a concept, so a typo fails a test", () => {
    expect(() => phrase("That {pupil} was not found.", school)).toThrow(/Not a concept/);
    expect(() => phrase("{idNumber.many}", school)).toThrow(/Not a concept/);
  });

  it("keeps what a person typed as typed", () => {
    expect(phrase("A {{literal}} brace", school)).toBe("A {literal} brace");
    const name = "Asha {person} Rao";
    expect(phrase(template`removed ${name} as {a guardian}`, school)).toBe(
      "removed Asha {person} Rao as a guardian",
    );
  });

  it("knows every noun and label as a concept", () => {
    for (const concept of CONCEPTS) {
      expect(() => phrase(`{${concept}}`, school), concept).not.toThrow();
    }
  });
});

describe("the rules", () => {
  it("let the more specific answer win, the registration's above all", () => {
    const preschoolInBritain = termsFor({ type: "school", kind: "preschool", countryCode: "GB" });
    expect(preschoolInBritain.person.one).toBe("Child");
    expect(preschoolInBritain.head.one).toBe("Head");
    const quarters = termsFor({ type: "school", countryCode: "IN", termSystem: "quarter" });
    expect(quarters.term.one).toBe("Quarter");
    expect(termsFor({ type: "school", countryCode: "US" }).term.one).toBe("Semester");
  });

  it("put an institution's own choice above every rule", () => {
    const own = vocabularyFor(profileOf({ type: "school", countryCode: "IN" }), {
      overrides: { person: { one: "Scholar", many: "Scholars" }, modules: { homework: "Prep" } },
    });
    expect(own.person.one).toBe("Scholar");
    expect(own.modules.homework).toBe("Prep");
    expect(own.modules.timetable).toBe("Timetable");
  });

  it("read any other language as English until it is written", () => {
    const profile = profileOf({ type: "college", countryCode: "FR" });
    expect(vocabularyFor(profile, { locale: "fr" })).toEqual(vocabularyFor(profile));
  });

  it("each give some institution a word it would not have had", () => {
    const systems = ["", ...TERM_SYSTEMS.map((system) => system.id)];
    const cases = matrix().flatMap(({ profile }) =>
      systems.map((termSystem) => {
        const withSystem = Object.assign({}, profile, { termSystem });
        return { profile: withSystem, rules: new Set(rulesFor(withSystem)), words: "" };
      }),
    );
    for (const rule of ENGLISH.rules) {
      const reached = cases.filter((entry) => entry.rules.has(rule));
      expect(reached.length, `${rule.id} applies to no institution`).toBeGreaterThan(0);
      const changes = reached.some((entry) => {
        entry.words ||= JSON.stringify(vocabularyFor(entry.profile));
        return JSON.stringify(vocabularyFor(entry.profile, { without: rule })) !== entry.words;
      });
      expect(changes, `${rule.id} changes nothing anywhere`).toBe(true);
    }
  });
});

/** Every country a rule names, and one no rule names, so every rule is reached. */
const COUNTRIES = [
  ...new Set(ENGLISH.rules.flatMap((rule) => rule.when.country ?? [])),
  "DE",
  "",
].toSorted();

function matrix() {
  return (Object.keys(KINDS) as InstitutionType[]).flatMap((type) =>
    KINDS[type].flatMap((kind) =>
      COUNTRIES.map((country) => ({
        label: `${type}/${kind.id}/${country || "--"}`,
        profile: profileOf({ type, kind: kind.id, countryCode: country }),
      })),
    ),
  );
}

describe("every institution's words", () => {
  it("are complete, and match the reviewed list", async () => {
    const lines = matrix().map(({ label, profile }) => {
      const terms = vocabularyFor(profile);
      const nouns = CONCEPTS.map((concept) => {
        const value = terms[concept as keyof Terms];
        return typeof value === "string" ? value : `${(value as { one: string }).one}`;
      });
      for (const word of nouns) expect(word.length, label).toBeGreaterThan(0);
      return `${label.padEnd(36)} ${nouns.join(" | ")} || ${Object.values(terms.modules).join(" | ")}`;
    });
    await expect(`${CONCEPTS.join(" | ")} || modules\n${lines.join("\n")}\n`).toMatchFileSnapshot(
      "./vocabulary.matrix.txt",
    );
  });
});
