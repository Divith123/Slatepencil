import { codeOf, isSigned } from "../legacy/src/cards/card-payload.ts";
import { readPayload } from "../../../web/src/lib/domain/cards/payload.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const hex = (r: Rng, n: number) =>
  Array.from({ length: n }, () => r.pick([..."0123456789abcdef"])).join("");
const uuid = (r: Rng) => `${hex(r, 8)}-${hex(r, 4)}-${hex(r, 4)}-${hex(r, 4)}-${hex(r, 12)}`;
const B64URL = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-"];
const sig = (r: Rng, n = 22) => Array.from({ length: n }, () => r.pick(B64URL)).join("");
const SECRETS = [
  "test-secret-1",
  "a much longer server secret that is more than sixty-four characters long, on purpose",
  "",
  "ünï-secret-日本",
];
const WORKSPACES = ["w-aaaaaaaa", "w-bbbbbbbb", "w-ü", ""];
const SPACES = ["", " ", "\n", "\t", "\r\n", "\u00a0", "\ufeff", "\u2028", "\u0085", "\u200b"];

function scanned(r: Rng): string {
  const card = uuid(r);
  const good = `SP1.${card}.${sig(r)}`;
  const k = r.int(0, 15);
  const wrap = (t: string) => `${r.pick(SPACES)}${t}${r.pick(SPACES)}`;
  switch (k) {
    case 0:
      return good.toUpperCase();
    case 1:
      return `SP2.${card}.${sig(r)}`;
    case 2:
      return `SP1.${card}.${sig(r, 21)}`;
    case 3:
      return `SP1.${card}.${sig(r, 23)}`;
    case 4:
      return `SP1.${card.toUpperCase()}.${sig(r)}`;
    case 5:
      return `SP1.${card}.${sig(r).slice(0, 21)}+`;
    case 6:
      return `SP1.${card.replace(/-/g, "")}.${sig(r)}`;
    case 7:
      return `${good}${"x".repeat(r.int(90, 130))}`;
    case 8:
      return `SP1.${card}.${sig(r)}\n`;
    case 9:
      return `SP1 ${card}.${sig(r)}`;
    case 10:
      return `SP1.${card}.${sig(r)}.extra`;
    case 11:
      return r.pick(["", "SP1", "SP1.", "SP1..", "hello", " "]);
    case 12:
      return wrap(good).padEnd(r.int(100, 130), " ");
    default:
      return wrap(good);
  }
}
writeFixture(
  "cards_read_payload",
  "packages/shared/src/cards/payload.ts",
  (r) => ({ text: scanned(r) }),
  (i) => readPayload(i.text),
);

writeFixture(
  "cards_code_of",
  "legacy/src/cards/card-payload.ts",
  (r) => ({
    secret: r.pick(SECRETS),
    workspaceId: r.pick(WORKSPACES),
    cardId: r.chance(0.9) ? uuid(r) : r.pick(["", "card-1", "ü"]),
  }),
  (i) => codeOf(i.secret, i.workspaceId, i.cardId),
);

writeFixture(
  "cards_is_signed",
  "legacy/src/cards/card-payload.ts",
  (r) => {
    const secret = r.pick(SECRETS);
    const workspaceId = r.pick(WORKSPACES);
    const cardId = uuid(r);
    const code = readPayload(codeOf(secret, workspaceId, cardId));
    const signature = code?.signature ?? "";
    const forms = [
      signature,
      signature,
      sig(r),
      signature.slice(0, 21),
      `${signature}A`,
      signature.replace(/^./, (c) => (c === "A" ? "B" : "A")),
      signature.replace(/.$/, (c) => (c === "A" ? "B" : "A")),
      signature.toLowerCase() === signature ? signature.toUpperCase() : signature.toLowerCase(),
      "",
    ];
    return {
      secret: r.chance(0.9) ? secret : r.pick(SECRETS),
      workspaceId: r.chance(0.9) ? workspaceId : r.pick(WORKSPACES),
      cardId: r.chance(0.95) ? cardId : uuid(r),
      signature: r.pick(forms),
    };
  },
  (i) => isSigned(i.secret, i.workspaceId, { cardId: i.cardId, signature: i.signature }),
);

// The library's starting rules, by type of institution, kind and currency.
{
  const { defaultRules } = await import("../legacy/src/library/library-rules.ts");
  writeFixture(
    "library_default_rules",
    "legacy/src/library/library-rules.ts",
    (r) => ({
      type: r.pick(["university", "college", "training", "school", "", "other"]),
      kind: r.pick(["preschool", "primary", "secondary", "", "k12"]),
      currency: r.pick(["USD", "JPY", "KWD", "INR", "EUR", "XXX", "", "CLP", "BHD"]),
    }),
    (i) => defaultRules(i.type, i.kind, i.currency),
  );
}
