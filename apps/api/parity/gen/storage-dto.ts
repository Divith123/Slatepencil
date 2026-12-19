// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/storage-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
//
// The upload body (`storage/dto/storage.dto.ts`) run through the legacy validation pipe on seeded
// input, with the data URLs a browser sends and the ones that go over the limit.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { UploadBody } = await import("../legacy/src/storage/dto/storage.dto.ts");

const pipe = requestValidation();

const dataUrl = (r: Rng): unknown =>
  r.pick([
    "data:image/png;base64,iVBORw0KGgo=",
    "data:image/svg+xml,%3Csvg%2F%3E",
    "",
    " ",
    { $repeat: ["x", 14_999_999] },
    { $repeat: ["x", 15_000_000] },
    { $repeat: ["x", 15_000_001] },
    { $repeat: ["😀", 7_500_000] },
    { $repeat: ["😀", 7_500_001] },
    null,
    5,
    0,
    true,
    {},
    [],
    ["data:image/png;base64,AA"],
  ]);
const folder = (r: Rng): unknown =>
  r.pick([
    "logos",
    "../etc",
    "",
    " ",
    "x".repeat(60),
    "x".repeat(61),
    "😀".repeat(60),
    "😀".repeat(61),
    null,
    5,
    true,
    {},
    [],
  ]);
/** A long text is described by what it repeats, so the fixture stays small. */
const expand = (value: unknown): unknown =>
  typeof value === "object" && value !== null && "$repeat" in value
    ? (value.$repeat as [string, number])[0].repeat((value.$repeat as [string, number])[1])
    : value;
/** A kept text over 100 units is described by its length and its first characters. */
const shrink = (value: unknown): unknown => {
  if (typeof value === "string" && value.length > 100) {
    return { $len: value.length, $head: Array.from(value).slice(0, 8).join("") };
  }
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, shrink(v)]));
  }
  return value;
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "storage_dto",
  "legacy/src/storage/dto/storage.dto.ts",
  (r) => {
    if (r.chance(0.06)) return { body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    if (r.chance(0.85)) body.dataUrl = dataUrl(r);
    if (r.chance(0.5)) body.folder = folder(r);
    if (r.chance(0.1)) body.unknown = "x";
    return { body };
  },
  async (input) => {
    try {
      const sent = input.body as Record<string, unknown> | null;
      const body =
        sent !== null && typeof sent === "object" && !Array.isArray(sent)
          ? Object.fromEntries(Object.entries(sent).map(([k, v]) => [k, expand(v)]))
          : sent;
      const value = await pipe.transform(body, { type: "body", metatype: UploadBody });
      return { ok: shrink(JSON.parse(JSON.stringify(value ?? null))) };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  400,
);
