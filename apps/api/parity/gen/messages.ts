// Run with `tsx parity/gen/messages.ts`: the legacy rules of a message, run on seeded inputs.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { messageProblems, previewOf, stageOf } =
  await import("../../../web/src/lib/domain/messages/index.ts");

const BLANKS = ["", " ", "  ", "\t", "\n", "\u00a0", "\u2003", "\ufeff", "\r\n"];
const WORDS = ["Hello", "trip", "fees", "x", "word", "a", "日本語", "é"];
const text = (r: Rng, max: number): string => {
  const pick = r.int(0, 9);
  if (pick === 0) return r.pick(BLANKS);
  if (pick === 1) return "x".repeat(max);
  if (pick === 2) return "x".repeat(max + 1);
  if (pick === 3) return `${r.pick(BLANKS)}${"x".repeat(max)}${r.pick(BLANKS)}`;
  if (pick === 4) return "😀".repeat(Math.floor(max / 2));
  if (pick === 5) return "😀".repeat(Math.floor(max / 2) + 1);
  const n = r.int(1, 12);
  return Array.from(
    { length: n },
    () => r.pick(WORDS) + r.pick([" ", "  ", "\n", "\t", " \n "]),
  ).join("");
};

writeFixture(
  "messages_problems",
  "packages/shared/src/messages/messages.ts",
  (r) => ({
    subject: r.chance(0.5) ? null : text(r, 120),
    body: text(r, 5000),
  }),
  (i) => ({
    problems: messageProblems(
      i.subject === null ? { body: i.body } : { subject: i.subject, body: i.body },
    ),
  }),
  400,
);

// The cut of a preview lands in plain text, never inside an emoji, which `slice` could split.
writeFixture(
  "messages_preview",
  "packages/shared/src/messages/messages.ts",
  (r) => {
    const n = r.int(0, 60);
    const body = Array.from(
      { length: n },
      () => r.pick(WORDS) + r.pick([" ", "  ", "\n", "\t", "\u00a0", " \n\n "]),
    ).join("");
    return { body: r.chance(0.1) ? r.pick(BLANKS) : body };
  },
  (i) => ({ preview: previewOf(i.body) }),
  400,
);

writeFixture(
  "messages_stage",
  "packages/shared/src/messages/messages.ts",
  (r) => {
    const t = () => r.pick([null, "2026-11-04T10:00:00.000Z"]);
    return {
      acceptedAt: t(),
      deliveredAt: t(),
      readAt: t(),
      acknowledgedAt: t(),
      failedAt: t(),
      sentAt: t(),
    };
  },
  (i) => ({ stage: stageOf(i) }),
);
