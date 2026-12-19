/**
 * The mail this process sends, and the invitations that sit beside it. Ported from
 * the earlier API; `test/mail/mail-parity.test.ts` holds the words to what it produced, so removing that API
 * left the sign-in mail intact. Only the sign-in mail is sent from here today; the invitation mail is sent by the members module until that moves.
 */
import { MASCOT_PNG_BASE64, WORDMARK_PNG_BASE64 } from "../assets/brand.js";
import { CID, type MailContent, type Note, type Tone } from "./content.js";
import { renderMail } from "./layout.js";
import { COLOR } from "./tokens.js";
import type { InlineImage } from "../types.js";

const BRAND_NAME = "Slatepencil";

/** The two pictures every message carries; the layout refers to them as `cid:` images. */
const INLINE: readonly InlineImage[] = [
  {
    cid: CID.wordmark,
    filename: "slatepencil.png",
    contentType: "image/png",
    base64: WORDMARK_PNG_BASE64,
  },
  { cid: CID.mascot, filename: "mascot.png", contentType: "image/png", base64: MASCOT_PNG_BASE64 },
];

/** What each kind of message is dressed in, so a person knows which it is before reading a word. */
const TONES = {
  sunny: { hero: COLOR.yellowSoft, panel: COLOR.night, panelText: COLOR.inverted },
  sky: { hero: COLOR.skySoft, panel: COLOR.yellow, panelText: COLOR.ink },
  rose: { hero: COLOR.accentSoft, panel: COLOR.accentSolid, panelText: COLOR.inverted },
  peach: { hero: COLOR.orangeSoft, panel: COLOR.night, panelText: COLOR.inverted },
} as const satisfies Record<string, Tone>;

const SIGN_OFF = "The Slatepencil team";

function displayName(name: string | null | undefined): string {
  const trimmed = (name ?? "").trim();
  if (!trimmed) return "";
  return `, ${trimmed.split(/\s+/)[0] ?? trimmed}`;
}

const note = (color: string, heading: string, body: string): Note => ({ color, heading, body });

/** The plain-text twin of a message: the same words, in the same order, without the dressing. */
function plainText(content: MailContent, extra: readonly string[] = []): string {
  return [
    content.heading,
    "",
    ...content.paragraphs.flatMap((paragraph) => [paragraph, ""]),
    ...(content.code ? [content.code, ""] : []),
    ...(content.action ? [`${content.action.label}:`, content.action.url, ""] : []),
    ...(content.fineprint ? [content.fineprint, ""] : []),
    ...extra,
    ...(content.facts ? [content.facts.map((f) => `${f.label}: ${f.value}`).join("\n"), ""] : []),
    ...(content.chips ? [`${content.chipsLabel ?? ""}: ${content.chips.join(", ")}`, ""] : []),
    ...(content.notes
      ? content.notes.flatMap((n) => [
          `${/[.?!]$/.test(n.heading) ? n.heading : `${n.heading}.`} ${n.body}`,
          "",
        ])
      : []),
    ...content.closing.flatMap((line) => [line, ""]),
  ]
    .join("\n")
    .trimEnd();
}

function message(subject: string, homeUrl: string, content: Omit<MailContent, "homeUrl">) {
  const full: MailContent = {
    ...content,
    closing: [...content.closing, SIGN_OFF],
    homeUrl,
  };
  return { subject, html: renderMail(full), text: plainText(full), inline: INLINE };
}

interface CodeEmailInput {
  /** The web app the logo and the footer link to. */
  homeUrl: string;
  code: string;
  name?: string | null;
  expiresInMinutes: number;
  purpose: "sign-in" | "two-step verification" | "email verification" | "email change";
}

const CODE_COPY = {
  "sign-in": {
    scene: "poster",
    eyebrow: "Sign-in code",
    heading: "Your sign-in code",
    tone: TONES.sunny,
  },
  "two-step verification": {
    scene: "steps",
    eyebrow: "Two-step code",
    heading: "Your two-step code",
    tone: TONES.rose,
  },
  "email verification": {
    scene: "letter",
    eyebrow: "Email check",
    heading: "Your email confirmation code",
    tone: TONES.sky,
  },
  "email change": {
    scene: "switch",
    eyebrow: "New email",
    heading: "Your new email code",
    tone: TONES.peach,
  },
} as const;

export function otpEmail({ code, name, expiresInMinutes, purpose, homeUrl }: CodeEmailInput) {
  const { scene, eyebrow, heading, tone } = CODE_COPY[purpose];

  const lead =
    purpose === "sign-in"
      ? `Enter this code to sign in to ${BRAND_NAME}${displayName(name)}.`
      : purpose === "two-step verification"
        ? `${BRAND_NAME} needs this code as the second step of your sign-in.`
        : purpose === "email change"
          ? `Enter this code to make this the email address of your ${BRAND_NAME} account${displayName(name)}.`
          : `Enter this code to confirm this email address belongs to you.`;

  const expiresIn = `The code expires in ${expiresInMinutes} minute${expiresInMinutes === 1 ? "" : "s"}.`;

  return message(`${heading}: ${code}`, homeUrl, {
    scene,
    preheader: `${code} is your ${BRAND_NAME} code.`,
    eyebrow,
    heading,
    tone,
    paragraphs: [lead],
    code,
    fineprint: expiresIn,
    notes:
      purpose === "email change"
        ? [
            note(
              COLOR.line,
              "Until you enter the code",
              "Your account keeps its old address, and you sign in with it as before.",
            ),
            note(
              COLOR.orangeNote,
              "After you enter it",
              "This address becomes the email address of your account.",
            ),
          ]
        : [
            note(
              COLOR.orangeNote,
              "Do not share this code",
              `${BRAND_NAME} never asks for it by phone, chat or email. Type it only on the page that requested it.`,
            ),
            note(
              COLOR.skyNote,
              "Did not request it?",
              "Ignore this email. Without the code, nothing changes on your account.",
            ),
          ],
    closing: ["If codes keep arriving that you did not ask for, change your password."],
  });
}

interface ResetEmailInput {
  homeUrl: string;
  url: string;
  name?: string | null;
}

export function resetPasswordEmail({ url, name, homeUrl }: ResetEmailInput) {
  return message(`Reset your ${BRAND_NAME} password`, homeUrl, {
    scene: "reset",
    preheader: `Choose a new ${BRAND_NAME} password.`,
    eyebrow: "Password reset",
    heading: `Reset your password${displayName(name)}`,
    tone: TONES.rose,
    paragraphs: [
      `Choose a new password for your ${BRAND_NAME} account. Your current password keeps working until you finish.`,
    ],
    action: { label: "Choose a new password", url },
    fineprint: `The link stops working in 1 hour. If you did not ask to reset your password, ignore this email and nothing changes.`,
    notes: [
      note(
        COLOR.orangeNote,
        "Choosing a password",
        "Use at least 10 characters. A few unrelated words are easier to remember and harder to guess than one short word.",
      ),
      note(
        COLOR.skyNote,
        "Other devices",
        "A new password signs you out of every other device you are signed in on.",
      ),
    ],
    closing: [
      `${BRAND_NAME} never sends a password by email. If a message asks for yours, do not reply to it.`,
    ],
  });
}

interface InvitationEmailInput {
  homeUrl: string;
  url: string;
  workspaceName: string;
  inviterName: string;
  roleLabel: string;
  expiresInDays: number;
}

const INVITATION_CLOSING = ["If you do not know who invited you, ignore this email."];

export function invitationEmail({
  homeUrl,
  url,
  workspaceName,
  inviterName,
  roleLabel,
  expiresInDays,
}: InvitationEmailInput) {
  return message(`${inviterName} invited you to ${workspaceName} on ${BRAND_NAME}`, homeUrl, {
    scene: "ticket",
    preheader: `Join ${workspaceName} on ${BRAND_NAME}.`,
    eyebrow: "You are invited",
    heading: `Join ${workspaceName}`,
    tone: TONES.sunny,
    paragraphs: [
      `${inviterName} invited you to ${workspaceName} on ${BRAND_NAME} as ${roleLabel}.`,
    ],
    facts: [
      { label: "Role", value: roleLabel },
      { label: "Invited by", value: inviterName },
      { label: "Valid for", value: `${expiresInDays} days` },
    ],
    action: { label: "Accept invitation", url },
    fineprint: `The invitation expires in ${expiresInDays} days. If you were not expecting it, ignore this email.`,
    notes: [
      note(
        COLOR.orangeNote,
        `Your role: ${roleLabel}`,
        "The role decides what you can see and change in the workspace.",
      ),
      note(
        COLOR.skyNote,
        "Your account",
        "If you do not have a Slatepencil account yet, you choose a name and password when you accept. If you do, sign in with this address first.",
      ),
    ],
    closing: INVITATION_CLOSING,
  });
}

/**
 * The invitation a parent gets from the institution: it opens the portal, not the staff workspace.
 * It is written in the institution's words (`terms`): a college's families read "college".
 */
export function parentInvitationEmail({
  homeUrl,
  url,
  workspaceName,
  expiresInDays,
  terms,
}: Pick<InvitationEmailInput, "url" | "workspaceName" | "expiresInDays" | "homeUrl"> & {
  terms: { institution: string; parents: string; timetable: string; notices: string };
}) {
  return message(`${workspaceName} invited you to the parent portal`, homeUrl, {
    scene: "portal",
    preheader: `Follow your child's ${terms.institution} day on ${BRAND_NAME}.`,
    eyebrow: "Parent portal",
    heading: `The ${workspaceName} parent portal`,
    tone: TONES.sky,
    paragraphs: [
      `${workspaceName} has set you up on ${BRAND_NAME}, the ${terms.institution}'s portal for ${terms.parents}.`,
    ],
    chipsLabel: "What you can see",
    chips: ["Attendance", "Fees and payments", terms.timetable, "Results", terms.notices],
    action: { label: "Open the portal", url },
    fineprint: `The link expires in ${expiresInDays} days. If you were not expecting it, ignore this email.`,
    notes: [
      note(
        COLOR.accentNote,
        "Nothing to install",
        "The portal opens in your browser, on a phone or a computer.",
      ),
    ],
    closing: INVITATION_CLOSING,
  });
}
