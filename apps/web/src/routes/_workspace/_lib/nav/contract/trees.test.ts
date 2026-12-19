import { describe, expect, it } from "vitest";

import { termsFor } from "@/lib/institution/terms";
import { type InstitutionType } from "@/lib/institution";

import { SPEC_TREES } from "./spec-trees";
import { areaLabel, NAV_AREAS } from "../areas";
import { visibleSections, type NavWho } from "../visibility/visible-sections";

/**
 * Where the product deliberately differs from the specification today, each with its reason. The
 * test fails if a deviation stops being needed, so none can outlive its cause.
 * Payroll & leave (module 16) and the Hostel (module 22) opened after the specification was
 * written, so their rows are live where the specification still lists them as coming. The Gate
 * (module 28), the Canteen (module 23) and the ID cards (module 29) are the same, and optional where the specification
 * makes them so.
 * FUTURE(spec 5.5, 12.5 check G): an institution of no set type should start minimal, so Library and
 * Transport (optional there) would be hidden until it declares the capability. They are built pages
 * people already use, and there is nowhere yet to declare a capability, so they stay.
 */
const PAYROLL_NOW_LIVE = {
  "People|Staff|Payroll & leave|planned": "People|Staff|Payroll & leave|live",
};
const HOSTEL_NOW_LIVE = {
  "Campus|Services|Hostel|planned": "Campus|Services|Hostel|live",
};
const GATE_NOW_LIVE = {
  "Campus|Operations|Gate & visitors|planned": "Campus|Operations|Gate & visitors|live",
};
const CANTEEN_NOW_LIVE = {
  "Campus|Services|Canteen|planned": "Campus|Services|Canteen|live",
};
const CARDS_NOW_LIVE = {
  "Campus|Operations|ID cards|planned": "Campus|Operations|ID cards|live",
};
const DEVIATIONS: Record<string, Record<string, string>> = {
  school: {
    ...PAYROLL_NOW_LIVE,
    ...HOSTEL_NOW_LIVE,
    ...GATE_NOW_LIVE,
    ...CANTEEN_NOW_LIVE,
    ...CARDS_NOW_LIVE,
  },
  college: {
    ...PAYROLL_NOW_LIVE,
    ...HOSTEL_NOW_LIVE,
    ...GATE_NOW_LIVE,
    ...CANTEEN_NOW_LIVE,
    ...CARDS_NOW_LIVE,
  },
  university: {
    ...PAYROLL_NOW_LIVE,
    ...HOSTEL_NOW_LIVE,
    ...GATE_NOW_LIVE,
    ...CANTEEN_NOW_LIVE,
    ...CARDS_NOW_LIVE,
  },
  training: {
    ...PAYROLL_NOW_LIVE,
    "Operations|Services|Meals|optional": "Operations|Services|Meals|live-optional",
    "Operations|Operations|ID cards|optional": "Operations|Operations|ID cards|live-optional",
    "Operations|Services|Residence|optional": "Operations|Services|Residence|live-optional",
    "Operations|Operations|Gate & visitors|optional":
      "Operations|Operations|Gate & visitors|live-optional",
  },
  other: {
    "Campus|Services|Meals|optional": "Campus|Services|Meals|live-optional",
    "Campus|Operations|ID cards|optional": "Campus|Operations|ID cards|live-optional",
    "Campus|Services|Residence|optional": "Campus|Services|Residence|live-optional",
    "Campus|Operations|Gate & visitors|optional": "Campus|Operations|Gate & visitors|live-optional",
    "People|Staff|Payroll & leave|optional": "People|Staff|Payroll & leave|live-optional",
    "Campus|Services|Library|live-optional": "Campus|Services|Library|live",
    "Campus|Services|Transport|live-optional": "Campus|Services|Transport|live",
  },
};

/**
 * The kind whose words the trees use. The spec's training tree says Assessments, Learners and
 * Enrolments, which is how a skills provider speaks; a coaching centre says Tests and Students
 * (spec 6). Every other type has one set of words for its type.
 */
const TREE_KIND: Partial<Record<InstitutionType, string>> = { training: "skills" };

/** The navigation the owner of an Indian institution of this type sees, in the spec's format. */
function treeOf(type: InstitutionType): string[] {
  const kind = TREE_KIND[type];
  const terms = termsFor({ type, kind, countryCode: "" });
  const who: NavWho = {
    terms,
    kind: kind ?? "",
    can: () => true,
    owner: true,
  };
  return NAV_AREAS.flatMap((area) => {
    const name = area.id === "admin" ? "Settings" : areaLabel(area, type);
    const line = (title: string, label: string, status: string) =>
      `${name}|${title}|${label}|${status}`;
    const live = visibleSections(area, who, "daily").flatMap((section) =>
      section.entries.map((entry) => line(section.title, entry.label, "live")),
    );
    const ahead = visibleSections(area, who, "roadmap").flatMap((section) =>
      section.entries.map((entry) => {
        const built = entry.state === "ready";
        const status = entry.optional ? (built ? "live-optional" : "optional") : "planned";
        return line(section.title, entry.label, status);
      }),
    );
    return live.concat(ahead);
  });
}

/** The sidebar for someone who plans: pages that open, then the Soon rows, optional ones left out. */
function panelOf(type: InstitutionType): string[] {
  const kind = TREE_KIND[type];
  const terms = termsFor({ type, kind, countryCode: "" });
  const who: NavWho = { terms, kind: kind ?? "", can: () => true, owner: true, planned: true };
  return NAV_AREAS.flatMap((area) => {
    const name = area.id === "admin" ? "Settings" : areaLabel(area, type);
    return visibleSections(area, who, "panel").flatMap((section) =>
      section.entries.map(
        (entry) => `${name}|${section.title}|${entry.label}|${entry.href ? "live" : "planned"}`,
      ),
    );
  });
}

describe("the navigation each type of institution gets, against the master specification", () => {
  for (const type of ["school", "college", "university", "training", "other"] as const) {
    it(`matches sections 5.1 to 5.5 for ${type}`, () => {
      const expected = (SPEC_TREES[type] ?? []).map((row) => DEVIATIONS[type]?.[row] ?? row);
      expect(treeOf(type).toSorted()).toEqual(expected.toSorted());
    });
  }

  for (const type of ["school", "college", "university", "training", "other"] as const) {
    it(`shows the pages and the Soon rows of sections 5.1 to 5.5 for ${type}`, () => {
      const expected = (SPEC_TREES[type] ?? [])
        .map((row) => DEVIATIONS[type]?.[row] ?? row)
        .filter((row) => row.endsWith("|live") || row.endsWith("|planned"));
      expect(panelOf(type).toSorted()).toEqual(expected.toSorted());
    });
  }
});
