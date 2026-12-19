import { randomUUID } from "node:crypto";
import type { Transporter } from "nodemailer";
import type { AuthConfig } from "../config.js";
import type { Logger } from "../log.js";
import type { Mailer, MailMessage, MailResult } from "./types.js";

/** `a***@example.com`: enough to tell which mailbox a line is about, not enough to use it. */
export function redactAddress(address: string): string {
  const at = address.lastIndexOf("@");
  if (at < 1) return "***";
  return `${address.slice(0, 1)}***${address.slice(at)}`;
}

/**
 * The default. Nothing leaves the machine, and nothing that could sign somebody in is printed:
 * a sign-in code is in the subject and the body, a reset link is in the body, so the line carries
 * a masked recipient and a size only.
 */
export class LogMailer implements Mailer {
  constructor(private readonly logger: Logger) {}

  send(message: MailMessage): Promise<MailResult> {
    this.logger.info("mail not delivered, EMAIL_DRIVER is not set", {
      to: redactAddress(message.to),
      bytes: message.text.length,
    });
    return Promise.resolve({ id: `log-${randomUUID()}`, driver: "log" });
  }
}

type EmailConfig = AuthConfig["email"];

export class SmtpMailer implements Mailer {
  private transport: Pick<Transporter, "sendMail"> | undefined;

  constructor(
    private readonly config: EmailConfig,
    transport?: Pick<Transporter, "sendMail">,
  ) {
    this.transport = transport;
  }

  async send(message: MailMessage): Promise<MailResult> {
    const { smtp, from } = this.config;
    if (!this.transport) {
      const { default: nodemailer } = await import("nodemailer");
      this.transport = nodemailer.createTransport({
        host: smtp.host,
        port: smtp.port,
        secure: smtp.secure,
        auth: { user: smtp.user, pass: smtp.pass },
      });
    }

    try {
      const info = await this.transport.sendMail({
        from,
        to: message.to,
        subject: message.subject,
        html: message.html,
        text: message.text,
        attachments: (message.inline ?? []).map((image) => ({
          filename: image.filename,
          content: Buffer.from(image.base64, "base64"),
          contentType: image.contentType,
          cid: image.cid,
          contentDisposition: "inline" as const,
        })),
      });
      return { id: info.messageId ?? "smtp", driver: "smtp" };
    } catch (error) {
      // The transport's message can quote the recipient or the server's reply, so only its code is kept.
      const code = (error as { code?: unknown } | null)?.code;
      throw new Error(`SMTP delivery failed${typeof code === "string" ? ` (${code})` : ""}.`, {
        cause: error,
      });
    }
  }
}

export class ResendMailer implements Mailer {
  constructor(
    private readonly config: EmailConfig,
    private readonly fetchImpl: typeof fetch = fetch,
  ) {}

  async send(message: MailMessage): Promise<MailResult> {
    const { resendApiKey, from } = this.config;
    const response = await this.fetchImpl("https://api.resend.com/emails", {
      method: "POST",
      headers: {
        Authorization: `Bearer ${resendApiKey}`,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        from,
        to: [message.to],
        subject: message.subject,
        html: message.html,
        text: message.text,
        attachments: (message.inline ?? []).map((image) => ({
          filename: image.filename,
          content: image.base64,
          content_type: image.contentType,
          content_id: image.cid,
        })),
      }),
    });

    if (!response.ok) {
      // The body is not repeated: a provider's error text can quote the address or the message.
      throw new Error(`Resend rejected the message (${response.status}).`);
    }

    const body = (await response.json().catch(() => ({}))) as { id?: string };
    return { id: body.id ?? "resend", driver: "resend" };
  }
}

/** The log unless a real transport is asked for by name. */
export function createMailer(config: EmailConfig, logger: Logger): Mailer {
  switch (config.driver) {
    case "smtp":
      return new SmtpMailer(config);
    case "resend":
      return new ResendMailer(config);
    case "log":
      return new LogMailer(logger);
  }
}
