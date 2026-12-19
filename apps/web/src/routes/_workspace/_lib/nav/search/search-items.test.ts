import { describe, expect, it } from "vitest";

import { termsFor } from "@/lib/institution/terms";
import type { InstitutionType } from "@/lib/institution";

import { NAV_AREAS } from "../areas";
import { planningDestinations, searchDestinations } from "./search-items";
import { visibleSections, type NavWho } from "../visibility/visible-sections";

const entries = NAV_AREAS.flatMap((area) => area.sections.flatMap((section) => section.entries));

const KIND_OF: Record<InstitutionType, string> = {
  school: "k12",
  college: "degree-college",
  university: "university",
  training: "skills",
  other: "other",
};

function who(overrides: Partial<NavWho> & { type?: InstitutionType } = {}) {
  const { type = "school", ...rest } = overrides;
  const kind = rest.kind ?? KIND_OF[type];
  return {
    terms: termsFor({ type, kind, countryCode: "IN" }),
    kind,
    can: () => true,
    owner: true,
    ...rest,
  } satisfies NavWho;
}

const hrefs = (person: NavWho) => searchDestinations(person).map((page) => page.href);

describe("the search over the navigation catalogue (spec 11.2)", () => {
  it("offers every page the sidebar offers this person, and no other", () => {
    const person = who();
    const daily = NAV_AREAS.flatMap((area) =>
      visibleSections(area, person, "daily").flatMap((section) =>
        section.entries.map((entry) => entry.href),
      ),
    );
    expect(hrefs(person).toSorted()).toEqual(daily.toSorted());
    expect(hrefs(person)).toEqual(expect.arrayContaining(["/exams", "/report-cards", "/payroll"]));
  });

  it("gives every page one result, with its area, so two people can tell them apart", () => {
    const pages = searchDestinations(who());
    expect(new Set(pages.map((page) => page.id)).size).toBe(pages.length);
    expect(new Set(pages.map((page) => page.href)).size).toBe(pages.length);
    for (const page of pages) expect(page.where.trim()).not.toBe("");
    expect(pages.find((page) => page.href === "/fees")?.where).toBe("Finance");
    expect(pages.find((page) => page.href === "/settings/members")?.where).toBe("Settings");
  });

  it("(journey 30) shows a member without grants only the pages anyone may open", () => {
    const member = who({ can: () => false, owner: false });
    const open = entries
      .filter((entry) => entry.href !== undefined && !entry.owner && entry.permission === undefined)
      .map((entry) => entry.href);
    expect(hrefs(member).toSorted()).toEqual(
      open.filter((href) => hrefs(who()).includes(href!)).toSorted(),
    );
    expect(hrefs(member)).not.toEqual(expect.arrayContaining(["/fees"]));
    expect(hrefs(member)).not.toContain("/settings/institution");
    expect(hrefs(member)).not.toContain("/staff");
  });

  it("(journey 23) never lets a word find a sensitive module the person cannot open", () => {
    const member = who({ can: () => false, owner: false });
    const text = searchDestinations(member)
      .map((page) => [page.label, page.where, ...page.keywords].join(" "))
      .join(" ")
      .toLowerCase();
    for (const word of ["counsel", "wellbeing", "safeguard", "behaviour", "health"])
      expect(text).not.toContain(word);
    expect(planningDestinations(member)).toEqual([]);
  });

  it("follows the permission of a page, not a copy of it", () => {
    const onlyFees = who({ can: (permission) => permission === "fees.view", owner: false });
    expect(hrefs(onlyFees)).toContain("/fees");
    expect(hrefs(onlyFees)).not.toContain("/attendance");
  });

  it("speaks the institution's own words", () => {
    const training = who({ type: "training" });
    const students = searchDestinations(training).find((page) => page.id === "people.students");
    expect(students?.label).toBe(training.terms.person.many);
    expect(students?.label).not.toBe("Students");
  });

  it("leaves out a page the institution's type does not have", () => {
    const distance = who({ type: "university", kind: "open-university" });
    expect(hrefs(distance)).not.toContain("/transport");
    expect(hrefs(who({ type: "university" }))).toContain("/transport");
  });

  it("lists the modules still to come only for those who plan, and none of them opens", () => {
    expect(planningDestinations(who())).toEqual([]);
    const planner = who({ planned: true });
    const planning = planningDestinations(planner);
    expect(planning.map((module) => module.label)).toContain("Wellbeing");
    expect(planning.find((module) => module.label === "Wellbeing")?.optional).toBe(false);
    expect(planning.some((module) => "href" in module)).toBe(false);
    // What already opens is a page, not a plan.
    expect(planning.map((module) => module.label)).not.toContain("Fees");
    const other = planningDestinations(who({ planned: true, type: "other" }));
    expect(other.find((module) => module.label === "Wellbeing")?.optional).toBe(true);
  });
});
