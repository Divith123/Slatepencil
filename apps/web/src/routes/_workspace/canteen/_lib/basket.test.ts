import { describe, expect, it } from "vitest";

import type { ItemDto, PupilDto } from "@/lib/domain/canteen";

import { basketLines, priceBasket, soldOut, unfitReason, withQty } from "./basket";

const item = (over: Partial<ItemDto> = {}): ItemDto => ({
  id: "thali",
  name: "Thali",
  slot: "lunch",
  price: 900,
  allergens: [],
  diets: [],
  checked: true,
  planMeal: false,
  weekdays: null,
  stock: null,
  available: true,
  retired: false,
  ...over,
});

const pupil = (over: Partial<PupilDto> = {}): PupilDto => ({
  studentId: "s1",
  name: "Asha Rao",
  admissionNumber: "A-1",
  className: "5A",
  balance: 5_000,
  dailyLimit: null,
  spentToday: 0,
  allergens: [],
  diets: [],
  coveredToday: [],
  ...over,
});

describe("the basket", () => {
  it("sets a dish to a number of portions, and takes it out at none", () => {
    const one = withQty({}, "a", 2);
    expect(one).toEqual({ a: 2 });
    expect(withQty(one, "b", 1)).toEqual({ a: 2, b: 1 });
    expect(withQty(one, "a", 0)).toEqual({});
    expect(withQty({}, "a", -1)).toEqual({});
  });

  it("lists only the dishes in it, in the order of the menu", () => {
    const items = [item({ id: "a", name: "A" }), item({ id: "b", name: "B" }), item({ id: "c" })];
    expect(basketLines({ b: 1, a: 3 }, items).map((line) => [line.itemId, line.qty])).toEqual([
      ["a", 3],
      ["b", 1],
    ]);
  });

  it("prices what is in it, and takes off the meal a plan has paid for", () => {
    const items = [item({ planMeal: true })];
    expect(priceBasket({ thali: 2 }, items, pupil(), "2026-11-02").total).toBe(1_800);
    expect(
      priceBasket({ thali: 2 }, items, pupil({ coveredToday: ["lunch"] }), "2026-11-02").total,
    ).toBe(900);
    expect(priceBasket({}, items, pupil(), "2026-11-02").total).toBe(0);
  });
});

describe("whether a dish can be sold to a student", () => {
  it("says why not, as the server would", () => {
    const peanut = item({ name: "Peanut slice", allergens: ["peanuts"] });
    expect(unfitReason(pupil({ allergens: ["peanuts"] }), peanut)).toBe(
      "Peanut slice contains peanuts.",
    );
    expect(unfitReason(pupil(), peanut)).toBeNull();
  });

  it("does not trust a dish nobody has checked", () => {
    expect(unfitReason(pupil({ diets: ["vegan"] }), item({ checked: false }))).toBe(
      "Thali has not had its ingredients checked.",
    );
  });

  it("asks that a dish meet the diet", () => {
    expect(unfitReason(pupil({ diets: ["vegan"] }), item())).toBe("Thali is not vegan.");
    expect(unfitReason(pupil({ diets: ["vegan"] }), item({ diets: ["vegan"] }))).toBeNull();
  });
});

describe("running out", () => {
  it("is only for dishes that are counted", () => {
    expect(soldOut(item())).toBe(false);
    expect(soldOut(item({ stock: 0 }))).toBe(true);
    expect(soldOut(item({ stock: 3 }))).toBe(false);
  });
});
