import { describe, expect, it } from "vitest";
import { SECURITY_EVENT_KINDS, SECURITY_LOG_LIMIT } from "./security.js";

describe("the security log", () => {
  it("names each kind of change once, as a dotted noun and verb", () => {
    expect(new Set(SECURITY_EVENT_KINDS).size).toBe(SECURITY_EVENT_KINDS.length);
    for (const kind of SECURITY_EVENT_KINDS) expect(kind).toMatch(/^[a-z]+\.[a-z-]+$/);
  });

  it("returns a bounded page", () => {
    expect(SECURITY_LOG_LIMIT).toBeGreaterThan(0);
    expect(SECURITY_LOG_LIMIT).toBeLessThanOrEqual(200);
  });
});
