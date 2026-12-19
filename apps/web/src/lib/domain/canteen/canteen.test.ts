import { describe, expect, it } from "vitest";

import {
  ALLERGENS,
  CANTEEN_LIMITS,
  DIETS,
  balanceAfter,
  blockSentence,
  decideSale,
  deltaFits,
  dietBlocks,
  enrolmentProblem,
  enrolmentState,
  hasDietNeeds,
  orderProblem,
  periodsOverlap,
  priceLines,
  tidyList,
  type Cover,
  type DishDiet,
  type OrderLineInput,
  type PersonDiet,
} from "./index.js";

// 2026-11-02 is a Monday, 2026-11-07 a Saturday.
const MON = "2026-11-02";
const SAT = "2026-11-07";

const dish = (over: Partial<DishDiet> = {}): DishDiet => ({
  allergens: [],
  diets: [],
  checked: true,
  ...over,
});
const person = (over: Partial<PersonDiet> = {}): PersonDiet => ({
  allergens: [],
  diets: [],
  ...over,
});

const wallet = (over = {}) => ({ balance: 1000, dailyLimit: null, spentToday: 0, ...over });

const line = (over: Partial<OrderLineInput> = {}): OrderLineInput => ({
  itemId: "thali",
  name: "Thali",
  slot: "lunch",
  unitPrice: 800,
  qty: 1,
  planMeal: true,
  ...over,
});

describe("whether a dish is fit for a person", () => {
  it("lets anyone with no needs on record have anything, checked or not", () => {
    expect(dietBlocks(null, dish({ checked: false, allergens: ["peanuts"] }))).toEqual([]);
    expect(dietBlocks(person(), dish({ checked: false, allergens: ["peanuts"] }))).toEqual([]);
    expect(hasDietNeeds(person())).toBe(false);
    expect(hasDietNeeds(null)).toBe(false);
  });

  it("refuses a dish with an allergen the person has", () => {
    expect(
      dietBlocks(person({ allergens: ["peanuts"] }), dish({ allergens: ["peanuts"] })),
    ).toEqual([{ kind: "allergen", allergen: "peanuts" }]);
  });

  it("serves a dish that holds none of their allergens, whatever others it holds", () => {
    expect(
      dietBlocks(person({ allergens: ["peanuts"] }), dish({ allergens: ["milk", "eggs"] })),
    ).toEqual([]);
  });

  it("names every allergen at once, in the order of the person's record", () => {
    const blocks = dietBlocks(
      person({ allergens: ["milk", "peanuts", "soy"] }),
      dish({ allergens: ["soy", "milk"] }),
    );
    expect(blocks).toEqual([
      { kind: "allergen", allergen: "milk" },
      { kind: "allergen", allergen: "soy" },
    ]);
  });

  it("does not trust a dish nobody has checked, however empty its lists", () => {
    expect(dietBlocks(person({ allergens: ["peanuts"] }), dish({ checked: false }))).toEqual([
      { kind: "unchecked" },
    ]);
    expect(
      dietBlocks(person({ diets: ["halal"] }), dish({ checked: false, diets: ["halal"] })),
    ).toEqual([{ kind: "unchecked" }]);
  });

  it("asks that a dish carry the diet the person follows", () => {
    expect(dietBlocks(person({ diets: ["vegan"] }), dish())).toEqual([
      { kind: "diet", diet: "vegan" },
    ]);
    expect(dietBlocks(person({ diets: ["vegan"] }), dish({ diets: ["vegan"] }))).toEqual([]);
  });

  it("counts a vegan or Jain dish as vegetarian, and nothing else as more than it says", () => {
    const vegetarian = person({ diets: ["vegetarian"] });
    expect(dietBlocks(vegetarian, dish({ diets: ["vegan"] }))).toEqual([]);
    expect(dietBlocks(vegetarian, dish({ diets: ["jain"] }))).toEqual([]);
    expect(dietBlocks(person({ diets: ["vegan"] }), dish({ diets: ["vegetarian"] }))).toEqual([
      { kind: "diet", diet: "vegan" },
    ]);
    expect(dietBlocks(person({ diets: ["jain"] }), dish({ diets: ["vegan"] }))).toEqual([
      { kind: "diet", diet: "jain" },
    ]);
    expect(dietBlocks(person({ diets: ["no_pork"] }), dish({ diets: ["halal"] }))).toEqual([]);
    expect(dietBlocks(person({ diets: ["no_beef"] }), dish({ diets: ["halal"] }))).toEqual([
      { kind: "diet", diet: "no_beef" },
    ]);
    expect(dietBlocks(person({ diets: ["halal"] }), dish({ diets: ["no_pork"] }))).toEqual([
      { kind: "diet", diet: "halal" },
    ]);
  });

  it("reports an allergen and a diet together", () => {
    expect(
      dietBlocks(
        person({ allergens: ["peanuts"], diets: ["vegan"] }),
        dish({ allergens: ["peanuts"], diets: ["vegetarian"] }),
      ),
    ).toEqual([
      { kind: "allergen", allergen: "peanuts" },
      { kind: "diet", diet: "vegan" },
    ]);
  });

  it("says why in a sentence", () => {
    expect(blockSentence("Peanut slice", [{ kind: "allergen", allergen: "peanuts" }])).toBe(
      "Peanut slice contains peanuts.",
    );
    expect(
      blockSentence("Peanut slice", [
        { kind: "allergen", allergen: "peanuts" },
        { kind: "allergen", allergen: "tree_nuts" },
        { kind: "diet", diet: "vegan" },
      ]),
    ).toBe("Peanut slice contains peanuts, contains tree nuts and is not vegan.");
    expect(blockSentence("Wrap", [{ kind: "unchecked" }])).toBe(
      "Wrap has not had its ingredients checked.",
    );
    expect(blockSentence("Wrap", [])).toBe("");
  });

  it("keeps a list to the allowed values, once each, in their own order", () => {
    expect(tidyList(ALLERGENS, ["soy", "peanuts", "soy", "kryptonite"])).toEqual([
      "peanuts",
      "soy",
    ]);
    expect(tidyList(DIETS, [])).toEqual([]);
  });
});

describe("the movements a ledger line may make", () => {
  it("puts money in with a top-up or a refund, and takes it out with a purchase or a plan", () => {
    expect(deltaFits("topup", 500)).toBe(true);
    expect(deltaFits("topup", -500)).toBe(false);
    expect(deltaFits("refund", 500)).toBe(true);
    expect(deltaFits("refund", -1)).toBe(false);
    expect(deltaFits("purchase", -500)).toBe(true);
    expect(deltaFits("purchase", 500)).toBe(false);
    expect(deltaFits("plan", -500)).toBe(true);
    expect(deltaFits("plan", 500)).toBe(false);
  });

  it("lets a correction go either way, but never be nothing", () => {
    expect(deltaFits("adjustment", 5)).toBe(true);
    expect(deltaFits("adjustment", -5)).toBe(true);
    expect(deltaFits("adjustment", 0)).toBe(false);
  });

  it("allows only whole amounts within the ceiling", () => {
    expect(deltaFits("topup", 10.5)).toBe(false);
    expect(deltaFits("topup", Number.NaN)).toBe(false);
    expect(deltaFits("topup", CANTEEN_LIMITS.maxAmount)).toBe(true);
    expect(deltaFits("topup", CANTEEN_LIMITS.maxAmount + 1)).toBe(false);
    expect(deltaFits("purchase", -CANTEEN_LIMITS.maxAmount - 1)).toBe(false);
  });

  it("never lets a balance go below nothing or above its cap", () => {
    expect(balanceAfter(100, -100)).toBe(0);
    expect(balanceAfter(100, -101)).toBeNull();
    expect(balanceAfter(0, 50)).toBe(50);
    expect(balanceAfter(CANTEEN_LIMITS.maxBalance, 1)).toBeNull();
    expect(balanceAfter(CANTEEN_LIMITS.maxBalance - 1, 1)).toBe(CANTEEN_LIMITS.maxBalance);
  });
});

describe("whether a wallet can pay", () => {
  it("pays when the balance covers the total", () => {
    expect(decideSale(wallet(), 1000)).toEqual({ ok: true });
    expect(decideSale(wallet(), 1)).toEqual({ ok: true });
  });

  it("says how much is missing when it does not", () => {
    expect(decideSale(wallet(), 1001)).toEqual({ ok: false, reason: "short", missing: 1 });
    expect(decideSale(wallet({ balance: 0 }), 250)).toEqual({
      ok: false,
      reason: "short",
      missing: 250,
    });
  });

  it("stops at the daily limit, counting what was spent already", () => {
    expect(decideSale(wallet({ dailyLimit: 500, spentToday: 300 }), 200)).toEqual({ ok: true });
    expect(decideSale(wallet({ dailyLimit: 500, spentToday: 300 }), 201)).toEqual({
      ok: false,
      reason: "limit",
      left: 200,
    });
    expect(decideSale(wallet({ dailyLimit: 500, spentToday: 600 }), 1)).toEqual({
      ok: false,
      reason: "limit",
      left: 0,
    });
  });

  it("names the limit before the balance, because topping up does not lift it", () => {
    expect(decideSale(wallet({ balance: 10, dailyLimit: 100 }), 150)).toMatchObject({
      reason: "limit",
    });
  });

  it("lets a sale that costs nothing through, whatever the wallet holds", () => {
    expect(decideSale(wallet({ balance: 0, dailyLimit: 0, spentToday: 0 }), 0)).toEqual({
      ok: true,
    });
  });
});

describe("what an order costs", () => {
  const lunchPlan: Cover = {
    enrolmentId: "plan-1",
    slot: "lunch",
    fromDay: "2026-11-01",
    toDay: "2026-11-30",
    weekdays: 0b0111110,
  };

  it("adds up price times quantity when no plan applies", () => {
    const priced = priceLines(
      [line({ qty: 2 }), line({ itemId: "tea", unitPrice: 100 })],
      [],
      MON,
      [],
    );
    expect(priced.total).toBe(1700);
    expect(priced.coveredSlots).toEqual([]);
    expect(priced.lines.map((one) => one.coveredQty)).toEqual([0, 0]);
  });

  it("covers one portion of a plan dish in the slot the plan is for", () => {
    const priced = priceLines([line()], [lunchPlan], MON, []);
    expect(priced.total).toBe(0);
    expect(priced.lines[0]).toMatchObject({ coveredQty: 1, enrolmentId: "plan-1", lineTotal: 0 });
    expect(priced.coveredSlots).toEqual(["lunch"]);
  });

  it("charges for the portions beyond the one the plan covers", () => {
    expect(priceLines([line({ qty: 3 })], [lunchPlan], MON, []).total).toBe(1600);
  });

  it("covers only one dish in a slot, the first plan dish in the order", () => {
    const priced = priceLines(
      [line({ itemId: "a" }), line({ itemId: "b", unitPrice: 900 })],
      [lunchPlan],
      MON,
      [],
    );
    expect(priced.lines.map((one) => one.coveredQty)).toEqual([1, 0]);
    expect(priced.total).toBe(900);
  });

  it("does not cover a dish that is not a plan meal, or a slot the plan is not for", () => {
    expect(priceLines([line({ planMeal: false })], [lunchPlan], MON, []).total).toBe(800);
    expect(priceLines([line({ slot: "snack" })], [lunchPlan], MON, []).total).toBe(800);
  });

  it("does not cover a second time in a day once the slot is used", () => {
    expect(priceLines([line()], [lunchPlan], MON, ["lunch"]).total).toBe(800);
    expect(priceLines([line()], [lunchPlan], MON, ["snack"]).total).toBe(0);
  });

  it("covers only on the plan's days and weekdays", () => {
    expect(priceLines([line()], [lunchPlan], SAT, []).total).toBe(800);
    expect(priceLines([line()], [lunchPlan], "2026-12-01", []).total).toBe(800);
    expect(priceLines([line()], [lunchPlan], "2026-10-30", []).total).toBe(800);
    expect(priceLines([line()], [lunchPlan], "2026-11-30", []).total).toBe(0);
  });

  it("covers a plan with no weekday limit on a Saturday", () => {
    expect(priceLines([line()], [{ ...lunchPlan, weekdays: null }], SAT, []).total).toBe(0);
  });

  it("gives each slot its own cover", () => {
    const covers: Cover[] = [lunchPlan, { ...lunchPlan, enrolmentId: "plan-2", slot: "breakfast" }];
    const priced = priceLines(
      [line(), line({ itemId: "porridge", slot: "breakfast", unitPrice: 300 })],
      covers,
      MON,
      [],
    );
    expect(priced.total).toBe(0);
    expect(priced.coveredSlots).toEqual(["lunch", "breakfast"]);
  });
});

describe("whether an order can be taken", () => {
  it("needs something on it", () => {
    expect(orderProblem([])).toMatch(/add something/i);
  });

  it("keeps quantities between one and the most a dish may be ordered", () => {
    expect(orderProblem([{ itemId: "a", qty: 0 }])).not.toBeNull();
    expect(orderProblem([{ itemId: "a", qty: 1.5 }])).not.toBeNull();
    expect(orderProblem([{ itemId: "a", qty: CANTEEN_LIMITS.maxQty + 1 }])).not.toBeNull();
    expect(orderProblem([{ itemId: "a", qty: CANTEEN_LIMITS.maxQty }])).toBeNull();
  });

  it("refuses a dish on two lines, which could be covered twice", () => {
    expect(
      orderProblem([
        { itemId: "a", qty: 1 },
        { itemId: "a", qty: 1 },
      ]),
    ).toMatch(/once/);
  });

  it("holds at most so many dishes", () => {
    const lines = Array.from({ length: CANTEEN_LIMITS.maxLines + 1 }, (_, index) => ({
      itemId: `item-${index}`,
      qty: 1,
    }));
    expect(orderProblem(lines)).not.toBeNull();
    expect(orderProblem(lines.slice(1))).toBeNull();
  });
});

describe("the dates of a meal plan", () => {
  const today = MON;

  it("starts today or later and ends no sooner than it starts", () => {
    expect(enrolmentProblem({ fromDay: "2026-11-02", toDay: "2026-11-02" }, today, [])).toBeNull();
    expect(enrolmentProblem({ fromDay: "2026-11-01", toDay: "2026-11-30" }, today, [])).toMatch(
      /passed/,
    );
    expect(enrolmentProblem({ fromDay: "2026-11-10", toDay: "2026-11-09" }, today, [])).toMatch(
      /before/,
    );
    expect(enrolmentProblem({ fromDay: "nope", toDay: "2026-11-09" }, today, [])).not.toBeNull();
  });

  it("runs for at most so many days", () => {
    expect(enrolmentProblem({ fromDay: "2026-11-02", toDay: "2027-12-06" }, today, [])).toBeNull();
    expect(enrolmentProblem({ fromDay: "2026-11-02", toDay: "2027-12-07" }, today, [])).toMatch(
      /at most/,
    );
  });

  it("does not overlap another plan for the same meal, not even by a day", () => {
    const other = { fromDay: "2026-11-10", toDay: "2026-11-20" };
    expect(
      enrolmentProblem({ fromDay: "2026-11-20", toDay: "2026-11-25" }, today, [other]),
    ).toMatch(/already/);
    expect(
      enrolmentProblem({ fromDay: "2026-11-21", toDay: "2026-11-25" }, today, [other]),
    ).toBeNull();
    expect(
      enrolmentProblem({ fromDay: "2026-11-05", toDay: "2026-11-10" }, today, [other]),
    ).toMatch(/already/);
    expect(periodsOverlap(other, { fromDay: "2026-11-12", toDay: "2026-11-13" })).toBe(true);
  });

  it("tells where a plan stands", () => {
    const run = { fromDay: "2026-11-10", toDay: "2026-11-20", status: "active" as const };
    expect(enrolmentState(run, "2026-11-09")).toBe("upcoming");
    expect(enrolmentState(run, "2026-11-10")).toBe("running");
    expect(enrolmentState(run, "2026-11-20")).toBe("running");
    expect(enrolmentState(run, "2026-11-21")).toBe("ended");
    expect(enrolmentState({ ...run, status: "cancelled" }, "2026-11-15")).toBe("cancelled");
  });
});
