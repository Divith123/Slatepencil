// Run with `tsx parity/gen/notices.ts`: the legacy rules of a notice, run on seeded inputs.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { cleanBody } = await import("../legacy/src/notices/body.ts");
const { statusOf, reachOf } = await import("../legacy/src/notices/notices.service.ts");
const { receiptState } = await import("../../../web/src/lib/domain/notices/index.ts");

// Characters the patterns treat specially: line breaks of every kind, blanks of every kind.
const PIECES = [
  "a",
  "word",
  "Hello",
  "Dear parents,",
  "school",
  "closed",
  "a",
  "word",
  "Hello",
  " ",
  "  ",
  "\t",
  "\u00a0",
  "\u2003",
  "\ufeff",
  "\n",
  "\n\n",
  "\n\n\n",
  "\n\n\n\n\n",
  "\r\n",
  "\r",
  "\u2028",
  "\u2029",
  "é",
  "日本",
  "- item",
  "{braced}",
];
const bodyText = (r: Rng): string => {
  const n = r.int(2, 16);
  let out = "";
  for (let i = 0; i < n; i++) out += r.pick(PIECES);
  return out;
};

writeFixture(
  "notices_clean_body",
  "legacy/src/notices/body.ts",
  (r) => {
    if (r.chance(0.05))
      return {
        input: r.pick([null, 5, true, [], {}, undefined]) as unknown,
        max: 100,
        plain: false,
      };
    // Emoji only in short text: a cut inside a surrogate pair is the one documented difference.
    const long = r.chance(0.2);
    const text = long
      ? "ab ".repeat(r.int(1, 40)).replace(/ $/, "\n") + bodyText(r)
      : bodyText(r) + (r.chance(0.2) ? "😀" : "");
    return {
      input: text,
      max: long ? r.int(1, 60) : r.pick([5000, 5000, 5000, 5000, 50, 1, 0]),
      plain: true,
    };
  },
  (i) => ({ out: cleanBody(i.input, i.max) }),
  400,
);

writeFixture(
  "notices_status",
  "legacy/src/notices/notices.service.ts",
  (r) => {
    const days = [
      "2026-01-01",
      "2026-10-09",
      "2026-10-10",
      "2026-10-11",
      "2025-12-31",
      "2027-02-28",
    ];
    return {
      published: r.chance(0.7),
      expiresOn: r.chance(0.4) ? null : r.pick(days),
      today: r.pick(days),
    };
  },
  (i) => ({
    status: statusOf(
      {
        publishedAt: i.published ? new Date("2026-01-01T00:00:00Z") : null,
        expiresOn: i.expiresOn,
      },
      i.today,
    ),
  }),
);

writeFixture(
  "notices_reach",
  "legacy/src/notices/notices.service.ts",
  (r) => {
    const classes = ["c1", "c2", "c3", "c4"];
    const per: Record<string, number> = {};
    let guardians = 0;
    for (const c of classes) {
      if (r.chance(0.7)) {
        per[c] = r.int(0, 30);
        guardians += per[c]!;
      }
    }
    return {
      audience: r.pick(["staff", "guardians", "all"]),
      allClasses: r.chance(0.4),
      classIds: classes.filter(() => r.chance(0.5)).concat(r.chance(0.2) ? ["gone"] : []),
      members: r.int(0, 40),
      guardians,
      guardiansByClass: per,
    };
  },
  (i) => ({
    reach: reachOf({ audience: i.audience as "staff", allClasses: i.allClasses }, i.classIds, {
      members: i.members,
      guardians: i.guardians,
      guardiansByClass: new Map(Object.entries(i.guardiansByClass)),
    }),
  }),
);

writeFixture(
  "notices_receipt_state",
  "packages/shared/src/notices/notices.ts",
  (r) => {
    const stamp = () => r.pick([null, "2026-11-04T10:00:00.000Z"]);
    return {
      receipt: r.chance(0.15)
        ? null
        : {
            readAt: stamp(),
            readRevision: r.pick([null, 1, 2]),
            acknowledgedAt: stamp(),
            acknowledgedRevision: r.pick([null, 0, 1, 2, 3]),
          },
      revision: r.int(1, 4),
      asks: r.chance(0.6),
    };
  },
  (i) => ({ state: receiptState(i.receipt, i.revision, i.asks) }),
);
