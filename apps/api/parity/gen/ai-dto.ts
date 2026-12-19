// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/ai-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
//
// The assistant's request bodies (`ai/dto/ai.dto.ts`) run through the legacy validation pipe on
// seeded input.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { MessageBody, RenameThreadBody } = await import("../legacy/src/ai/dto/ai.dto.ts");

const pipe = requestValidation();
const BODIES = { rename: RenameThreadBody, message: MessageBody } as const;
type Dto = keyof typeof BODIES;

const texts = (r: Rng): unknown =>
  r.pick([
    "",
    " ",
    "  Fee questions  ",
    "How do I add a student?",
    "line one\nline two",
    "x".repeat(79),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(400),
    "x".repeat(401),
    "😀".repeat(200),
    "😀".repeat(201),
    "\u2028x\u2028",
    null,
    5,
    0,
    true,
    false,
    {},
    [],
    ["a"],
  ]);

const OF: Record<Dto, readonly string[]> = {
  rename: ["title", "unknown"],
  message: ["content", "unknown"],
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "ai_dto",
  "legacy/src/ai/dto/ai.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    if (r.chance(0.06)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) if (r.chance(0.8)) body[key] = texts(r);
    return { dto, body };
  },
  async (input) => {
    try {
      const value = await pipe.transform(input.body, {
        type: "body",
        metatype: BODIES[input.dto as Dto],
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  500,
);
