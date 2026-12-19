import { phrase, type Terms } from "@/lib/institution";

/**
 * Certificates as they cross the API. A template is the institution's wording for one kind of
 * certificate, kept in versions; a certificate is prepared from a template for one person, then
 * issued by someone who signs for the institution. Issuing freezes the wording, gives it its
 * number and a code anyone can check it with; after that it can only be revoked or replaced.
 *
 * A template's wording holds fields in double braces, `{{name}}`, filled from the person's record
 * when the certificate is issued.
 */

export type CertificateKind = "enrolment" | "transfer" | "character" | "completion" | "letter";

export type CertificateStatus = "draft" | "issued" | "revoked";

export type CertificateField =
  | "name"
  | "idNumber"
  | "dateOfBirth"
  | "group"
  | "joinedOn"
  | "academicYear"
  | "guardianName"
  | "institution"
  | "issuedOn"
  | "number"
  | "purpose"
  | "remarks";

export interface CertificateFieldInfo {
  /** What the field is called in the template editor: a phrase template (`phrase`). */
  label: string;
  /** Left out of the wording when empty, instead of stopping the certificate being issued. */
  optional: boolean;
}

export const CERTIFICATE_FIELDS: Record<CertificateField, CertificateFieldInfo> = {
  name: { label: "Full name", optional: false },
  idNumber: { label: "{IdNumber}", optional: false },
  dateOfBirth: { label: "Date of birth", optional: false },
  group: { label: "{Group}", optional: false },
  joinedOn: { label: "{JoinDate}", optional: false },
  academicYear: { label: "{AcademicYear}", optional: false },
  guardianName: { label: "{Guardian}", optional: false },
  institution: { label: "Name of the {institution}", optional: false },
  issuedOn: { label: "Date of issue", optional: false },
  number: { label: "Certificate number", optional: false },
  purpose: { label: "Purpose or reason", optional: false },
  remarks: { label: "Remarks", optional: true },
};

export const CERTIFICATE_FIELD_IDS = Object.keys(CERTIFICATE_FIELDS) as CertificateField[];

/** The values a certificate is filled with; a field with no value is left out of the map. */
export type CertificateValues = Partial<Record<CertificateField, string>>;

export interface CertificateKindInfo {
  label: string;
  /** What it is for, in the template editor: a phrase template. */
  hint: string;
  /** The start of each number, `TC-2026-0001`, until the institution chooses its own. */
  prefix: string;
  /** The heading and the wording a new template starts from: phrase templates with fields. */
  title: string;
  body: string;
}

export const CERTIFICATE_KINDS: Record<CertificateKind, CertificateKindInfo> = {
  enrolment: {
    label: "Enrolment certificate",
    hint: "Confirms {a person} is enrolled here, often asked for as a bonafide certificate",
    prefix: "ENR",
    title: "Certificate of enrolment",
    body: [
      "This is to certify that {{name}}, {idNumber} {{idNumber}}, is {a person} of {{institution}}, enrolled in {{group}} for the {academicYear} {{academicYear}}.",
      "It is issued on request, for the purpose of {{purpose}}.",
      "{{remarks}}",
    ].join("\n\n"),
  },
  transfer: {
    label: "Transfer certificate",
    hint: "Given when {a person} leaves, for the next {institution} to admit them",
    prefix: "TC",
    title: "Transfer certificate",
    body: [
      "This is to certify that {{name}}, {idNumber} {{idNumber}}, born on {{dateOfBirth}}, was {a person} of {{institution}} from {{joinedOn}}, and was last enrolled in {{group}}.",
      "{Guardian}: {{guardianName}}.",
      "Reason for leaving: {{purpose}}.",
      "{{remarks}}",
    ].join("\n\n"),
  },
  character: {
    label: "Character certificate",
    hint: "Speaks for the conduct of {a person} while they were here",
    prefix: "CC",
    title: "Character certificate",
    body: [
      "This is to certify that {{name}}, {idNumber} {{idNumber}}, has been {a person} of {{institution}}, enrolled in {{group}}.",
      "To the best of our knowledge, their character and conduct while with us have been good.",
      "{{remarks}}",
    ].join("\n\n"),
  },
  completion: {
    label: "Completion certificate",
    hint: "Confirms {a person} completed a {group}",
    prefix: "COM",
    title: "Certificate of completion",
    body: [
      "This is to certify that {{name}}, {idNumber} {{idNumber}}, completed {{group}} at {{institution}} in the {academicYear} {{academicYear}}.",
      "{{remarks}}",
    ].join("\n\n"),
  },
  letter: {
    label: "Letter",
    hint: "Any other letter about {a person}, in the {institution}'s name",
    prefix: "LTR",
    title: "To whom it may concern",
    body: [
      "{{name}}, {idNumber} {{idNumber}}, is {a person} of {{institution}}, enrolled in {{group}}.",
      "{{remarks}}",
    ].join("\n\n"),
  },
};

export const CERTIFICATE_KIND_IDS = Object.keys(CERTIFICATE_KINDS) as CertificateKind[];

export const CERTIFICATE_STATUS_LABELS: Record<CertificateStatus, string> = {
  draft: "Draft",
  issued: "Issued",
  revoked: "Revoked",
};

const FIELD = /\{\{\s*([A-Za-z]+)\s*\}\}/g;
const WHOLE_FIELD = /^\{\{\s*[A-Za-z]+\s*\}\}$/;

const isField = (name: string): name is CertificateField => Object.hasOwn(CERTIFICATE_FIELDS, name);

/** The fields a wording uses, each once, in the order they first appear. */
export function fieldsIn(text: string): CertificateField[] {
  const found = [...text.matchAll(FIELD)].map((match) => match[1] ?? "").filter(isField);
  return [...new Set(found)];
}

/** Names in double braces that are not fields: typing mistakes, said back to the person. */
export function unknownFields(text: string): string[] {
  const names = [...text.matchAll(FIELD)].map((match) => match[1] ?? "");
  return [...new Set(names.filter((name) => !isField(name)))];
}

/** The fields a wording needs that have no value, so the certificate cannot be issued yet. */
export function missingFields(text: string, values: CertificateValues): CertificateField[] {
  return fieldsIn(text).filter(
    (field) => !CERTIFICATE_FIELDS[field].optional && !values[field]?.trim(),
  );
}

/**
 * The wording with its fields filled in. A field with no value is left blank, and a paragraph
 * left with nothing in it goes, so an empty optional field leaves no gap.
 */
export function fillCertificate(text: string, values: CertificateValues): string {
  const filled = text.replace(FIELD, (_whole, name: string) =>
    isField(name) ? (values[name]?.trim() ?? "") : "",
  );
  return filled
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph !== "")
    .join("\n\n");
}

/** A wording with its concepts said in the institution's words; its fields stay as they are. */
function sayTemplate(text: string, terms: Terms): string {
  return text
    .split(/(\{\{\s*[A-Za-z]+\s*\}\})/)
    .map((part) => (WHOLE_FIELD.test(part) ? part : phrase(part, terms)))
    .join("");
}

/** The heading and wording a new template of a kind starts from, in the institution's words. */
export function startingTemplate(kind: CertificateKind, terms: Terms) {
  const info = CERTIFICATE_KINDS[kind];
  return { title: sayTemplate(info.title, terms), body: sayTemplate(info.body, terms) };
}

/** What starts a certificate number: one to eight capital letters or digits. */
export const PREFIX_PATTERN = /^[A-Z0-9]{1,8}$/;

/** `TC-2026-0007`: the template's prefix, the year of issue and the count within both. */
export const certificateNumber = (prefix: string, year: number, sequence: number): string =>
  `${prefix}-${year}-${String(sequence).padStart(4, "0")}`;

/** The letters a checking code is written in: Crockford's base 32, no I, L, O or U. */
export const CODE_ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/** How long a checking code is, without its dashes. */
const CODE_LENGTH = 16;

/** `7KQ2-M9XD-…`: a code in groups of four, the way it is printed. */
export const formatCode = (code: string): string => code.match(/.{1,4}/g)?.join("-") ?? code;

/**
 * A code as someone typed it, made comparable: capitals, no spaces or dashes, and the letters
 * people confuse with digits read as those digits. Anything that cannot be a code is null.
 */
export function readCode(input: string): string | null {
  const code = input.toUpperCase().replace(/[\s-]/g, "").replace(/O/g, "0").replace(/[IL]/g, "1");
  if (code.length !== CODE_LENGTH) return null;
  return [...code].every((letter) => CODE_ALPHABET.includes(letter)) ? code : null;
}

/** Where on the web app anyone checks a certificate, with its code. */
export const checkPath = (code: string): string => `/verify-certificate/${formatCode(code)}`;

/** The start of a content hash, in groups of four, short enough to print and compare by eye. */
export const fingerprintOf = (hash: string): string =>
  (
    hash
      .slice(0, 16)
      .toUpperCase()
      .match(/.{1,4}/g) ?? []
  ).join(" ");

const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

/** `27 October 2026`: a day written out, as it reads on paper whatever the date setting. */
export function longDate(isoDate: string): string {
  const [year, month, day] = isoDate.slice(0, 10).split("-").map(Number);
  if (!year || !month || !day) return "";
  return `${day} ${MONTHS[month - 1] ?? ""} ${year}`;
}

/** One version of a template's wording. Versions are never changed, only added. */
interface CertificateTemplateVersionDto {
  id: string;
  version: number;
  title: string;
  body: string;
  signatoryName: string;
  signatoryTitle: string;
  createdByName: string;
  createdAt: string;
}

export interface CertificateTemplateDto {
  id: string;
  kind: CertificateKind;
  name: string;
  prefix: string;
  archived: boolean;
  /** The wording certificates are issued with now. */
  current: CertificateTemplateVersionDto;
  /** How many certificates were issued from it, in any version. */
  issuedCount: number;
}

export interface CertificateTemplateDetailDto extends CertificateTemplateDto {
  /** Every version, newest first. */
  versions: CertificateTemplateVersionDto[];
}

/** A certificate as it appears in the register. */
export interface CertificateDto {
  id: string;
  kind: CertificateKind;
  status: CertificateStatus;
  /** Given when it is issued. */
  number: string | null;
  title: string;
  template: { id: string; name: string; version: number | null };
  student: { id: string | null; name: string; className: string };
  purpose: string;
  remarks: string;
  request: { id: string; number: number } | null;
  preparedByName: string;
  /** The institution's calendar day it was issued on. */
  issuedOn: string | null;
  issuedAt: string | null;
  issuedByName: string;
  revokedAt: string | null;
  revokedByName: string;
  revokeReason: string;
  /** The certificate this one replaces, and the one that replaced it. */
  replaces: { id: string; number: string | null } | null;
  replacedBy: { id: string; number: string | null; status: CertificateStatus } | null;
  createdAt: string;
  /** What the person asking may do with it now. */
  can: { edit: boolean; issue: boolean; revoke: boolean; reissue: boolean; discard: boolean };
}

/** A certificate as it opens: its wording and, once issued, how it is checked. */
export interface CertificateDetailDto extends CertificateDto {
  /** The wording as issued, or for a draft as it would be issued today. */
  body: string;
  signatory: { name: string; title: string };
  /** Fields the wording needs that the record does not have yet. Always empty once issued. */
  missing: CertificateField[];
  verification: { code: string; url: string; fingerprint: string } | null;
}

/** A certificate and its letterhead, set out to print. */
export interface CertificatePaperDto {
  certificate: CertificateDetailDto;
  institution: {
    name: string;
    address: string;
    city: string;
    state: string;
    pinCode: string;
    phone: string;
    email: string;
    logo: string | null;
    /** The heading picture the institution uploaded for its certificates, drawn above the wording. */
    header: string | null;
  };
}

/** What anyone with a certificate's code is told about it. */
export interface CertificateCheckDto {
  status: "issued" | "revoked";
  /** The wording in the register still matches the hash taken when it was issued. */
  intact: boolean;
  number: string;
  title: string;
  holder: string;
  institution: string;
  issuedOn: string;
  revokedOn: string | null;
  /** The certificate that replaced this one, when it was replaced. */
  replacedBy: string | null;
  fingerprint: string;
}
