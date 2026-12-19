import { compareNames, parseNames, personKey, fullName } from "../legacy/src/shared/utils/names.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const LETTERS = [..."abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"];
const DIGITS = [..."0123456789"];
const PUNCT = [..." -_.,'()/&+#@!?:;\"[]{}*%<=>|~$`^\\"];
const ACCENTED = [..."éèêëáàâäãåíìîïóòôöõúùûüñçÿýÉÈÊËÁÀÂÄÅÍÓÖÚÜÑÇøØæœßĳ"];
const WIDE = [..."ＡＢａｂ１２３"];
const OTHER = [..."αβγΩабвГ日本中文한글ا"];
const SYMBOLS = [..."€£¥©®™°±×÷¿¡«»→✓"];

function char(r: Rng): string {
  const k = r.int(0, 99);
  if (k < 40) return r.pick(LETTERS);
  if (k < 62) return r.pick(DIGITS);
  if (k < 78) return r.pick(PUNCT);
  if (k < 88) return r.pick(ACCENTED);
  if (k < 91) return r.pick(WIDE);
  if (k < 95) return r.pick(OTHER);
  return r.pick(SYMBOLS);
}
const word = (r: Rng, n = r.int(0, 8)) => Array.from({ length: n }, () => char(r)).join("");
const NAMES = [
  "Class 1",
  "Class 2",
  "Class 10",
  "Class 9",
  "Grade 5",
  "5",
  "05",
  "A",
  "B",
  "a",
  "b",
  "Section A",
  "Section B",
  "LKG",
  "UKG",
  "Nursery",
  "Class 5-A",
  "Class 5 A",
  "Class 5A",
  "VI",
  "IX",
];
const near = (r: Rng): [string, string] => {
  const a = r.pick(NAMES);
  return [a, r.chance(0.5) ? a.toUpperCase() : r.pick(NAMES)];
};

writeFixture(
  "names_compare",
  "legacy/src/shared/utils/names.ts",
  (r) => {
    const k = r.int(0, 3);
    if (k === 0) {
      const [a, b] = near(r);
      return { a, b };
    }
    if (k === 1) {
      const a = word(r);
      return { a, b: r.chance(0.5) ? a + word(r, r.int(0, 2)) : word(r) };
    }
    if (k === 2)
      return {
        a: `Class ${r.int(0, 120)}${r.pick(["", "A", " B", "-C"])}`,
        b: `${r.pick(["Class", "class", "Grade"])} ${r.int(0, 120)}${r.pick(["", "a", " b"])}`,
      };
    return { a: word(r, r.int(1, 12)), b: word(r, r.int(1, 12)) };
  },
  (i) => Math.sign(compareNames(i.a, i.b)),
  1500,
);

const messy = (r: Rng): unknown => {
  const k = r.int(0, 11);
  if (k === 0) return r.pick([null, undefined, 5, {}, true]);
  const parts = Array.from(
    { length: r.int(0, 6) },
    () =>
      `${r.pick(["", " ", "\n", "\t", "  "])}${r.pick(["Class 5", "class 5", "CLASS 5", "A", "a", "B", "", "x".repeat(r.int(1, 50)), "Ünï 😀", " Class\t6 "])}${r.pick(["", " "])}`,
  );
  return k <= 5 ? parts : parts.join(r.pick([",", ";", "\n", ",\n", ", ", ";;"]));
};
writeFixture(
  "names_parse",
  "legacy/src/shared/utils/names.ts",
  (r) => ({ input: messy(r) ?? null, max: r.pick([1, 3, 20, 40, 400]) }),
  (i) => parseNames(i.input, i.max),
);
writeFixture(
  "names_person",
  "legacy/src/shared/utils/names.ts",
  (r) => ({
    first: word(r, r.int(0, 6)),
    last: r.chance(0.2) ? null : r.pick([word(r, r.int(0, 6)), " ", "  K  Rao ", ""]),
  }),
  (i) => ({
    key: personKey(i.first, i.last ?? ""),
    full: fullName({ firstName: i.first, lastName: i.last }),
  }),
);
