import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { rememberOnboardingCelebration, takeOnboardingCelebration } from "./onboarding-celebration";

function memoryStorage() {
  const values = new Map<string, string>();
  return {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => values.set(key, value),
    removeItem: (key: string) => values.delete(key),
  };
}

describe("first institution celebration", () => {
  beforeEach(() => {
    vi.stubGlobal("localStorage", memoryStorage());
    vi.stubGlobal("sessionStorage", memoryStorage());
  });
  afterEach(() => vi.unstubAllGlobals());

  it("keeps ordinary dashboard visits silent", () => {
    expect(takeOnboardingCelebration("owner", "school")).toBe(false);
  });

  it("consumes the first institution milestone once, including after a refresh", () => {
    rememberOnboardingCelebration("owner", "school", "first");
    expect(takeOnboardingCelebration("owner", "school")).toBe(true);
    expect(takeOnboardingCelebration("owner", "school")).toBe(false);
    rememberOnboardingCelebration("owner", "school", "first");
    expect(takeOnboardingCelebration("owner", "school")).toBe(false);
  });

  it("does not celebrate an additional institution", () => {
    rememberOnboardingCelebration("owner", "second-school", "add");
    expect(takeOnboardingCelebration("owner", "second-school")).toBe(false);
  });

  it("waits for the matching user and institution", () => {
    rememberOnboardingCelebration("owner", "school", "first");
    expect(takeOnboardingCelebration("other-user", "school")).toBe(false);
    expect(takeOnboardingCelebration("owner", "other-school")).toBe(false);
    expect(takeOnboardingCelebration("owner", "school")).toBe(true);
  });

  it("does not block onboarding or repeat effects when storage is unavailable", () => {
    vi.stubGlobal("sessionStorage", {
      getItem() {
        throw new DOMException("Storage blocked", "SecurityError");
      },
      setItem() {
        throw new DOMException("Storage blocked", "SecurityError");
      },
    });
    expect(() => rememberOnboardingCelebration("owner", "school", "first")).not.toThrow();
    expect(takeOnboardingCelebration("owner", "school")).toBe(false);
  });
});
