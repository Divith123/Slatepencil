import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useLookup } from "./lookup";

const never = () => new Promise<string[]>(() => undefined);

describe("useLookup", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("waits for a pause in typing and then shows the answer", async () => {
    const lookup = vi.fn(async (search: string) => [`${search}!`]);
    const { result, rerender } = renderHook(({ search }) => useLookup(search, lookup, []), {
      initialProps: { search: "a" },
    });
    rerender({ search: "ab" });
    await act(() => vi.advanceTimersByTimeAsync(150));
    expect(lookup).not.toHaveBeenCalled();
    await act(() => vi.advanceTimersByTimeAsync(100));
    expect(lookup).toHaveBeenCalledTimes(1);
    expect(lookup).toHaveBeenCalledWith("ab", expect.any(AbortSignal));
    expect(result.current).toEqual(["ab!"]);
  });

  it("cancels the search still in flight when the text changes, and drops its answer", async () => {
    let signalOfFirst: AbortSignal | undefined;
    const lateAnswers: ((found: string[]) => void)[] = [];
    const lookup = vi.fn((search: string, signal: AbortSignal) => {
      if (search === "a") {
        signalOfFirst = signal;
        return new Promise<string[]>((resolve) => lateAnswers.push(resolve));
      }
      return Promise.resolve(["second"]);
    });
    const { result, rerender } = renderHook(({ search }) => useLookup(search, lookup, []), {
      initialProps: { search: "a" },
    });
    await act(() => vi.advanceTimersByTimeAsync(200));
    rerender({ search: "b" });
    expect(signalOfFirst?.aborted).toBe(true);
    await act(() => vi.advanceTimersByTimeAsync(200));
    expect(result.current).toEqual(["second"]);
    await act(async () => lateAnswers[0]?.(["late"]));
    expect(result.current).toEqual(["second"]);
  });

  it("keeps the last results when a lookup fails", async () => {
    const lookup = vi
      .fn<(search: string) => Promise<string[]>>()
      .mockResolvedValueOnce(["kept"])
      .mockRejectedValueOnce(new Error("offline"));
    const { result, rerender } = renderHook(({ search }) => useLookup(search, lookup, []), {
      initialProps: { search: "a" },
    });
    await act(() => vi.advanceTimersByTimeAsync(200));
    rerender({ search: "b" });
    await act(() => vi.advanceTimersByTimeAsync(200));
    expect(lookup).toHaveBeenCalledTimes(2);
    expect(result.current).toEqual(["kept"]);
  });

  it("asks nothing while it is not enabled", async () => {
    const lookup = vi.fn(never);
    renderHook(() => useLookup("a", lookup, [], false));
    await act(() => vi.advanceTimersByTimeAsync(1000));
    expect(lookup).not.toHaveBeenCalled();
  });
});
