import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import {
  MODULES,
  RECORD_ACTIONS,
  ROLES,
  SETTINGS_FLAGS,
  can,
  isAssignableRole,
  roleLabel,
} from "../legacy/src/workspace/roles.ts";
import { workspaceFromHeader } from "../legacy/src/workspace/request-context.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

// better-call is what better-auth signs and reads its cookies with. Resolve it the way better-auth does.
const fromApi = createRequire(resolve(import.meta.dirname, "../legacy/package.json"));
const fromAuth = createRequire(fromApi.resolve("better-auth"));
const betterCall = (await import(pathToFileURL(fromAuth.resolve("better-call")).href)) as {
  createInternalContext: (
    ctx: unknown,
    opts: unknown,
  ) => Promise<{ getSignedCookie: (k: string, s: string) => Promise<string | false | null> }>;
  serializeSignedCookie: (
    key: string,
    value: string,
    secret: string,
    opt?: object,
  ) => Promise<string>;
};

const LEGACY = "legacy/src/workspace/roles.ts";
const permissions = [
  ...MODULES.flatMap((m) => RECORD_ACTIONS.map((a) => `${m}.${a}`)),
  ...SETTINGS_FLAGS.map((f) => `settings.${f}`),
];
const roleIds = [...ROLES.map((r) => r.id), "guardian", "ghost", "", "Owner", "owner "];

writeFixture(
  "authz_can",
  LEGACY,
  (r) => ({
    role: r.pick(roleIds),
    permission: r.chance(0.1)
      ? r.pick(["students", "students.fly", "settings.fly", "", "fees.View", "fly.view"])
      : r.pick(permissions),
  }),
  (i) => can(i.role, i.permission as never),
);
writeFixture(
  "authz_role_label",
  LEGACY,
  (r) => ({ id: r.pick(roleIds) }),
  (i) => roleLabel(i.id),
);
writeFixture(
  "authz_is_assignable",
  LEGACY,
  (r) => ({ id: r.pick(roleIds) }),
  (i) => isAssignableRole(i.id),
);
// One case: the whole table, so a drift in any label, description, icon or permission fails.
writeFixture(
  "authz_role_table",
  LEGACY,
  () => ({}),
  () =>
    ROLES.map((x) => ({
      id: x.id,
      label: x.label,
      description: x.description,
      icon: x.icon,
      assignable: x.assignable,
      permissions: [...x.permissions],
    })),
  1,
);
writeFixture(
  "authz_workspace_from_header",
  "legacy/src/workspace/request-context.ts",
  (r) => ({
    value: r.chance(0.1)
      ? null
      : r.pick([
          "w-12345678",
          "abcdefgh",
          "short",
          "has space in it",
          "x".repeat(64),
          "x".repeat(65),
          "w_ok-ID_99",
          "a/b/c/d/e/f/g",
          "ünïcödé-ids",
          "",
          "12345678\n",
        ]),
  }),
  (i) => workspaceFromHeader(i.value ?? undefined),
);

const SECRET = "parity-secret-0123456789abcdef";
const TOKENS = [
  "tok",
  "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6",
  "x.y.z",
  "with space",
  "ünï",
  "%41",
  "t+u/v=w",
];
const NAME = "better-auth.session_token";
const SECURE_NAME = "__Secure-better-auth.session_token";

async function signed(token: string, secret: string, name: string): Promise<string> {
  const set = await betterCall.serializeSignedCookie(name, token, secret, {});
  return set.slice(name.length + 1, set.indexOf(";") === -1 ? undefined : set.indexOf(";"));
}

// Cookie headers are built asynchronously (signing is async), so the cases are drawn first and filled in after.
const cases = await Promise.all(
  Array.from({ length: 200 }, async (_, k) => {
    const seed = k + 1;
    const { rng } = await import("../lib/prng.ts");
    const r: Rng = rng(seed);
    const token = r.pick(TOKENS);
    const name = r.chance(0.15) ? SECURE_NAME : NAME;
    const secure = r.chance(0.15);
    const secret = r.chance(0.15) ? "some-other-secret" : SECRET;
    let value = await signed(token, SECRET, name);
    const tamper = r.int(0, 7);
    if (tamper === 1) value = value.replace(/^./, "Z");
    if (tamper === 2) value = value.slice(0, -3);
    if (tamper === 3) value = decodeURIComponent(value);
    if (tamper === 4) value = `"${value}"`;
    if (tamper === 5) value = value.replace(/%2E/i, "%2e");
    if (tamper === 6) value = value.replace(/%3D$/, "");
    const others = [
      "theme=dark",
      "a=1",
      "better-auth.session_data=zzz",
      `${NAME}=stale.${"A".repeat(43)}=`,
      "junk;x",
      "",
    ];
    const before = r.chance(0.5) ? `${r.pick(others)}; ` : "";
    const after = r.chance(0.4) ? `; ${r.pick(others)}` : "";
    const cookie = r.chance(0.05)
      ? r.pick(["", ";", "=", "x", `${name}`])
      : `${before}${name}=${value}${after}`;
    return { seed, input: { cookie, secret, secure }, name: secure ? SECURE_NAME : NAME };
  }),
);

const { mkdirSync, writeFileSync } = await import("node:fs");
const out = await Promise.all(
  cases.map(async (c) => {
    const context = await betterCall.createInternalContext(
      { headers: { cookie: c.input.cookie } },
      { options: { method: "GET" }, path: "/" },
    );
    const got = await context.getSignedCookie(c.name, c.input.secret);
    return { seed: c.seed, input: c.input, output: typeof got === "string" ? got : null };
  }),
);
mkdirSync(resolve(import.meta.dirname, "../fixtures"), { recursive: true });
writeFileSync(
  resolve(import.meta.dirname, "../fixtures/authz_session_token.json"),
  `${JSON.stringify({ module: "authz_session_token", legacy: "better-call getSignedCookie (via better-auth)", cases: out })}\n`,
);
console.log(
  `parity: wrote authz_session_token.json (${out.length} seeds, ${out.filter((o) => o.output !== null).length} valid)`,
);
