import { describe, expect, it } from "vitest";
import { createLogger } from "../../src/log.js";
import {
  createMailer,
  LogMailer,
  redactAddress,
  ResendMailer,
  SmtpMailer,
} from "../../src/mail/mailer.js";
import { otpEmail } from "../../src/mail/templates/templates.js";
import { testConfig } from "../support/harness.js";

const message = {
  to: "asha.rao@example.test",
  ...otpEmail({
    code: "482913",
    expiresInMinutes: 5,
    purpose: "sign-in",
    homeUrl: "http://localhost:3000",
  }),
};

const email = testConfig("postgres://unused").email;

describe("the address in a log line", () => {
  it("keeps the first letter and the domain, which is enough to tell mailboxes apart", () => {
    expect(redactAddress("asha.rao@example.test")).toBe("a***@example.test");
    expect(redactAddress("a@b.test")).toBe("a***@b.test");
  });

  it("is masked entirely when it is not an address", () => {
    expect(redactAddress("@example.test")).toBe("***");
    expect(redactAddress("no-at-sign")).toBe("***");
    expect(redactAddress("")).toBe("***");
  });
});

describe("the default mailer", () => {
  it("delivers nothing and writes a line that cannot sign anyone in", async () => {
    const lines: string[] = [];
    const mailer = new LogMailer(createLogger({ json: false, write: (line) => lines.push(line) }));
    const result = await mailer.send(message);

    expect(result.driver).toBe("log");
    expect(result.id).toMatch(/^log-/);
    expect(lines).toHaveLength(1);
    const line = lines[0] ?? "";
    expect(line).toContain("a***@example.test");
    expect(line).not.toContain("asha.rao");
    expect(line).not.toContain("482913");
    expect(line).not.toContain(message.subject);
    expect(line).not.toContain("http");
  });

  it("is what the log driver builds, and the real transports only when named", () => {
    const logger = createLogger({ json: false, write: () => {} });
    expect(createMailer({ ...email, driver: "log" }, logger)).toBeInstanceOf(LogMailer);
    expect(createMailer({ ...email, driver: "smtp" }, logger)).toBeInstanceOf(SmtpMailer);
    expect(createMailer({ ...email, driver: "resend" }, logger)).toBeInstanceOf(ResendMailer);
  });
});

describe("the SMTP transport", () => {
  it("hands the message to the transport with the pictures inline", async () => {
    const sent: Record<string, unknown>[] = [];
    const mailer = new SmtpMailer(email, {
      sendMail: (options: Record<string, unknown>) => {
        sent.push(options);
        return Promise.resolve({ messageId: "<id@example.test>" });
      },
    } as never);
    const result = await mailer.send(message);

    expect(result).toEqual({ id: "<id@example.test>", driver: "smtp" });
    const [options] = sent;
    expect(options?.from).toBe(email.from);
    expect(options?.to).toBe(message.to);
    expect(options?.subject).toBe(message.subject);
    expect(options?.text).toBe(message.text);
    const attachments = options?.attachments as { cid: string; contentDisposition: string }[];
    expect(attachments.map((a) => a.cid).toSorted()).toEqual(
      message.inline.map((i) => i.cid).toSorted(),
    );
    expect(attachments.every((a) => a.contentDisposition === "inline")).toBe(true);
  });
});

describe("an SMTP failure", () => {
  it("is reported by its code, without the recipient or the server's reply", async () => {
    const mailer = new SmtpMailer(email, {
      sendMail: () =>
        Promise.reject(
          Object.assign(new Error("Invalid recipient asha.rao@example.test: 550 no such user"), {
            code: "EENVELOPE",
          }),
        ),
    } as never);
    const failure = await mailer.send(message).catch((error: Error) => error);
    expect((failure as Error).message).toBe("SMTP delivery failed (EENVELOPE).");
  });
});

describe("the Resend transport", () => {
  it("posts the message with the key as a bearer token", async () => {
    const calls: { url: string; init: RequestInit }[] = [];
    const mailer = new ResendMailer({ ...email, resendApiKey: "key-synthetic" }, (async (
      url: string,
      init: RequestInit,
    ) => {
      calls.push({ url, init });
      return Response.json({ id: "resend-1" });
    }) as never);
    const result = await mailer.send(message);

    expect(result).toEqual({ id: "resend-1", driver: "resend" });
    expect(calls[0]?.url).toBe("https://api.resend.com/emails");
    const headers = calls[0]?.init.headers as Record<string, string> | undefined;
    expect(headers?.Authorization).toBe("Bearer key-synthetic");
    const body = JSON.parse(String(calls[0]?.init.body)) as Record<string, unknown>;
    expect(body.to).toEqual([message.to]);
    expect(body.subject).toBe(message.subject);
  });

  it("fails without repeating what the provider said, which can quote the address", async () => {
    const mailer = new ResendMailer(
      { ...email, resendApiKey: "key-synthetic" },
      (async () => new Response("asha.rao@example.test is not allowed", { status: 422 })) as never,
    );
    const failure = await mailer.send(message).catch((error: Error) => error);
    expect(failure).toBeInstanceOf(Error);
    expect((failure as Error).message).toBe("Resend rejected the message (422).");
  });
});
