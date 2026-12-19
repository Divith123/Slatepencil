import { expect, test } from "vitest";

import { resolveLocale, SOURCE_LOCALE } from "./index";

test("keeps the preferred locale's region and number system", () => {
  expect(resolveLocale(["HI-in-u-nu-deva", "en-GB"])).toBe("hi-IN-u-nu-deva");
  expect(resolveLocale(["en-GB", "en-IN"])).toBe("en-GB");
});

test("tries later preferences and falls back through unsupported locales", () => {
  expect(resolveLocale(["bad_tag", "qaa-AA", "ta-IN"])).toBe("ta-IN");
  expect(resolveLocale(["bad_tag", "qaa-AA"])).toBe(SOURCE_LOCALE);
  expect(resolveLocale([])).toBe(SOURCE_LOCALE);
});
