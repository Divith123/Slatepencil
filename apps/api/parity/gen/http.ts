import { readPage } from "../legacy/src/shared/utils/paging.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const ODD = [
  "",
  " ",
  "0",
  "-1",
  "1",
  "7",
  "99",
  "100",
  "101",
  "199",
  "200",
  "201",
  "9999",
  "12.9",
  "-12.9",
  "1e2",
  "1e1",
  "1e400",
  "-1e400",
  "NaN",
  "Infinity",
  "-Infinity",
  "abc",
  "12abc",
  "0x10",
  "0X1f",
  "0b11",
  "0o17",
  "0x",
  "-0x5",
  "+5",
  "1_000",
  " 42 ",
  "\u00a042\u00a0",
  "\n9\n",
  "٣",
  "１２",
  ".5",
  "5.",
  "99999999999999999999",
  "9007199254740993",
  "-0",
];
const text = (r: Rng): string | undefined =>
  r.chance(0.12) ? undefined : r.chance(0.7) ? r.pick(ODD) : String(r.int(-50, 400));

writeFixture(
  "http_read_page",
  "legacy/src/shared/utils/paging.ts",
  (r) => ({
    limit: text(r) ?? null,
    offset: text(r) ?? null,
    size: r.pick([100, 20, 50]),
    max: r.pick([200, 500, 100]),
  }),
  (i) =>
    readPage(
      { limit: i.limit ?? undefined, offset: i.offset ?? undefined },
      i.size === 100 && i.max === 200 ? undefined : { size: i.size, max: i.max },
    ),
);
