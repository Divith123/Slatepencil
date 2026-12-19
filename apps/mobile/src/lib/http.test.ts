import { describe, expect, test } from "vitest";

import { isTransient, parseProblem, retryDelay } from "./http";

describe("problem details", () => {
  test("reads the code, the words and the trace id", () => {
    expect(
      parseProblem(409, { code: "cursor_invalid", detail: "Start again.", traceId: "t1" }),
    ).toEqual({
      status: 409,
      code: "cursor_invalid",
      detail: "Start again.",
      traceId: "t1",
    });
  });

  test("falls back to the legacy message and then to a plain sentence", () => {
    expect(parseProblem(400, { message: "Say why." }).detail).toBe("Say why.");
    expect(parseProblem(500, null).detail).toBe("The request could not be completed.");
    expect(parseProblem(500, "<html>").code).toBeNull();
  });
});

describe("retrying", () => {
  test("only a restarting server is retried, never a refusal", () => {
    expect([502, 503, 504].every(isTransient)).toBe(true);
    expect([400, 401, 403, 404, 409, 500].some(isTransient)).toBe(false);
  });

  test("backs off exponentially with jitter and a ceiling", () => {
    expect(retryDelay(0, () => 0.5)).toBe(300);
    expect(retryDelay(2, () => 0.5)).toBe(1200);
    expect(retryDelay(40, () => 0.5)).toBe(9600);
    expect(retryDelay(0, () => 0)).toBeLessThan(retryDelay(0, () => 1));
  });
});
