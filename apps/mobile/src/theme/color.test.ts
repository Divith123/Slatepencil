import { describe, expect, test } from "vitest";

import { withAlpha } from "./color";

describe("withAlpha", () => {
  test("writes the alpha after the colour", () => {
    expect(withAlpha("#ffffff", 0.7)).toBe("#ffffffb3");
    expect(withAlpha("#006ae3", 0.25)).toBe("#006ae340");
  });

  test("keeps the alpha inside 0 and 1 and replaces an existing one", () => {
    expect(withAlpha("#ffffff", 2)).toBe("#ffffffff");
    expect(withAlpha("#ffffff80", 0)).toBe("#ffffff00");
  });
});
