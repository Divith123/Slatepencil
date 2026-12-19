import { describe, expect, it } from "vitest";

import {
  INTEGRATION_LIMITS,
  addDays,
  clientProblems,
  retryDelayMinutes,
  successRate,
  webhookProblems,
  type ClientInput,
  type WebhookInput,
} from "./index.js";

const today = "2026-11-04";
const client = (over: Partial<ClientInput> = {}): ClientInput => ({
  name: "Library system",
  description: "",
  scopes: ["students.read"],
  expiresOn: null,
  ownerId: null,
  ...over,
});
const hook = (over: Partial<WebhookInput> = {}): WebhookInput => ({
  name: "Accounts system",
  url: "https://example.com/hooks/slatepencil",
  events: ["payment.recorded"],
  ownerId: null,
  ...over,
});

describe("a key being made", () => {
  it("accepts a named key with something to read", () => {
    expect(clientProblems(client(), today)).toEqual([]);
  });

  it("needs a name and at least one thing to read", () => {
    expect(clientProblems(client({ name: " ", scopes: [] }), today)).toEqual([
      "Give the key a name, such as the system that will use it.",
      "Choose what the key may read.",
    ]);
  });

  it("refuses an unknown or repeated thing to read", () => {
    expect(clientProblems(client({ scopes: ["students.read", "students.read"] }), today)).toContain(
      "The same thing to read is chosen twice.",
    );
    expect(clientProblems(client({ scopes: ["everything.write" as never] }), today)).toContain(
      "One of those things to read does not exist.",
    );
  });

  it("limits how long a key lasts", () => {
    expect(clientProblems(client({ expiresOn: "2026-11-03" }), today)).toContain(
      "Choose today or a later day for the key to end.",
    );
    expect(clientProblems(client({ expiresOn: today }), today)).toEqual([]);
    expect(
      clientProblems(client({ expiresOn: addDays(today, INTEGRATION_LIMITS.keyDaysMax) }), today),
    ).toEqual([]);
    expect(
      clientProblems(
        client({ expiresOn: addDays(today, INTEGRATION_LIMITS.keyDaysMax + 1) }),
        today,
      ),
    ).toContain("A key can last two years at the most. Rotate it before then.");
    expect(clientProblems(client({ expiresOn: "soon" }), today)).toContain(
      "Choose the last day the key works.",
    );
  });
});

describe("a webhook being made", () => {
  const secure = { allowInsecure: false };

  it("accepts an https address and an event", () => {
    expect(webhookProblems(hook(), secure)).toEqual([]);
  });

  it("needs a name, an address and an event", () => {
    expect(webhookProblems(hook({ name: "", url: "", events: [] }), secure)).toEqual([
      "Give the webhook a name, such as the system that receives it.",
      "Choose what it is told about.",
      "Enter the address it is sent to.",
    ]);
  });

  it("insists on https, except where it is allowed for trying things out", () => {
    const plain = hook({ url: "http://example.com/hooks" });
    expect(webhookProblems(plain, secure)[0]).toMatch(/https:\/\//);
    expect(webhookProblems(plain, { allowInsecure: true })).toEqual([]);
    expect(
      webhookProblems(hook({ url: "ftp://example.com/x" }), { allowInsecure: true })[0],
    ).toMatch(/https:\/\//);
  });

  it("refuses an address that is not one, or that carries a password", () => {
    expect(webhookProblems(hook({ url: "example.com" }), secure)[0]).toMatch(/full address/);
    expect(webhookProblems(hook({ url: "https://user:pass@example.com/" }), secure)[0]).toMatch(
      /user name and password/,
    );
    expect(webhookProblems(hook({ url: "https://example.com/#top" }), secure)[0]).toMatch(/# part/);
  });

  it("refuses an unknown or repeated event", () => {
    expect(webhookProblems(hook({ events: ["student.exploded" as never] }), secure)).toContain(
      "One of those events does not exist.",
    );
    expect(
      webhookProblems(hook({ events: ["payment.recorded", "payment.recorded"] }), secure),
    ).toContain("The same event is chosen twice.");
  });
});

describe("trying a delivery again", () => {
  it("waits longer each time and gives up after the last attempt", () => {
    const delays = [1, 2, 3, 4, 5].map(retryDelayMinutes);
    expect(delays).toEqual([1, 5, 30, 120, 360]);
    expect(delays.every((one, index, all) => index === 0 || one! > all[index - 1]!)).toBe(true);
    expect(retryDelayMinutes(INTEGRATION_LIMITS.attempts)).toBeNull();
    expect(retryDelayMinutes(0)).toBeNull();
  });
});

describe("the share delivered", () => {
  it("counts only what finished", () => {
    expect(successRate(9, 1)).toBe(90);
    expect(successRate(0, 0)).toBeNull();
    expect(successRate(0, 4)).toBe(0);
    expect(successRate(2, 1)).toBe(67);
  });
});
