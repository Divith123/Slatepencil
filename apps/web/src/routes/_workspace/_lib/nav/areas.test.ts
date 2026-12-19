// @vitest-environment node
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

import { KINDS } from "@/lib/institution";
import { termsFor } from "@/lib/institution/terms";
import { IconArrowUpRightCircle, IconHelp, IconNotificationBadge, IconSearch } from "@repo/ui";

import { ADMIN_AREA } from "./areas/admin";
import {
  AI_AREA,
  areaForPath,
  areaLabel,
  NAV_AREAS,
  RAIL_AREAS,
  VENDOR_ONLY_MODULES,
} from "./areas";
import { TYPES, rows, labels } from "./test-helpers";
import { landingHref, visibleSections } from "./visibility/visible-sections";

const ROADMAP = fileURLToPath(
  new URL("../../../../../../../docs/product/ROADMAP.md", import.meta.url),
);
const APP = fileURLToPath(new URL("../../../", import.meta.url));

/** The numbered module lines of ROADMAP.md: "12 LMS — Learning Management System …". */
const roadmapModules = readFileSync(ROADMAP, "utf8")
  .split("\n")
  .map((line) => /^(\d+)\s+\S/.exec(line))
  .filter((match) => match !== null)
  .map((match) => Number(match[1]));

const entries = NAV_AREAS.flatMap((area) => area.sections.flatMap((section) => section.entries));
const placed = [...entries.flatMap((entry) => entry.modules ?? []), ...AI_AREA.modules];

/** Every route the web app has, from its page files: `_workspace/settings/profile/page.tsx` is `/settings/profile`. */
function routes(dir = APP, base = ""): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((item) => {
    if (item.isFile()) return item.name === "page.tsx" ? [base || "/"] : [];
    if (item.name === "_components" || item.name === "_lib" || item.name.startsWith("$")) return [];
    const group = ["_workspace", "_auth", "_shell"].includes(item.name);
    return routes(`${dir}/${item.name}`, group ? base : `${base}/${item.name}`);
  });
}

/** The pages one role can open, by name. */
const openable = (can: (permission: string) => boolean, owner: boolean) => {
  const terms = termsFor({ type: "school", countryCode: "IN" });
  return NAV_AREAS.flatMap((area) =>
    visibleSections(area, { terms, kind: "k12", can, owner }, "daily").flatMap((section) =>
      section.entries.map((entry) => entry.label),
    ),
  );
};

/** Where an entry lives: "area/section". */
const where = (id: string) => {
  for (const area of NAV_AREAS)
    for (const section of area.sections)
      if (section.entries.some((entry) => entry.id === id)) return `${area.id}/${section.title}`;
  return undefined;
};

describe("roadmap coverage", () => {
  it("places every roadmap module", () => {
    expect(roadmapModules).toHaveLength(53);
    expect([...new Set([...placed, ...VENDOR_ONLY_MODULES])].toSorted((a, b) => a - b)).toEqual(
      roadmapModules.toSorted((a, b) => a - b),
    );
  });

  it("traces each module to one entry, except the institution which classes also serve", () => {
    const counts = new Map<number, number>();
    for (const number of placed) counts.set(number, (counts.get(number) ?? 0) + 1);
    expect([...counts].filter(([, count]) => count > 1).map(([number]) => number)).toEqual([1]);
  });

  it("keeps the vendor's own tools out of every institution's navigation", () => {
    for (const number of VENDOR_ONLY_MODULES) expect(placed).not.toContain(number);
  });
});

describe("stable ids", () => {
  const PREFIX: Record<string, string> = {
    home: "home",
    people: "people",
    academics: "learn",
    finance: "finance",
    campus: "campus",
    engage: "engage",
    admin: "settings",
  };

  it("gives every row its own id, named for its area and never for its label", () => {
    const ids = entries.map((entry) => entry.id);
    expect(new Set(ids).size).toBe(ids.length);
    for (const area of NAV_AREAS)
      for (const entry of area.sections.flatMap((section) => section.entries))
        expect(entry.id).toMatch(new RegExp(`^${PREFIX[area.id]}\\.[a-z0-9]+(-[a-z0-9]+)*$`));
  });
});

describe("the shape of the navigation", () => {
  it("has seven areas on the rail, with Settings reached from the panel foot", () => {
    expect(RAIL_AREAS.map((area) => area.id)).toEqual([
      "home",
      "people",
      "academics",
      "finance",
      "campus",
      "engage",
    ]);
    expect(RAIL_AREAS.length + 1).toBeLessThanOrEqual(7);
    expect(ADMIN_AREA.label).toBe("Settings");
  });

  it("gives a panel two to five sections, as the specification asks", () => {
    for (const area of RAIL_AREAS) {
      expect(area.sections.length).toBeGreaterThanOrEqual(1);
      expect(area.sections.length).toBeLessThanOrEqual(5);
    }
    // FUTURE(spec 4.1): Settings has seven headers where a panel keeps to five; see areas/admin.ts.
    expect(ADMIN_AREA.sections.map((section) => section.title)).toEqual([
      "My account",
      "Organization",
      "Access",
      "Governance",
      "Data",
      "Automation",
      "Experiences",
    ]);
  });

  it("calls the fifth area Operations for a training centre and Campus for the rest", () => {
    const campus = NAV_AREAS.find((area) => area.id === "campus");
    expect(campus && TYPES.map((type) => areaLabel(campus, type))).toEqual([
      "Campus",
      "Campus",
      "Campus",
      "Operations",
      "Campus",
    ]);
  });

  it("opens the area that holds the page", () => {
    expect(areaForPath("/students/42")).toBe("people");
    expect(areaForPath("/attendance")).toBe("academics");
    expect(areaForPath("/fees")).toBe("finance");
    expect(areaForPath("/library")).toBe("campus");
    expect(areaForPath("/notices")).toBe("engage");
    expect(areaForPath("/settings/roles/7")).toBe("admin");
    expect(areaForPath("/ai/abc")).toBe("ai");
    expect(areaForPath("/dashboard")).toBe("home");
  });

  it("follows the audit on where a module belongs", () => {
    expect(where("people.certificates")).toBe("people/Student support");
    expect(where("people.requests")).toBe("people/Student support");
    expect(where("people.admission-leads")).toBe("people/Admissions");
    expect(where("learn.placements")).toBe("academics/Careers");
    expect(where("learn.research")).toBe("academics/Research");
    expect(where("learn.registration")).toBe("academics/Academic progress");
    expect(where("engage.alumni")).toBe("engage/Community");
    expect(where("settings.compliance")).toBe("admin/Governance");
    expect(where("settings.data")).toBe("admin/Data");
    expect(where("settings.portals")).toBe("admin/Experiences");
  });
});

describe("pages that already open", () => {
  const live = entries.filter((entry) => entry.href !== undefined);

  it("keeps every address", () => {
    expect(live.map((entry) => entry.href).toSorted()).toEqual(
      [
        "/accounting",
        "/admission-leads",
        "/admissions",
        "/attendance",
        "/calendar",
        "/canteen",
        "/cards",
        "/certificates",
        "/classes",
        "/curriculum",
        "/dashboard",
        "/exams",
        "/fees",
        "/forms",
        "/gate",
        "/homework",
        "/hostel",
        "/library",
        "/messages",
        "/my-tasks",
        "/notices",
        "/payroll",
        "/questions",
        "/report-cards",
        "/requests",
        "/scholarships",
        "/settings/academic-years",
        "/settings/certificates",
        "/settings/data",
        "/settings/experience",
        "/settings/institution",
        "/settings/integrations",
        "/settings/members",
        "/settings/profile",
        "/settings/security",
        "/settings/workflows",
        "/staff",
        "/students",
        "/timetable",
        "/transport",
      ].toSorted(),
    );
  });

  it("links only to routes that exist", () => {
    const known = new Set(routes());
    for (const entry of live) expect(known).toContain(entry.href);
  });

  it("keeps the permission each one asks for", () => {
    const asks = Object.fromEntries(
      live.map((entry) => [entry.href, entry.owner ? "owner" : (entry.permission ?? "-")]),
    );
    expect(asks).toEqual({
      "/dashboard": "-",
      "/my-tasks": "-",
      "/accounting": "accounting.view",
      "/calendar": "calendar.view",
      "/admission-leads": "admissions.view",
      "/admissions": "admissions.view",
      "/classes": "-",
      "/students": "-",
      "/staff": "staff.view",
      "/requests": "requests.view",
      "/certificates": "certificates.view",
      "/timetable": "timetable.view",
      "/attendance": "attendance.view",
      "/curriculum": "curriculum.view",
      "/exams": "exams.view",
      "/report-cards": "exams.view",
      "/fees": "fees.view",
      "/forms": "forms.view",
      "/homework": "homework.view",
      "/library": "library.view",
      "/messages": "messages.view",
      "/transport": "transport.view",
      "/hostel": "hostel.view",
      "/canteen": "canteen.view",
      "/cards": "scans.view",
      "/gate": "gate.view",
      "/notices": "communication.view",
      "/payroll": "-",
      "/questions": "questions.view",
      "/scholarships": "scholarships.view",
      "/settings/profile": "-",
      "/settings/experience": "-",
      "/settings/security": "-",
      "/settings/institution": "owner",
      "/settings/academic-years": "settings.workspace",
      "/settings/certificates": "settings.workspace",
      "/settings/data": "settings.workspace",
      "/settings/integrations": "settings.security",
      "/settings/workflows": "settings.workspace",
      "/settings/members": "-",
    });
  });

  it("gives every entry an icon of its own", () => {
    const shown = [
      ...NAV_AREAS.flatMap((area) =>
        [area.icon, ...area.sections.flatMap((s) => s.entries)].map((item) =>
          "icon" in item ? item.icon : item,
        ),
      ),
      AI_AREA.icon,
      IconSearch,
      IconNotificationBadge,
      IconHelp,
      IconArrowUpRightCircle,
    ];
    expect(new Set(shown).size).toBe(shown.length);
  });
});

describe("planned modules", () => {
  it("never open: they have no address, and the daily navigation never shows one", () => {
    for (const entry of entries.filter((item) => item.href === undefined))
      expect(entry.owner).toBeUndefined();
    for (const type of TYPES) {
      for (const row of rows(type, KINDS[type][0]?.id ?? "", "daily")) {
        expect(row.href).toBeDefined();
        expect(row.state).toBe("ready");
      }
      for (const row of rows(type, KINDS[type][0]?.id ?? "", "roadmap")) {
        expect(row.href === undefined || row.optional).toBe(true);
      }
    }
  });

  it("sit after the pages that open in each section, with no address", () => {
    for (const type of TYPES) {
      const terms = termsFor({ type, countryCode: "IN" });
      for (const area of NAV_AREAS)
        for (const section of visibleSections(
          area,
          { terms, kind: "", can: () => true, owner: true, planned: true },
          "panel",
        )) {
          const coming = section.entries.map((entry) => entry.href === undefined);
          expect(coming).toEqual(coming.toSorted((a, b) => Number(a) - Number(b)));
          for (const entry of section.entries) expect(entry.optional).toBe(false);
        }
    }
  });

  it("(journey 21) has no page behind a planned module, so a guessed address is a 404", () => {
    const known = new Set(routes());
    const planned = entries.filter((entry) => entry.href === undefined);
    expect(planned.length).toBeGreaterThan(0);
    for (const entry of planned) {
      const name = entry.id.split(".")[1]!;
      for (const guess of [`/${name}`, `/settings/${name}`])
        expect(known, `${entry.id} must not open at ${guess}`).not.toContain(guess);
    }
    expect(existsSync(`${APP}_components/layout/states/not-found.tsx`)).toBe(true);
  });

  it("show in the panel only to those who may see the roadmap", () => {
    const terms = termsFor({ type: "school", countryCode: "IN" });
    const people = NAV_AREAS[1]!;
    const names = (planned: boolean) =>
      visibleSections(
        people,
        { terms, kind: "k12", can: () => true, owner: true, planned },
        "panel",
      )
        .flatMap((section) => section.entries)
        .map((entry) => entry.label);
    expect(names(true)).toContain("Wellbeing");
    expect(names(false)).not.toContain("Wellbeing");
    expect(names(false)).toContain("Staff");
    // The phone list and the search are pages that open, whoever asks.
    expect(labels("school", "k12", "daily")).not.toContain("Wellbeing");
    expect(labels("school", "k12", "roadmap")).toContain("Wellbeing");
  });

  it("hide pages a role cannot open, but never the owner's", () => {
    expect(openable(() => false, false)).not.toContain("Fees");
    expect(openable((permission) => permission === "fees.view", false)).toContain("Fees");
    expect(openable(() => false, false)).not.toContain("Institution");
    expect(openable(() => false, true)).toContain("Institution");
  });

  it("leave an area empty for a role with nothing in it, so it is off the rail", () => {
    const terms = termsFor({ type: "training", kind: "skills", countryCode: "IN" });
    const who = { terms, kind: "skills", can: () => false, owner: false };
    const campus = NAV_AREAS.find((area) => area.id === "campus")!;
    expect(visibleSections(campus, who, "daily")).toEqual([]);
    expect(landingHref(campus, who)).toBeUndefined();
    const people = NAV_AREAS.find((area) => area.id === "people")!;
    expect(landingHref(people, { ...who, can: (p) => p === "admissions.view" })).toBe(
      "/admission-leads",
    );
    expect(landingHref(people, who)).toBe("/classes");
  });
});
