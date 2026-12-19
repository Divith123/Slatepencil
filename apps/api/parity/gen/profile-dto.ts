// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/profile-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
//
// The one body of the profile routes, `PictureBody`. A text longer than the 2,000,000 characters the
// body may hold is written into the fixture as `{"$repeat": "x", "times": n}` and built again where
// it is read, so the fixture stays small; the test expands it the same way.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { PictureBody } = await import("../legacy/src/profile/dto/profile.dto.ts");

const pipe = requestValidation();

type Marker = { $repeat: string; times: number };
const isMarker = (v: unknown): v is Marker =>
  typeof v === "object" && v !== null && "$repeat" in v && "times" in v;
const expand = (v: unknown): unknown => (isMarker(v) ? v.$repeat.repeat(v.times) : v);

const dataUrls = (r: Rng): unknown =>
  r.pick([
    "data:image/png;base64,iVBORw0KGgo=",
    "data:image/jpeg;base64,/9j/4AAQ",
    "",
    " ",
    "x",
    "  data:image/png;base64,AAAA  ",
    "😀".repeat(1000),
    { $repeat: "x", times: 2_000_001 },
    { $repeat: "😀", times: 2_000_001 },
    5,
    0,
    null,
    true,
    false,
    {},
    [],
    ["data:image/png;base64,AAAA"],
  ]);

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "profile_dto",
  "legacy/src/profile/dto/profile.dto.ts",
  (r) => {
    if (r.chance(0.06)) return { body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    if (r.chance(0.8)) body.dataUrl = dataUrls(r);
    if (r.chance(0.2)) body.unknown = "x";
    return { body };
  },
  async (input) => {
    const body =
      input.body !== null && typeof input.body === "object" && !Array.isArray(input.body)
        ? Object.fromEntries(Object.entries(input.body).map(([k, v]) => [k, expand(v)]))
        : input.body;
    try {
      const value = await pipe.transform(body, { type: "body", metatype: PictureBody });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  300,
);
