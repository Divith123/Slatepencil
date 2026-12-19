import { cleanText } from "../legacy/src/shared/utils/loose-text.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const PIECES = [
  "Rahul",
  "Kumar",
  "Sharma",
  "x",
  "ü",
  "日本",
  "e\u0301",
  "😀",
  "a😀b",
  "{",
  "}",
  "-",
  "1",
  "O'Brien",
];
const SPACES = [
  " ",
  "  ",
  "\t",
  "\n",
  "\r\n",
  "\u00a0",
  "\u2003",
  "\u202f",
  "\u3000",
  "\ufeff",
  "\u2028",
  "\u0085",
  "\u200b",
  "",
];

function typed(r: Rng): unknown {
  const kind = r.int(0, 9);
  if (kind === 0) return r.int(-5, 100000); // a number: the legacy String()s it
  if (kind === 1) return r.pick([null, undefined, true, {}, [], ""]);
  const parts = Array.from({ length: r.int(0, 8) }, () => `${r.pick(SPACES)}${r.pick(PIECES)}`);
  return `${r.pick(SPACES)}${parts.join("")}${r.pick(SPACES)}`;
}

// JSON cannot carry undefined; the Rust side receives `null` for every non-text, non-number input.
writeFixture(
  "text_clean_text",
  "legacy/src/shared/utils/loose-text.ts",
  (r) => {
    const input = typed(r);
    return {
      input: input === undefined ? null : input,
      max: r.pick([0, 1, 2, 3, 5, 8, 20, 80, 200]),
    };
  },
  (i) => {
    const out = cleanText(i.input, i.max);
    // Where the legacy cut a surrogate pair in half the output is not valid text; mark it so the Rust
    // test can compare with the documented behaviour (drop the character) instead of failing.
    return /[\ud800-\udbff]$/.test(out) ? out.slice(0, -1) : out;
  },
);
