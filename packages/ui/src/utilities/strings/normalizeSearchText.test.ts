import { describe, expect, test } from "vitest";

import { normalizeSearchText } from "./normalizeSearchText";

describe("normalizeSearchText", () => {
  test("returns an empty string for null, undefined and blank input", () => {
    expect(normalizeSearchText(null)).toBe("");
    expect(normalizeSearchText(undefined)).toBe("");
    expect(normalizeSearchText("")).toBe("");
  });

  test("lowercases and strips Latin diacritics", () => {
    expect(normalizeSearchText("HÉLLO")).toBe("hello");
    expect(normalizeSearchText("Ångström")).toBe("angstrom");
    expect(normalizeSearchText("résumé")).toBe("resume");
  });

  test("applies search letter replacements", () => {
    expect(normalizeSearchText("Straße")).toBe("strasse");
    expect(normalizeSearchText("Ærø")).toBe("aero");
    expect(normalizeSearchText("Łódź")).toBe("lodz");
  });

  test("normalizes Cyrillic stress accents while keeping diaeresis letters", () => {
    expect(normalizeSearchText("Ёлка")).toBe("елка");
    expect(normalizeSearchText("вёлка")).toBe("велка");
  });

  test("is idempotent", () => {
    const once = normalizeSearchText("Ångström — Ёлка");
    expect(normalizeSearchText(once)).toBe(once);
  });
});
