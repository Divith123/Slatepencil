import { describe, expect, it } from "vitest";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import {
  invitationEmail,
  otpEmail,
  parentInvitationEmail,
  resetPasswordEmail,
} from "../../src/mail/templates/templates.js";

/**
 * `apps/api/parity/fixtures/auth_mail.json` holds what `legacy/src/email/templates/templates.ts` (the retired NestJS API) produced for
 * these inputs: subject and plain text exactly, the HTML by its SHA-256 (the year in the footer
 * replaced by YYYY). The release HTML digest also includes the current theme palette.
 */

interface Output {
  subject: string;
  text: string;
  htmlSha256: string;
  inline: string[];
}

interface Rendered {
  subject: string;
  text: string;
  html: string;
  inline: readonly { cid: string }[];
}

function digest(mail: Rendered): Output {
  return {
    subject: mail.subject,
    text: mail.text,
    htmlSha256: createHash("sha256")
      .update(mail.html.replace(/© \d{4} ONEDOT/, "© YYYY ONEDOT"))
      .digest("hex"),
    inline: mail.inline.map((image) => image.cid),
  };
}

type Expected = Output & { releaseHtmlSha256: string };

type Recorded =
  | { name: "otp"; input: Parameters<typeof otpEmail>[0]; output: Expected }
  | { name: "reset"; input: Parameters<typeof resetPasswordEmail>[0]; output: Expected }
  | { name: "invitation"; input: Parameters<typeof invitationEmail>[0]; output: Expected }
  | {
      name: "parentInvitation";
      input: Omit<Parameters<typeof parentInvitationEmail>[0], "terms"> & {
        profile: unknown;
      };
      output: Expected & { invitationWords: Parameters<typeof parentInvitationEmail>[0]["terms"] };
    };

const { cases } = JSON.parse(
  readFileSync(new URL("../../../parity/fixtures/auth_mail.json", import.meta.url), "utf8"),
) as { cases: Recorded[] };

function render(entry: Recorded): Rendered {
  switch (entry.name) {
    case "otp":
      return otpEmail(entry.input);
    case "reset":
      return resetPasswordEmail(entry.input);
    case "invitation":
      return invitationEmail(entry.input);
    case "parentInvitation": {
      return parentInvitationEmail({ ...entry.input, terms: entry.output.invitationWords });
    }
  }
}

describe("the mail reads as it did in the legacy API", () => {
  for (const name of ["otp", "reset", "invitation", "parentInvitation"]) {
    const ofKind = cases.filter((entry) => entry.name === name);

    it(`${name}: ${ofKind.length} recorded messages, word for word`, () => {
      expect(ofKind.length).toBeGreaterThan(0);
      for (const entry of ofKind) {
        const { subject, text, inline, releaseHtmlSha256 } = entry.output;
        expect(digest(render(entry))).toEqual({
          subject,
          text,
          inline,
          htmlSha256: releaseHtmlSha256,
        });
      }
    });
  }

  it("covers all four ways a code is asked for, and the invitations", () => {
    const purposes = new Set(
      cases.flatMap((entry) => (entry.name === "otp" ? [entry.input.purpose] : [])),
    );
    expect([...purposes].toSorted()).toEqual([
      "email change",
      "email verification",
      "sign-in",
      "two-step verification",
    ]);
  });

  it("puts the code and the link where a person reading the plain text finds them", () => {
    const code = otpEmail({
      code: "482913",
      expiresInMinutes: 5,
      purpose: "email verification",
      homeUrl: "http://localhost:3000",
    });
    expect(code.subject).toBe("Your email confirmation code: 482913");
    expect(code.text).toMatch(/^482913$/m);

    const reset = resetPasswordEmail({
      url: "http://localhost:4001/api/auth/reset-password/TOKEN?callbackURL=x",
      homeUrl: "http://localhost:3000",
    });
    expect(reset.subject).toBe("Reset your Slatepencil password");
    expect(reset.text).toContain(
      "http://localhost:4001/api/auth/reset-password/TOKEN?callbackURL=x",
    );
  });
});
