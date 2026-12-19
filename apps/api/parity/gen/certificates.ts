// Run with `tsx parity/gen/certificates.ts`: the legacy rules of a certificate, run on seeded inputs.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const shared = await import("../../../web/src/lib/domain/certificates/index.ts");
const { sealOf } = await import("../legacy/src/certificates/certificate-seal.ts");

const FIELD_NAMES = [
  "name",
  "idNumber",
  "dateOfBirth",
  "group",
  "joinedOn",
  "academicYear",
  "guardianName",
  "institution",
  "issuedOn",
  "number",
  "purpose",
  "remarks",
];
const WRONG = ["nmae", "Name", "idnumber", "x", "constructor", "toString", "hasOwnProperty"];
const SEPARATORS = [
  " ",
  "\n",
  "\n\n",
  "\n \n",
  "\n\t\n",
  ". ",
  " and ",
  "\u00a0",
  "\r\n\r\n",
  "\u2028",
  "",
];

const wording = (r: Rng): string => {
  const n = r.int(1, 9);
  let out = "";
  for (let i = 0; i < n; i++) {
    const kind = r.int(0, 9);
    const name = kind < 7 ? r.pick(FIELD_NAMES) : r.pick(WRONG);
    const open = r.pick(["{{", "{{", "{{ ", "{{\t", "{{\n"]);
    const close = r.pick(["}}", "}}", " }}", "\n}}"]);
    if (kind === 9)
      out += r.pick([
        "{{",
        "}}",
        "{{}}",
        "{{ }}",
        "{{name",
        "{ {name} }",
        "{{na me}}",
        "{{naïve}}",
        "{{name1}}",
      ]);
    else out += `${open}${name}${close}`;
    out += r.pick(SEPARATORS) + r.pick(["", "Dear ", "was a student", "É"]);
  }
  return out;
};

const values = (r: Rng): Record<string, string> => {
  const out: Record<string, string> = {};
  for (const name of FIELD_NAMES) {
    if (r.chance(0.65))
      out[name] = r.pick([
        "Asha Rao",
        "A-1",
        "",
        "  ",
        " padded ",
        "27 October 2026",
        "line\nbreak",
        "{{name}}",
      ]);
  }
  return out;
};

writeFixture(
  "certificates_fields",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({ text: wording(r) }),
  (i) => ({
    fields: shared.fieldsIn(i.text),
    unknown: shared.unknownFields(i.text),
  }),
  400,
);

writeFixture(
  "certificates_missing",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({ text: wording(r), values: values(r) }),
  (i) => ({
    missing: shared.missingFields(i.text, i.values),
  }),
  400,
);

writeFixture(
  "certificates_fill",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({ text: wording(r), values: values(r) }),
  (i) => ({
    filled: shared.fillCertificate(i.text, i.values),
  }),
  400,
);

writeFixture(
  "certificates_prefix",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({
    text: r.pick([
      "TC",
      "A1B2C3D4",
      "ABCDEFGHI",
      "tc",
      "",
      " TC",
      "TC\n",
      "T-C",
      "É",
      "０１",
      "TC1",
      "9",
      "ABCDEFGH",
    ]),
  }),
  (i) => ({ ok: shared.PREFIX_PATTERN.test(i.text) }),
);

writeFixture(
  "certificates_number",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({
    prefix: r.pick(["TC", "ENR", "A1"]),
    year: r.pick([2024, 2026, 2100]),
    sequence: r.pick([1, 7, 12, 999, 1000, 12345, 99999]),
  }),
  (i) => ({ number: shared.certificateNumber(i.prefix, i.year, i.sequence) }),
);

const CODE_CHARS = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const code = (r: Rng): string => Array.from({ length: 16 }, () => r.pick([...CODE_CHARS])).join("");
const typed = (r: Rng): string => {
  const base = code(r);
  const kind = r.int(0, 11);
  if (kind === 0) return base.toLowerCase();
  if (kind === 1) return base.replace(/(.{4})/g, "$1-").slice(0, -1);
  if (kind === 2) return base.replace(/(.{4})/g, "$1 ").trim();
  if (kind === 3) return base.replace(/[0-9]/, "O").replace(/1/, "I");
  if (kind === 4) return base.replace(/[A-Z]/, "l").replace(/[0-9]/, "o");
  if (kind === 5) return base.slice(0, 15);
  if (kind === 6) return `${base}A`;
  if (kind === 7)
    return r.pick(["", " ", "----", "too short", "UUUUUUUUUUUUUUUU", "iiiiLLLLoooo0000", "\n"]);
  if (kind === 8) return ` ${base}\t\n`;
  if (kind === 9) return base.replace(/./, r.pick(["U", "u", "!", "é", "I", "L", "O"]));
  return base;
};

writeFixture(
  "certificates_read_code",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({ text: typed(r) }),
  (i) => ({
    code: shared.readCode(i.text),
  }),
  400,
);

writeFixture(
  "certificates_format_code",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({ code: r.chance(0.1) ? r.pick(["", "A", "ABCD", "ABCDE", "ABCDEFGH"]) : code(r) }),
  (i) => ({ formatted: shared.formatCode(i.code) }),
);

writeFixture(
  "certificates_fingerprint",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({
    hash: r.chance(0.15)
      ? r.pick(["", "ab", "abcdef0123", "0123456789abcdef"])
      : Array.from({ length: 64 }, () => r.pick([..."0123456789abcdef"])).join(""),
  }),
  (i) => ({ fingerprint: shared.fingerprintOf(i.hash) }),
);

writeFixture(
  "certificates_long_date",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({
    iso: r.pick([
      "2026-10-27",
      "2026-10-07",
      "2026-01-01",
      "2026-12-31",
      "2026-13-01",
      "2026-00-10",
      "2026-10-00",
      "",
      "nonsense",
      "2026-10",
      "2026-10-27T10:00:00Z",
      "2026-1-5",
      "1999-02-28",
      "0001-01-01",
      "2026-ab-01",
      " 2026-10-27",
      "2026-10-27 ",
      "-2026-10-27",
    ]),
  }),
  (i) => ({ date: shared.longDate(i.iso) }),
);

writeFixture(
  "certificates_seal",
  "legacy/src/certificates/certificate-seal.ts",
  (r) => {
    const text = () =>
      r.pick([
        "",
        "w-1",
        "TC-2026-0001",
        "Transfer certificate",
        "This is to certify that Asha Rao…\n\nBye",
        'quote" and \\ slash',
        "日本語 😀",
        "tab\tnew\nline",
        "\u2028\u2029",
        "\u0001\u001f\u007f",
        "</script>",
      ]);
    return {
      workspaceId: text(),
      number: text(),
      kind: r.pick(["transfer", "letter", ""]),
      title: text(),
      body: text(),
      studentName: text(),
      issuedOn: r.pick(["2026-10-27", ""]),
      signatoryName: text(),
      signatoryTitle: text(),
      templateVersionId: text(),
      verificationCode: code(r),
    };
  },
  (i) => ({ seal: sealOf(i) }),
  400,
);
