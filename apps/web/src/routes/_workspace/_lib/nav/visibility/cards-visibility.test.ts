import { describe, expect, it } from "vitest";

import { rows } from "../test-helpers";

/**
 * Who sees the ID cards in the sidebar. The row is there for anyone who may scan a card, which
 * includes the officer at a door who may do nothing else with them. What each role holds is
 * written out here from the API's access policy (`route-policy.inventory.json`), so a change to who
 * may use the cards has to be made in both places, on purpose.
 */
const HELD: Record<string, readonly string[]> = {
  owner: ["cards.view", "cards.edit", "scans.view", "scans.edit"],
  admin: ["cards.view", "cards.edit", "scans.view", "scans.edit"],
  "front-desk": ["cards.view", "cards.edit", "scans.view", "scans.edit"],
  gate: ["scans.view", "scans.edit"],
  teacher: [],
  accountant: [],
  canteen: [],
  staff: [],
};

const seesCards = (role: string, type: "school" | "training" = "school", caps: string[] = []) =>
  rows(
    type,
    "",
    "daily",
    caps,
    (permission) => HELD[role]?.includes(permission) ?? false,
    false,
  ).some((entry) => entry.label === "ID cards");

describe("who sees the ID cards in the sidebar", () => {
  it.each(["owner", "admin", "front-desk", "gate"])("shows it to %s", (role) => {
    expect(seesCards(role)).toBe(true);
  });

  it.each(["teacher", "accountant", "canteen", "staff"])("keeps it from %s", (role) => {
    expect(seesCards(role)).toBe(false);
  });

  it("opens the cards the row points at", () => {
    const row = rows("school", "", "daily").find((entry) => entry.label === "ID cards");
    expect(row).toMatchObject({ href: "/cards" });
  });

  it("leaves it out of a training centre until it says it has a gate", () => {
    expect(seesCards("owner", "training")).toBe(false);
    expect(seesCards("owner", "training", ["gate"])).toBe(true);
  });
});
