// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/workspace-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { RoleBody, InviteBody, AcceptBody } =
  await import("../legacy/src/workspace/dto/workspace.dto.ts");
const { WorkspaceBody, AvailabilityQueryDto, DiscardBody, SetupPathBody } =
  await import("../legacy/src/onboarding/dto/onboarding.dto.ts");
const { RenameThreadBody, MessageBody } = await import("../legacy/src/ai/dto/ai.dto.ts");

const pipe = requestValidation();
const BODIES = {
  role: RoleBody,
  invite: InviteBody,
  accept: AcceptBody,
  workspace: WorkspaceBody,
  discard: DiscardBody,
  setup: SetupPathBody,
  rename: RenameThreadBody,
  message: MessageBody,
} as const;
const QUERIES = { availability: AvailabilityQueryDto } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "teacher",
    "admin",
    "owner",
    "accountant",
    "  Asha  ",
    "asha@example.com",
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(63),
    "x".repeat(64),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(128),
    "x".repeat(129),
    "x".repeat(200),
    "x".repeat(201),
    "x".repeat(400),
    "x".repeat(401),
    "😀".repeat(70),
    "import",
    "migration",
    "scratch",
    "Import",
    "1",
    "0",
    "green-field",
    "Hello there",
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const email = (r: Rng): unknown =>
  r.pick(["a@x.io", "B@x.io", "nope", "", "x".repeat(320), "x".repeat(321), 5, null, [], {}]);
const shortEmail = (r: Rng): string =>
  r.pick(["a@x.io", "B@x.io", " c@y.org ", "nope", "", "d@e", "f@g.hi", "x".repeat(300)]);
// Mostly well-formed lists, so the passing bodies are as common as the refused ones.
const emails = (r: Rng): unknown => {
  const mode = r.int(0, 9);
  if (mode < 2) return odd(r);
  const length = r.pick([0, 1, 2, 3, 5, 20, 21, 25]);
  return Array.from({ length }, () => (mode < 7 ? shortEmail(r) : email(r)));
};
const section = (r: Rng): unknown => (r.chance(0.7) ? { name: texts(r) } : odd(r));

const OF: Record<Dto, readonly string[]> = {
  role: ["role", "unknown"],
  invite: ["emails", "role", "unknown"],
  accept: ["name", "password", "unknown"],
  workspace: ["identity", "location", "people", "configuration", "branding", "plan", "unknown"],
  discard: ["confirm", "unknown"],
  setup: ["source", "unknown"],
  rename: ["title", "unknown"],
  message: ["content", "unknown"],
  availability: ["value", "new", "unknown"],
};
const SECTIONS = new Set(["identity", "location", "people", "configuration", "branding", "plan"]);

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "workspace_dto",
  "legacy/src/workspace/dto/workspace.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.65)) continue;
      if (isQuery) body[key] = texts(r);
      else if (key === "emails") body[key] = emails(r);
      else if (SECTIONS.has(key)) body[key] = section(r);
      else body[key] = r.chance(0.15) ? odd(r) : texts(r);
    }
    return { dto, body };
  },
  async (input) => {
    const isQuery = input.dto in QUERIES;
    const metatype = isQuery
      ? QUERIES[input.dto as keyof typeof QUERIES]
      : BODIES[input.dto as keyof typeof BODIES];
    try {
      const value = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype,
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  1200,
);
