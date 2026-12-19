import { bearerOf, hashKey, newKey } from "../legacy/src/integrations/api-keys.ts";
import {
  hintOf,
  sign,
  signatureHeader,
  verifies,
} from "../legacy/src/integrations/webhooks/signing.ts";
import { retryDelayMinutes } from "../../../web/src/lib/domain/integrations/integrations.ts";
import { open, seal } from "../legacy/src/integrations/secret-box.ts";
import { isInternal } from "../legacy/src/integrations/webhooks/safe-request.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const b64 = (bytes: number[]) => Buffer.from(bytes).toString("base64");
const bytes = (r: Rng, n: number) => Array.from({ length: n }, () => r.int(0, 255));
const secret = (r: Rng): string => {
  const raw = bytes(r, r.pick([16, 24, 32, 32, 32, 33, 64]));
  return r.chance(0.85) ? `whsec_${b64(raw)}` : b64(raw);
};
const BODIES = [
  '{"a":1}',
  "",
  "plain text",
  '{"name":"Ünï 日本 😀"}',
  "a.b.c",
  "line\nbreak",
  " leading and trailing ",
  "x".repeat(300),
];
const ids = ["evt_1", "msg_p5jXN8AQM9LWM0D4loKWxJek", "", "id.with.dots", "ünï"];

writeFixture(
  "webhooks_sign",
  "legacy/src/integrations/webhooks/signing.ts",
  (r) => ({
    secret: secret(r),
    id: r.pick(ids),
    timestamp: r.chance(0.2) ? r.int(0, 100) : r.int(1_600_000_000, 1_900_000_000),
    body: r.pick(BODIES),
  }),
  (i) => sign(i.secret, i.id, i.timestamp, i.body),
);
writeFixture(
  "webhooks_header",
  "legacy/src/integrations/webhooks/signing.ts",
  (r) => ({
    secrets: Array.from({ length: r.int(0, 3) }, () => secret(r)),
    id: r.pick(ids),
    timestamp: r.int(1_600_000_000, 1_900_000_000),
    body: r.pick(BODIES),
  }),
  (i) => signatureHeader(i.secrets, i.id, i.timestamp, i.body),
);
writeFixture(
  "webhooks_verifies",
  "legacy/src/integrations/webhooks/signing.ts",
  (r) => {
    const mine = secret(r);
    const other = secret(r);
    const id = r.pick(ids);
    const timestamp = r.int(1_600_000_000, 1_900_000_000);
    const body = r.pick(BODIES);
    const good = signatureHeader([mine, other], id, timestamp, body);
    const forms = [
      good,
      good.split(" ")[0] ?? "",
      ` ${good}`,
      `${good} `,
      good.replace("v1,", "v2,"),
      good.slice(0, -2),
      "",
      "v1,",
      good.toUpperCase(),
      signatureHeader([other], id, timestamp, body),
    ];
    return {
      secret: r.chance(0.85) ? mine : other,
      header: r.pick(forms),
      id: r.chance(0.9) ? id : `${id}x`,
      timestamp: r.chance(0.9) ? timestamp : timestamp + 1,
      body: r.chance(0.9) ? body : `${body}!`,
    };
  },
  (i) => verifies(i.secret, i.header, i.id, i.timestamp, i.body),
);
writeFixture(
  "webhooks_hint",
  "legacy/src/integrations/webhooks/signing.ts",
  (r) => ({
    secret: r.chance(0.7) ? secret(r) : r.pick(["", "a", "abc", "abcd", "abcde", "ünï日本"]),
  }),
  (i) => hintOf(i.secret),
);

// ---- the address guard: every range edge, forms a socket would accept, and forms only a parser would
const v4Edges = [
  "0.0.0.0",
  "0.255.255.255",
  "1.0.0.0",
  "9.255.255.255",
  "10.0.0.0",
  "10.255.255.255",
  "11.0.0.0",
  "100.63.255.255",
  "100.64.0.0",
  "100.127.255.255",
  "100.128.0.0",
  "126.255.255.255",
  "127.0.0.0",
  "127.0.0.1",
  "127.255.255.255",
  "128.0.0.0",
  "169.253.255.255",
  "169.254.0.0",
  "169.254.169.254",
  "169.254.255.255",
  "169.255.0.0",
  "172.15.255.255",
  "172.16.0.0",
  "172.31.255.255",
  "172.32.0.0",
  "191.255.255.255",
  "192.0.0.0",
  "192.0.0.255",
  "192.0.1.0",
  "192.167.255.255",
  "192.168.0.0",
  "192.168.255.255",
  "192.169.0.0",
  "198.17.255.255",
  "198.18.0.0",
  "198.19.255.255",
  "198.20.0.0",
  "223.255.255.255",
  "224.0.0.0",
  "239.255.255.255",
  "240.0.0.0",
  "255.255.255.255",
  "8.8.8.8",
  "1.1.1.1",
  "93.184.216.34",
  "34.120.0.1",
];
const v6 = [
  "::",
  "::1",
  "::2",
  "0::1",
  "0:0:0:0:0:0:0:1",
  "fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
  "fc00::",
  "fd00::1",
  "fdff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
  "fe00::",
  "fe7f::1",
  "fe80::",
  "fe80::1",
  "febf:ffff::1",
  "fec0::1",
  "feff::1",
  "ff00::",
  "ff02::1",
  "ffff::1",
  "64:ff9a:ffff:ffff:ffff:ffff:ffff:ffff",
  "64:ff9b::",
  "64:ff9b::7f00:1",
  "64:ff9b::ffff:ffff",
  "64:ff9b:1::1",
  "2001:db8::1",
  "2606:4700:4700::1111",
  "2a00:1450:4001:81b::200e",
  "2002:7f00:1::1",
  "2001:0:4136:e378:8000:63bf:3fff:fdd2",
  "::ffff:127.0.0.1",
  "::ffff:10.1.2.3",
  "::ffff:8.8.8.8",
  "::ffff:7f00:1",
  "::ffff:808:808",
  "::ffff:169.254.169.254",
  "::ffff:0:127.0.0.1",
  "::127.0.0.1",
  "::10.0.0.1",
  "::8.8.8.8",
  "FE80::1",
  "FC00::1",
  "::FFFF:127.0.0.1",
];
const odd = [
  "",
  " ",
  "localhost",
  "example.com",
  "127.1",
  "127.0.1",
  "0177.0.0.1",
  "0x7f.0.0.1",
  "0x7f000001",
  "2130706433",
  "017700000001",
  "127.0.0.1.",
  ".127.0.0.1",
  "127..0.1",
  "1.2.3",
  "1.2.3.4.5",
  " 1.2.3.4",
  "1.2.3.4 ",
  "1.2.3.4\n",
  "01.2.3.4",
  "1.02.3.4",
  "1.2.3.04",
  "256.1.1.1",
  "1.2.3.256",
  "-1.2.3.4",
  "+1.2.3.4",
  "1.2.3.4/8",
  "1.2.3.4:80",
  "[::1]",
  "[::ffff:127.0.0.1]",
  "::g",
  "1:2:3:4:5:6:7:8:9",
  ":::",
  "1::2::3",
  "::1.2.3",
  "::1.2.3.4.5",
  "12345::1",
  "١٢٧.٠.٠.١",
  "１２７.０.０.１",
  "127。0。0。1",
  "0",
  "00",
  "1",
  "::0",
  "0000:0000:0000:0000:0000:0000:0000:0000",
];
const randV4 = (r: Rng) => `${r.int(0, 255)}.${r.int(0, 255)}.${r.int(0, 255)}.${r.int(0, 255)}`;
const randV6 = (r: Rng) => Array.from({ length: 8 }, () => r.int(0, 65535).toString(16)).join(":");
const pickAddress = (r: Rng): string => {
  const k = r.int(0, 9);
  if (k <= 2) return r.pick(v4Edges);
  if (k <= 4) return r.pick(v6);
  if (k === 5) return r.pick(odd);
  if (k <= 7) return randV4(r);
  if (k === 8) return randV6(r);
  return `::ffff:${randV4(r)}`;
};
writeFixture(
  "ssrf_is_internal",
  "legacy/src/integrations/webhooks/safe-request.ts",
  (r) => ({ address: pickAddress(r) }),
  (i) => isInternal(i.address),
  600,
);

// ---- API keys
writeFixture(
  "api_keys_hash",
  "legacy/src/integrations/api-keys.ts",
  (r) => ({
    key: r.chance(0.7)
      ? `slp_${Buffer.from(bytes(r, 32)).toString("base64url")}`
      : r.pick(["", "x", "slp_", "ünï 😀", " slp_abc ", "\tslp_abc\n", "slp_abc\u00a0"]),
  }),
  (i) => hashKey(i.key),
);
writeFixture(
  "api_keys_bearer",
  "legacy/src/integrations/api-keys.ts",
  (r) => {
    const key = `slp_${Buffer.from(bytes(r, 32)).toString("base64url")}`;
    const schemes = [
      "Bearer",
      "bearer",
      "BEARER",
      "BeArEr",
      "Basic",
      "Token",
      "Bearer\t",
      "Bearer\u00a0",
      "Bearerx",
    ];
    const gaps = [" ", "  ", "   ", "", "\t", "\u00a0", " \u00a0", "\ufeff", "\u0085", "\n"];
    const tokens = [
      key,
      key,
      key,
      `${key} `,
      ` ${key}`,
      `${key} x`,
      `${key}\n`,
      `${key}\u00a0`,
      `\u0085${key}`,
      `${key}\ufeff`,
      "other_abc",
      "slp_",
      "SLP_abc",
      "slp_a b",
      "",
      key.slice(0, 12),
    ];
    const header = r.chance(0.1) ? null : `${r.pick(schemes)}${r.pick(gaps)}${r.pick(tokens)}`;
    return { header };
  },
  (i) => bearerOf(i.header ?? undefined),
);
// newKey draws randomness; its shape is checked by the prefix/hash relation instead
writeFixture(
  "api_keys_shape",
  "legacy/src/integrations/api-keys.ts",
  () => ({}),
  () => {
    const made = newKey();
    return {
      prefixOk: made.key.startsWith("slp_") && made.prefix === made.key.slice(0, 10),
      hashOk: made.hash === hashKey(made.key),
      length: made.key.length,
    };
  },
  1,
);

// Secrets sealed by the legacy `seal`, to be opened by the Rust `open`: what the database already holds.
const SERVER_SECRETS = [
  "x".repeat(32),
  "a-server-secret-of-at-least-thirty-two-characters",
  "ünïcödé-secret-that-is-long-enough-123456",
];
const WRONG_SERVER_SECRET = "not-the-server-secret-but-long-enough-xx";
const SEALED_PLAIN = [
  "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw",
  "",
  "a",
  `whsec_${"A".repeat(44)}`,
  "ünï \u{1F600} text",
  "x".repeat(300),
];
const DAMAGE = ["none", "none", "none", "tag", "body", "nonce", "parts", "empty"] as const;

writeFixture(
  "webhook_secret_box",
  "legacy/src/integrations/secret-box.ts",
  (r) => {
    const plain = r.pick(SEALED_PLAIN);
    const server = r.pick(SERVER_SECRETS);
    const opener = r.chance(0.2) ? WRONG_SERVER_SECRET : server;
    const parts = seal(plain, server).split(".");
    const damage = r.pick(DAMAGE);
    const used = {
      none: parts.join("."),
      tag: [parts[0], b64(Array.from({ length: 16 }, () => 48)), parts[2]].join("."),
      body: [parts[0], parts[1], Buffer.from(`zz${plain}`).toString("base64")].join("."),
      nonce: [Buffer.from("short").toString("base64"), parts[1], parts[2]].join("."),
      parts: parts.slice(0, 2).join("."),
      empty: "",
    }[damage];
    return { sealed: used, server: opener, damage };
  },
  (i) => {
    try {
      return { ok: open(i.sealed, i.server) };
    } catch {
      return { error: true };
    }
  },
);

writeFixture(
  "webhook_retry_delay",
  "packages/shared/src/integrations/integrations.ts",
  (r) => ({ made: r.pick([-1, 0, 1, 2, 3, 4, 5, 6, 7, 100, 1.5]) }),
  (i) => ({ minutes: retryDelayMinutes(i.made) }),
);
