import { describe, expect, it } from "vitest";

import { contactText, followUpText } from "./lead-format";
import type { LeadNextAction } from "./types";

const action = (extra: Partial<LeadNextAction>): LeadNextAction => ({
  id: "task-1",
  title: "Call the family",
  dueOn: null,
  overdue: false,
  ...extra,
});

describe("the follow-up shown beside a lead", () => {
  it("says nothing when there is no follow-up", () => {
    expect(followUpText(null)).toBe("");
  });

  it("shows a late follow-up as late, before its title and day", () => {
    expect(followUpText(action({ dueOn: "2026-10-14", overdue: true }))).toBe(
      "Late: Call the family · 14/10/2026",
    );
  });

  it("shows the day a follow-up is due, when it has one", () => {
    expect(followUpText(action({ dueOn: "2026-10-24" }))).toBe("Call the family · 24/10/2026");
  });

  it("shows a follow-up with no day set as its title alone", () => {
    expect(followUpText(action({}))).toBe("Call the family");
  });
});

describe("the day a family was first reached", () => {
  it("reads the date the contact was logged", () => {
    expect(contactText("2026-10-18")).toBe("18/10/2026");
    expect(contactText("2026-10-18", "YYYY/MM/DD")).toBe("2026/10/18");
  });

  it("says so plainly when nobody has contacted them", () => {
    expect(contactText(null)).toBe("Not contacted");
  });
});
