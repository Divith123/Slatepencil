import { describe, expect, test } from "vitest";

import { capabilityState, STATE_COPY, type PermissionFacts } from "./lifecycle";

const facts = (extra: Partial<PermissionFacts> = {}): PermissionFacts => ({
  supported: true,
  granted: true,
  whenInUseOnly: false,
  taskScheduled: false,
  running: false,
  throttled: false,
  ended: false,
  ...extra,
});

describe("where a native capability really is", () => {
  test("no hardware and no permission come first", () => {
    expect(capabilityState(facts({ supported: false, granted: false }))).toBe("not_supported");
    expect(capabilityState(facts({ granted: false }))).toBe("permission_denied");
  });

  test("a force quit or reboot is terminated, not suspended", () => {
    expect(capabilityState(facts({ ended: true, running: true }))).toBe("terminated");
  });

  test("a throttled capability says so even if it is running", () => {
    expect(capabilityState(facts({ throttled: true, running: true }))).toBe("system_throttled");
  });

  test("when-in-use permission never reads as active or scheduled in the background", () => {
    expect(capabilityState(facts({ whenInUseOnly: true, running: true }))).toBe("foreground_only");
    expect(capabilityState(facts({ whenInUseOnly: true, taskScheduled: true }))).toBe(
      "foreground_only",
    );
  });

  test("running, scheduled and paused are told apart", () => {
    expect(capabilityState(facts({ running: true }))).toBe("active");
    expect(capabilityState(facts({ taskScheduled: true }))).toBe("scheduled");
    expect(capabilityState(facts())).toBe("suspended");
  });

  test("no state promises tracking after the app is closed", () => {
    for (const text of Object.values(STATE_COPY))
      expect(text.toLowerCase()).not.toContain("always");
  });
});
