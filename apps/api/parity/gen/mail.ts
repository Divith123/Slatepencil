/**
 * The mail templates the worker sends, run through the REAL legacy functions: subject and plain
 * text exactly, the HTML by its SHA-256 (a page is about 10 KB; `mail_html_samples` keeps six of
 * them whole so a divergence can be read).
 *
 *   tsx parity/gen/mail.ts
 */
import { createHash } from "node:crypto";
import {
  approvalEmail,
  messageEmail,
  noticeReminderEmail,
  webhookAlertEmail,
} from "../legacy/src/email/templates/notifications.ts";
import {
  absenceEmail,
  invitationEmail,
  parentInvitationEmail,
} from "../legacy/src/email/templates/templates.ts";
import { termsFor } from "../../../../apps/web/src/lib/institution/index.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const YEAR = new Date().getFullYear();

const PROFILES = [
  {},
  { type: "school", kind: "k12", countryCode: "US" },
  { type: "school", kind: "k12", countryCode: "IN" },
  { type: "college" },
  { type: "university" },
  { type: "training" },
  { type: "other" },
];
const NAMES = [
  "Asha Rao",
  "Ben O'Neil",
  "Çağla Şahin",
  "李 小龍",
  "Zoë & Max <3",
  "Dr. {Strange}",
  'Quote "Q" Smith',
  "a{{b}}c",
  "Ünï",
  "x".repeat(90),
  "Ana",
  "   spaced   name  ",
];
const SCHOOLS = [
  "Green Valley School",
  "St. Mary's <High>",
  "Tüv & Söhne",
  "{Academy}",
  "Maple",
  "東京学園",
  "A",
  "School with a rather long name that goes on and on and on",
];
const TITLES = [
  "Field trip to the museum",
  "Leave: 3 days",
  'Budget "Q3" & more',
  "Buy {laptops}",
  "Ünï request",
  "x".repeat(120),
];
const REASONS = [
  "The last 10 attempts all failed.",
  "The receiver answered that it is gone (410).",
  "A <b>bold</b> reason & more",
];
const ROLES = ["Teacher", "Administrator", "Accountant", "Front desk", "Admin & HR"];
const DATES = ["2026-03-04", "2026-12-31", "1 March 2026", "2026-02-29"];
const HOMES = [
  "https://app.example.test",
  "http://localhost:3000",
  "https://x.example/app?a=1&b=2",
];
const KINDS = ["waiting", "escalated", "approved", "rejected"] as const;

type Terms = ReturnType<typeof termsFor>;
const words = (terms: Terms) => ({
  institutionOne: terms.institution.one,
  guardianOne: terms.guardian.one,
  parentMany: terms.parent.many,
  noticeOne: terms.notice.one,
  noticeMany: terms.notice.many,
  timetable: terms.modules.timetable,
});
const link = (home: string, path: string) => new URL(path, home).href;

interface Out {
  subject: string;
  text: string;
  html: string;
}
// `profile` is only for the legacy side (it needs the whole `Terms`); Rust reads `words`.
type Input = Record<string, any> & { profile: Record<string, string>; homeUrl: string };
interface Template {
  make: (r: Rng) => Record<string, unknown>;
  run: (input: Input, terms: Terms) => Out;
}

const base = (r: Rng) => {
  const profile = r.pick(PROFILES);
  return {
    homeUrl: r.pick(HOMES),
    workspaceName: r.pick(SCHOOLS),
    profile,
    words: words(termsFor(profile)),
    year: YEAR,
  };
};

const TEMPLATES: Record<string, Template> = {
  absence: {
    make: (r) => ({
      ...base(r),
      date: r.pick(DATES),
      names: Array.from({ length: r.int(1, 4) }, () => r.pick(NAMES)),
    }),
    run: (i, terms) =>
      absenceEmail({
        homeUrl: i.homeUrl,
        workspaceName: i.workspaceName,
        date: i.date,
        names: i.names,
        terms,
      }),
  },
  invitation: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        url: `${b.homeUrl}/invite/${r.int(1000, 9999)}tok`,
        inviterName: r.pick(NAMES),
        roleLabel: r.pick(ROLES),
        expiresInDays: r.pick([1, 7, 14]),
      };
    },
    run: (i) => invitationEmail(i as Parameters<typeof invitationEmail>[0]),
  },
  parent_invitation: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        url: `${b.homeUrl}/invite/${r.int(1000, 9999)}tok`,
        expiresInDays: r.pick([1, 7, 14]),
      };
    },
    run: (i, terms) =>
      parentInvitationEmail({
        homeUrl: i.homeUrl,
        url: i.url,
        workspaceName: i.workspaceName,
        expiresInDays: i.expiresInDays,
        terms,
      }),
  },
  approval: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        kind: r.pick(KINDS),
        title: r.pick(TITLES),
        requester: r.pick(NAMES),
        stepName: r.pick(["Head of department", "Principal", "", "Step {1}"]),
        url: link(b.homeUrl, `/approvals/${r.int(100, 999)}`),
      };
    },
    run: (i, terms) =>
      approvalEmail({
        homeUrl: i.homeUrl,
        workspaceName: i.workspaceName,
        kind: i.kind,
        title: i.title,
        requester: i.requester,
        stepName: i.stepName,
        url: i.url,
        terms,
      }),
  },
  webhook_alert: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        webhookName: r.pick(TITLES),
        reason: r.pick(REASONS),
        url: link(b.homeUrl, `/settings/integrations/webhooks/${r.int(100, 999)}`),
      };
    },
    run: (i, terms) =>
      webhookAlertEmail({
        homeUrl: i.homeUrl,
        workspaceName: i.workspaceName,
        webhookName: i.webhookName,
        reason: i.reason,
        url: i.url,
        terms,
      }),
  },
  notice_reminder: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        title: r.pick(TITLES),
        url: r.chance(0.5)
          ? link(b.homeUrl, "/portal/notices")
          : link(b.homeUrl, "/notices?open=n1"),
      };
    },
    run: (i, terms) =>
      noticeReminderEmail({
        homeUrl: i.homeUrl,
        workspaceName: i.workspaceName,
        title: i.title,
        url: i.url,
        terms,
      }),
  },
  message: {
    make: (r) => {
      const b = base(r);
      return {
        ...b,
        childName: r.pick(NAMES),
        urgent: r.chance(0.4),
        needsAcknowledgement: r.chance(0.5),
        url: link(b.homeUrl, `/portal/messages/${r.int(100, 999)}`),
      };
    },
    run: (i, terms) =>
      messageEmail({
        homeUrl: i.homeUrl,
        workspaceName: i.workspaceName,
        childName: i.childName,
        url: i.url,
        urgent: i.urgent,
        needsAcknowledgement: i.needsAcknowledgement,
        terms,
      }),
  },
};

// Preserve the legacy HTML byte-for-byte apart from the approved Noto declarations.
function withCurrentFonts(html: string): string {
  return html
    .replaceAll(
      /font-family:(?:'Open Sans', |Inter, )?Helvetica, Arial, sans-serif;/g,
      "font-family:'Noto Sans';",
    )
    .replace(
      "https://fonts.googleapis.com/css?family=Open+Sans:400,600,700%7CInter:400,500&amp;display=swap",
      "https://fonts.googleapis.com/css2?family=Noto+Sans:wght@400;500;600;700&amp;display=swap",
    )
    .replace("<style>*{font-family:Arial,sans-serif!important}</style>", "")
    .replace(
      "html,body{margin:0!important;padding:0!important}",
      "html,body{margin:0!important;padding:0!important;font-family:'Noto Sans'}",
    );
}

const sha = (html: string) => createHash("sha256").update(html).digest("hex");

for (const [name, template] of Object.entries(TEMPLATES)) {
  writeFixture(
    `mail_${name}`,
    "legacy/src/email/templates",
    (r) => template.make(r) as Input,
    (input) => {
      const out = template.run(input, termsFor(input.profile));
      const html = withCurrentFonts(out.html);
      return {
        subject: out.subject,
        text: out.text,
        htmlSha256: sha(html),
        htmlBytes: Buffer.byteLength(html),
      };
    },
  );
}

const NAMES_IN_ORDER = Object.keys(TEMPLATES);
writeFixture(
  "mail_html_samples",
  "legacy/src/email/templates",
  (r, seed) => {
    const template = NAMES_IN_ORDER[(seed - 1) % NAMES_IN_ORDER.length]!;
    return { template, ...TEMPLATES[template]!.make(r) } as Input & { template: string };
  },
  (input) => {
    const out = TEMPLATES[input.template]!.run(input, termsFor(input.profile));
    return { subject: out.subject, text: out.text, html: withCurrentFonts(out.html) };
  },
  NAMES_IN_ORDER.length,
);
