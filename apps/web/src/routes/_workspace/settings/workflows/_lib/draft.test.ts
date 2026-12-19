import { describe, expect, it } from "vitest";
import type { StepInput } from "@/lib/domain/workflows";

import { addStep, changeStep, moveStep, removeStep, sameDraft, toggled } from "./draft";

const step = (name: string, appliesFromAmount = 0): StepInput => ({
  name,
  roles: [],
  memberIds: [],
  appliesFromAmount,
});

describe("the steps being written", () => {
  it("adds a blank step, up to three", () => {
    let steps: StepInput[] = [];
    for (let at = 0; at < 5; at += 1) steps = addStep(steps);
    expect(steps).toHaveLength(3);
    expect(steps[0]).toMatchObject({ name: "", roles: [], memberIds: [], appliesFromAmount: 0 });
  });

  it("changes one step and leaves the rest", () => {
    const steps = changeStep([step("a"), step("b")], 1, { name: "B" });
    expect(steps.map((one) => one.name)).toEqual(["a", "B"]);
  });

  it("removes a step", () => {
    expect(removeStep([step("a"), step("b")], 0).map((one) => one.name)).toEqual(["b"]);
  });

  it("moves a step one place, and stays put at either end", () => {
    const list = [step("a"), step("b", 500), step("c", 900)];
    expect(moveStep(list, 2, -1).map((one) => one.name)).toEqual(["a", "c", "b"]);
    expect(moveStep(list, 0, -1).map((one) => one.name)).toEqual(["a", "b", "c"]);
    expect(moveStep(list, 2, 1).map((one) => one.name)).toEqual(["a", "b", "c"]);
  });

  it("makes whichever step comes first apply to every request", () => {
    const moved = moveStep([step("a"), step("b", 500)], 1, -1);
    expect(moved.map((one) => [one.name, one.appliesFromAmount])).toEqual([
      ["b", 0],
      ["a", 0],
    ]);
  });

  it("adds a role to a list or takes it off, once each", () => {
    expect(toggled(["admin"], "teacher")).toEqual(["admin", "teacher"]);
    expect(toggled(["admin", "teacher"], "admin")).toEqual(["teacher"]);
  });

  it("tells a changed draft from one that is not", () => {
    const flow = {
      name: "Trip",
      description: "",
      askAmount: false,
      escalateAfterHours: null,
      escalateRole: null,
      escalateMemberId: null,
      steps: [step("a")],
    };
    expect(sameDraft(flow, { ...flow })).toBe(true);
    expect(sameDraft(flow, { ...flow, steps: [step("b")] })).toBe(false);
  });
});
