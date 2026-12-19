import { parseDate, parseEmail, parsePhone } from "../legacy/src/shared/utils/loose-text.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const LEGACY = "legacy/src/shared/utils/loose-text.ts";
const YEAR = new Date().getFullYear();
const pad = (n: number) => String(n).padStart(2, "0");

const dates = [
  "",
  " ",
  "2014-03-05",
  "2014-3-5",
  "2014-03-05T10:00:00Z",
  "2014-03-05 10:00",
  "2014-03-05\n",
  "2014-03-05T1\n2",
  "05/03/2014",
  "5.3.2014",
  "5-3-2014",
  "05/03/14",
  "31/02/2014",
  "29/02/2016",
  "29/02/2015",
  "1899-12-31",
  "1900-01-01",
  `${YEAR}-12-31`,
  `${YEAR + 1}-01-01`,
  `${YEAR + 2}-01-01`,
  "2014-13-01",
  "2014-00-10",
  "x",
  "٢٠١٤-٠٣-٠٥",
  "2014/03/05",
  "05/03/2014 ",
  "\u00a005/03/2014",
  "2014-03-05x",
  "20140305",
  "05--2014",
  "1/1/2000",
  "2014-03-05T",
  "2014-03-05\r",
];
writeFixture(
  "loose_parse_date",
  LEGACY,
  (r: Rng) => ({
    value: r.chance(0.7)
      ? r.pick(dates)
      : r.pick([
          `${r.int(1890, YEAR + 3)}-${pad(r.int(0, 13))}-${pad(r.int(0, 32))}`,
          `${pad(r.int(0, 32))}/${pad(r.int(0, 13))}/${r.int(1890, YEAR + 3)}`,
        ]),
    year: YEAR,
  }),
  (i) => {
    const v = parseDate(i.value);
    return v === undefined ? { unreadable: true } : { value: v };
  },
  400,
);

const phones: unknown[] = [
  "",
  " ",
  "+91 98765-43210",
  "(044) 2345 6789",
  "12345",
  "1234567",
  "123456789012345",
  "1234567890123456",
  "+",
  "+1 (555) 010-9999",
  "98765 43210",
  "abc",
  "9876543210",
  9876543210,
  12345,
  1234567,
  null,
  undefined,
  true,
  {},
  "٩٨٧٦٥٤٣٢١٠",
  "+٩١ 9876543210",
  "\u00a09876543210\u00a0",
];
writeFixture(
  "loose_parse_phone",
  LEGACY,
  (r: Rng) => ({ value: r.pick(phones) }),
  (i) => {
    const v = parsePhone(i.value);
    return v === undefined ? { unreadable: true } : { value: v };
  },
);

const emails: unknown[] = [
  "",
  " ",
  "asha@example.com",
  "  Asha@Example.COM ",
  "asha@example",
  "a@b.c",
  "a@b.cc",
  "a@b.😀",
  "a b@c.dd",
  "@c.dd",
  "a@@c.dd",
  "a@.dd",
  "a@b..c",
  "a@b.c.dd",
  "x".repeat(250) + "@a.bc",
  "a@b.cd\n",
  "a@b.cd\u00a0",
  "ünï@exämple.org",
  "a@b.c d",
  null,
  5,
  {},
  "İ@İ.ab",
];
writeFixture(
  "loose_parse_email",
  LEGACY,
  (r: Rng) => ({ value: r.pick(emails) }),
  (i) => {
    const v = parseEmail(i.value);
    return v === undefined ? { unreadable: true } : { value: v };
  },
);
