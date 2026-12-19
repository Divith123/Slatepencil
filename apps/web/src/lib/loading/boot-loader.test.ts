import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { finishBootLoader } from "./boot-loader";
import { FINISH_HOLD_MS } from "./loading-progress";

function mount(opacity: string) {
  document.body.innerHTML = `<div id="boot-loader" style="opacity:${opacity}"></div>`;
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = "";
});

describe("finishBootLoader", () => {
  it("does nothing when the page has no loader", () => {
    document.body.innerHTML = "";
    expect(() => finishBootLoader()).not.toThrow();
  });

  it("removes a loader that was never shown, at once", () => {
    mount("0");
    finishBootLoader();
    expect(document.getElementById("boot-loader")).toBeNull();
  });

  it("fills a shown loader to 100%, rests, fades and removes it", () => {
    mount("1");
    finishBootLoader();
    const boot = document.getElementById("boot-loader");
    expect(boot?.hasAttribute("data-done")).toBe(true);
    expect(boot?.hasAttribute("data-leaving")).toBe(false);
    vi.advanceTimersByTime(FINISH_HOLD_MS);
    expect(boot?.hasAttribute("data-leaving")).toBe(true);
    expect(document.getElementById("boot-loader")).not.toBeNull();
    vi.advanceTimersByTime(200);
    expect(document.getElementById("boot-loader")).toBeNull();
  });
});
