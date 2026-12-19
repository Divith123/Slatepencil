// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/email-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
//
// The development inbox's query string (`email/dto/dev-mail.dto.ts`) run through the legacy
// validation pipe on seeded input.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { DevMailQueryDto } = await import("../legacy/src/email/dto/dev-mail.dto.ts");

const pipe = requestValidation();

const addresses = (r: Rng): string =>
  r.pick([
    "asha@example.test",
    " asha@example.test ",
    "ASHA@Example.Test",
    "",
    " ",
    `${"x".repeat(240)}@example.test`,
    "x".repeat(254),
    "x".repeat(255),
    "😀".repeat(127),
    "😀".repeat(128),
    "a b",
  ]);

await writeFixtureAsync(
  "email_dto",
  "legacy/src/email/dto/dev-mail.dto.ts",
  (r) => {
    const query: Record<string, unknown> = {};
    if (r.chance(0.85)) query.email = addresses(r);
    if (r.chance(0.1)) query.unknown = "x";
    return { body: query };
  },
  async (input) => {
    try {
      const value = await pipe.transform(input.body, { type: "query", metatype: DevMailQueryDto });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  200,
);
