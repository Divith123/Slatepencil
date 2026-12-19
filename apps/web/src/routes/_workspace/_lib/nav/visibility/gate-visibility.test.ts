import { describe, expect, it } from "vitest";

import { rows } from "../test-helpers";

/**
 * Who sees the Gate in the sidebar. What each role holds is written out here from the API's access
 * policy (`route-policy.inventory.json`), so a change to who may use the gate has to be made in
 * both places, on purpose.
 */
const HELD: Record<string, readonly string[]> = {
  owner: ["gate.view", "gate.edit", "pickups.view", "pickups.edit"],
  admin: ["gate.view", "gate.edit", "pickups.view", "pickups.edit"],
  "front-desk": ["gate.view", "gate.edit"],
  gate: ["gate.view", "gate.edit"],
  teacher: [],
  accountant: [],
  staff: [],
};

const seesGate = (role: string, type: "school" | "training" = "school", caps: string[] = []) =>
  rows(
    type,
    "",
    "daily",
    caps,
    (permission) => HELD[role]?.includes(permission) ?? false,
    false,
  ).some((entry) => entry.label === "Gate & visitors");

describe("who sees the Gate in the sidebar", () => {
  it.each(["owner", "admin", "front-desk", "gate"])("shows it to %s", (role) => {
    expect(seesGate(role)).toBe(true);
  });

  it.each(["teacher", "accountant", "staff"])("keeps it from %s", (role) => {
    expect(seesGate(role)).toBe(false);
  });

  it("opens the page the row points at, and not the safeguarding page", () => {
    const row = rows("school", "", "daily").find((entry) => entry.label === "Gate & visitors");
    expect(row).toMatchObject({ href: "/gate" });
  });

  it("leaves it out of a training centre until it says it has a gate", () => {
    expect(seesGate("owner", "training")).toBe(false);
    expect(seesGate("owner", "training", ["gate"])).toBe(true);
  });
});
