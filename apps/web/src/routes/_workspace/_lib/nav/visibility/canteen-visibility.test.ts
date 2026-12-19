import { describe, expect, it } from "vitest";

import { rows } from "../test-helpers";

/**
 * Who sees the Canteen in the sidebar. What each role holds is written out here from the API's
 * access policy (`route-policy.inventory.json`), so a change to who may use the canteen has to be
 * made in both places, on purpose.
 */
const HELD: Record<string, readonly string[]> = {
  owner: ["canteen.view", "canteen.edit", "menus.view", "wallets.view", "diets.view"],
  admin: ["canteen.view", "canteen.edit", "menus.view", "wallets.view", "diets.view"],
  canteen: ["canteen.view", "canteen.edit", "menus.view"],
  accountant: ["canteen.view", "wallets.view", "wallets.edit"],
  "front-desk": [],
  gate: [],
  teacher: [],
  staff: [],
};

const seesCanteen = (role: string, type: "school" | "training" = "school", caps: string[] = []) =>
  rows(
    type,
    "",
    "daily",
    caps,
    (permission) => HELD[role]?.includes(permission) ?? false,
    false,
  ).some((entry) => entry.label === (type === "training" ? "Meals" : "Canteen"));

describe("who sees the Canteen in the sidebar", () => {
  it.each(["owner", "admin", "canteen", "accountant"])("shows it to %s", (role) => {
    expect(seesCanteen(role)).toBe(true);
  });

  it.each(["front-desk", "gate", "teacher", "staff"])("keeps it from %s", (role) => {
    expect(seesCanteen(role)).toBe(false);
  });

  it("opens the counter the row points at", () => {
    const row = rows("school", "", "daily").find((entry) => entry.label === "Canteen");
    expect(row).toMatchObject({ href: "/canteen" });
  });

  it("leaves it out of a training centre until it says it serves meals", () => {
    expect(seesCanteen("owner", "training")).toBe(false);
    expect(seesCanteen("owner", "training", ["meals"])).toBe(true);
  });
});
