// tsx parity/gen/password.ts
//
// Password hashes made by the sign-in library (`@better-auth/utils/password`, the one better-auth
// 1.7 uses), judged by the library's own `verifyPassword`: the Rust side must reach the same verdict,
// which proves it computes the same scrypt key the library does, normalisation (NFKC) included.
// Each seed hashes one password, then asks whether a candidate opens it: the password itself, the
// same password spelled in another Unicode form, one character changed, or another password.
import {
  hashPassword,
  verifyPassword,
} from "../legacy/node_modules/better-auth/dist/crypto/password.mjs";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { rng } from "../lib/prng.ts";

const out = resolve(dirname(fileURLToPath(import.meta.url)), "../fixtures/password.json");
const ASCII =
  "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 !@#$%^&*()-_=+[]{};:'\",.<>/?\\|`~";
// Letters NFKC changes (ligature, full-width, circled digit, square unit, half-width kana, roman
// numeral, superscript), ones it keeps (CJK, Hangul, emoji) and ones that come composed or not.
const FOLDED = ["ﬁ", "Ａ", "①", "㎏", "ｱ", "Ⅳ", "²", "ｶﾞ", "ǆ", "…"];
const KEPT = ["é", "ñ", "Å", "한", "日", "😀", "ß", "İ"];
const ALPHABET = [...ASCII];

const plan: { seed: number; password: string; candidate: string }[] = [];
for (let seed = 1; seed <= 60; seed++) {
  const r = rng(seed);
  const length = r.pick([1, 10, 12, 20, 64, 128]);
  const unicode = seed % 3 === 0;
  const chars = Array.from({ length }, () =>
    unicode && r.chance(0.35) ? r.pick([...FOLDED, ...KEPT]) : r.pick(ALPHABET),
  );
  const password = chars.join("");
  const how = seed % 5;
  let candidate = password;
  if (how === 1) candidate = password.normalize("NFD");
  else if (how === 2) candidate = password.normalize("NFKC");
  else if (how === 3) candidate = `${password.slice(0, -1)}${password.endsWith("x") ? "y" : "x"}`;
  else if (how === 4) candidate = `${password}!`;
  plan.push({ seed, password, candidate });
}
// The random draws above are made in order; hashing is slow, so it runs side by side.
const cases = await Promise.all(
  plan.map(async ({ seed, password, candidate }) => {
    const hash = await hashPassword(password);
    const verified = await verifyPassword({ hash, password: candidate });
    return { seed, input: { password: candidate, hash }, output: { verified } };
  }),
);
mkdirSync(dirname(out), { recursive: true });
writeFileSync(
  out,
  `${JSON.stringify({ module: "password", legacy: "@better-auth/utils/password", cases })}\n`,
);
const tally = { true: 0, false: 0 };
for (const c of cases) tally[String(c.output.verified) as "true" | "false"] += 1;
console.log(
  `parity: wrote password.json (${cases.length} seeds; verified ${tally.true}, refused ${tally.false})`,
);
