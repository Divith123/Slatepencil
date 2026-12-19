import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { FINISH_HOLD_MS, SHOW_AFTER_MS } from "./loading-progress";
import { useLoader } from "./use-loader";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms));
const render = (busy: boolean) =>
  renderHook(({ busy: b }) => useLoader(b), { initialProps: { busy } });

describe("useLoader", () => {
  it("shows nothing for a load that ends before the delay", () => {
    const { result, rerender } = render(true);
    wait(SHOW_AFTER_MS - 100);
    expect(result.current.phase).toBe("hidden");
    rerender({ busy: false });
    wait(FINISH_HOLD_MS * 2);
    expect(result.current.phase).toBe("hidden");
  });

  it("appears at 0 after the delay and climbs", () => {
    const { result } = render(true);
    wait(SHOW_AFTER_MS);
    expect(result.current).toEqual({ phase: "loading", value: 0 });
    wait(2000);
    expect(result.current.value).toBeGreaterThan(30);
    expect(result.current.value).toBeLessThan(92 + 1);
  });

  it("rests at 100 when the load ends, then hides", () => {
    const { result, rerender } = render(true);
    wait(SHOW_AFTER_MS + 500);
    rerender({ busy: false });
    expect(result.current).toEqual({ phase: "finishing", value: 100 });
    wait(FINISH_HOLD_MS);
    expect(result.current.phase).toBe("hidden");
  });

  it("counts the delay again for the next load", () => {
    const { result, rerender } = render(true);
    wait(SHOW_AFTER_MS);
    rerender({ busy: false });
    wait(FINISH_HOLD_MS);
    rerender({ busy: true });
    wait(SHOW_AFTER_MS - 100);
    expect(result.current.phase).toBe("hidden");
  });
});
