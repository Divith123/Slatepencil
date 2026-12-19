// @vitest-environment node
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { beforeAll, describe, expect, it, vi } from "vitest";

import { lookupPostal } from "./postal";

vi.mock("@countrystatecity/countries-browser", () => ({
  getStatesOfCountry: async () => [{ iso2: "KA", name: "Karnataka" }],
}));

const DATA = new URL("../../../../../../api/services/api/src/reference/data/", import.meta.url);
const INDEX = JSON.parse(readFileSync(new URL("index.json", DATA), "utf8")) as Record<
  string,
  [number, number]
>;
const PACK = readFileSync(new URL("reference.pack", DATA));

describe("a postal code lookup", () => {
  beforeAll(() => {
    vi.stubGlobal("fetch", async (path: string) => {
      const range = INDEX[path.replace(/^\/reference\//, "")];
      if (!range) return new Response(null, { status: 404 });
      const [offset, length] = range;
      return new Response(gunzipSync(PACK.subarray(offset, offset + length)), { status: 200 });
    });
  });

  it("resolves a listed code to its state and locality", async () => {
    const body = await lookupPostal("IN", "560001");
    expect(body).toMatchObject({ supported: true, match: "exact", stateCode: "KA" });
    expect(body.stateName).toBe("Karnataka");
    expect(body.city).toBeTruthy();
  });

  it("says a code of the listed shape that is not listed does not exist", async () => {
    expect(await lookupPostal("IN", "999999")).toMatchObject({ supported: true, match: "none" });
  });

  it.each([
    ["IN", "5600011"],
    ["IN", "56000"],
    ["US", "100011234"],
  ])(
    "does not read %s %s, a code with a character too many or too few, as an area",
    async (c, code) => {
      expect((await lookupPostal(c, code)).match).toBe("none");
    },
  );

  it("ignores how a code is spaced or hyphenated", async () => {
    expect((await lookupPostal("BR", "69900000")).match).toBe("exact");
    expect((await lookupPostal("SE", "11120")).match).toBe("exact");
    expect((await lookupPostal("PL", "00-001")).match).toBe("exact");
  });

  it.each([
    ["GB", "SW1A 1AA"],
    ["CA", "K1A 0B1"],
    ["NL", "1012 AB"],
    ["US", "10001-1234"],
  ])("matches the area of %s %s without claiming the code", async (c, code) => {
    const body = await lookupPostal(c, code);
    expect(body.match).toBe("area");
    expect(body.city).toBeNull();
  });

  it("stays silent for a country with no postal codes", async () => {
    expect(await lookupPostal("AE", "00000")).toEqual({ supported: false });
  });
});
