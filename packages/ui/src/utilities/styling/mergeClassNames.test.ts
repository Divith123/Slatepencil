import { describe, expect, test } from "vitest";

import { mergeClassNames } from "./mergeClassNames";

describe("mergeClassNames", () => {
  test("joins a base class with a consumer string", () => {
    expect(mergeClassNames("btn", "btn--primary")({})).toBe("btn btn--primary");
  });

  test("invokes a consumer function with the component state", () => {
    const merge = mergeClassNames<{ isActive: boolean }>("btn", (state) =>
      state.isActive ? "btn--active" : undefined,
    );
    expect(merge({ isActive: true })).toBe("btn btn--active");
    expect(merge({ isActive: false })).toBe("btn");
  });

  test("ignores undefined consumer class names", () => {
    expect(mergeClassNames("btn", undefined)({})).toBe("btn");
    expect(mergeClassNames("btn", () => undefined)({})).toBe("btn");
  });
});
