import { describe, expect, it } from "vitest";

import {
  caseProblems,
  flowProblems,
  mayDecideStep,
  routeFor,
  routeOf,
  type FlowInput,
  type StepInput,
} from "./index.js";

const step = (over: Partial<StepInput> = {}): StepInput => ({
  name: "Head of department",
  roles: ["admin"],
  memberIds: [],
  appliesFromAmount: 0,
  ...over,
});

const flow = (over: Partial<FlowInput> = {}): FlowInput => ({
  name: "Trip approval",
  description: "",
  askAmount: false,
  escalateAfterHours: null,
  escalateRole: null,
  escalateMemberId: null,
  steps: [step()],
  ...over,
});

describe("a flow being saved", () => {
  it("accepts a complete flow", () => {
    expect(flowProblems(flow())).toEqual([]);
    expect(
      flowProblems(
        flow({
          askAmount: true,
          escalateAfterHours: 48,
          escalateRole: "admin",
          steps: [
            step(),
            step({ name: "Principal", roles: [], memberIds: ["m1"], appliesFromAmount: 50_000 }),
          ],
        }),
      ),
    ).toEqual([]);
  });

  it("needs a name and between one and three steps", () => {
    expect(flowProblems(flow({ name: " " }))).toContain("Give the flow a name.");
    expect(flowProblems(flow({ steps: [] }))).toContain("Add at least one step.");
    expect(flowProblems(flow({ steps: [step(), step(), step(), step()] }))).toContain(
      "A flow has at most 3 steps.",
    );
  });

  it("needs each step to be named and to have someone to approve it", () => {
    const problems = flowProblems(flow({ steps: [step({ name: "", roles: [] })] }));
    expect(problems).toEqual(["Step 1 needs a name.", "Step 1 needs someone to approve it."]);
  });

  it("refuses naming an approver twice", () => {
    expect(flowProblems(flow({ steps: [step({ roles: ["admin", "admin"] })] }))).toContain(
      "Step 1 names the same approver twice.",
    );
  });

  it("makes the first step apply to everyone", () => {
    expect(
      flowProblems(flow({ askAmount: true, steps: [step({ appliesFromAmount: 100 })] })),
    ).toContain("The first step has to apply to every request.");
  });

  it("allows an amount threshold only on a flow that asks for an amount", () => {
    const steps = [step(), step({ name: "Principal", appliesFromAmount: 100 })];
    expect(flowProblems(flow({ steps }))).toContain(
      "A step cannot depend on an amount when the flow does not ask for one.",
    );
    expect(flowProblems(flow({ askAmount: true, steps }))).toEqual([]);
  });

  it("bounds escalation and says who it goes to", () => {
    expect(flowProblems(flow({ escalateAfterHours: 0, escalateRole: "admin" }))).toContain(
      "Escalate after between 1 and 720 hours.",
    );
    expect(flowProblems(flow({ escalateAfterHours: 721, escalateRole: "admin" }))).toContain(
      "Escalate after between 1 and 720 hours.",
    );
    expect(flowProblems(flow({ escalateAfterHours: 24 }))).toContain(
      "Say who a waiting step is escalated to.",
    );
    expect(
      flowProblems(flow({ escalateAfterHours: 24, escalateRole: "admin", escalateMemberId: "m1" })),
    ).toContain("Escalate to a role or to a person, not both.");
  });
});

describe("the steps a request goes through", () => {
  const steps = [
    step(),
    step({ name: "Principal", appliesFromAmount: 10_000 }),
    step({ name: "Trustees", appliesFromAmount: 100_000 }),
  ];

  it("depends on the amount", () => {
    expect(routeOf(steps, 5_000).map((one) => one.place)).toEqual([1]);
    expect(routeOf(steps, 10_000).map((one) => one.place)).toEqual([1, 2]);
    expect(routeOf(steps, 250_000).map((one) => one.place)).toEqual([1, 2, 3]);
  });

  it("sends a request with no amount through the steps that apply to all", () => {
    expect(routeOf(steps, null).map((one) => one.place)).toEqual([1]);
  });

  it("sends every request through every step when the flow asks for no amount", () => {
    const plain = flow({ steps: [step(), step({ name: "Principal" })] });
    expect(routeFor({ ...plain, id: "f1" }, 999_999).steps.map((one) => one.name)).toEqual([
      "Head of department",
      "Principal",
    ]);
  });

  it("copies the flow, so a later change to it cannot reach a running case", () => {
    const original = flow();
    const route = routeFor({ ...original, id: "f1" }, null);
    original.steps[0]!.roles.push("teacher");
    original.name = "Renamed";
    expect(route.name).toBe("Trip approval");
    expect(route.steps[0]?.roles).toEqual(["admin"]);
  });
});

describe("a request being made", () => {
  it("needs a title, and an amount when the flow asks for one", () => {
    expect(caseProblems({ title: "  ", details: "", amount: null }, false)).toEqual([
      "Say what you are asking approval for.",
    ]);
    expect(caseProblems({ title: "Trip", details: "", amount: null }, true)).toEqual([
      "Enter the amount.",
    ]);
    expect(caseProblems({ title: "Trip", details: "", amount: 0 }, true)).toEqual([
      "Enter the amount.",
    ]);
    expect(caseProblems({ title: "Trip", details: "", amount: 500 }, false)).toEqual([
      "This flow does not take an amount.",
    ]);
    expect(caseProblems({ title: "Trip", details: "", amount: 500 }, true)).toEqual([]);
  });
});

describe("who may decide a step", () => {
  const route: { escalateRole: string | null; escalateMemberId: string | null } = {
    escalateRole: "admin",
    escalateMemberId: null,
  };
  const base = {
    step: { name: "Head", roles: ["teacher"], memberIds: ["m-named"] },
    route,
    escalations: 0,
    handedTo: [] as string[],
    requesterId: "m-asker",
    earlierApprovers: [] as string[],
  };
  const may = (member: { memberId: string; role: string }, over: Partial<typeof base> = {}) =>
    mayDecideStep({ ...base, ...over, member });

  it("is those the step names, by role or by person", () => {
    expect(may({ memberId: "m1", role: "teacher" })).toBe(true);
    expect(may({ memberId: "m-named", role: "staff" })).toBe(true);
    expect(may({ memberId: "m2", role: "staff" })).toBe(false);
  });

  it("is never the person who asked, whatever their role", () => {
    expect(may({ memberId: "m-asker", role: "teacher" })).toBe(false);
    expect(may({ memberId: "m-asker", role: "admin" }, { escalations: 2 })).toBe(false);
    expect(may({ memberId: "m-asker", role: "staff" }, { handedTo: ["m-asker"] })).toBe(false);
  });

  it("is never someone who approved an earlier step", () => {
    expect(may({ memberId: "m1", role: "teacher" }, { earlierApprovers: ["m1"] })).toBe(false);
  });

  it("widens to whoever it was escalated to, only once it was", () => {
    expect(may({ memberId: "m3", role: "admin" })).toBe(false);
    expect(may({ memberId: "m3", role: "admin" }, { escalations: 1 })).toBe(true);
    expect(
      may(
        { memberId: "m-esc", role: "staff" },
        { escalations: 1, route: { escalateRole: null, escalateMemberId: "m-esc" } },
      ),
    ).toBe(true);
  });

  it("includes a person the step was handed to", () => {
    expect(may({ memberId: "m4", role: "staff" }, { handedTo: ["m4"] })).toBe(true);
  });
});
