/** A picture that travels inside the message and is shown with `<img src="cid:…">`. */
export interface InlineImage {
  cid: string;
  filename: string;
  contentType: string;
  /** The file, base64 encoded. */
  base64: string;
}

export interface MailMessage {
  to: string;
  subject: string;
  html: string;
  text: string;
  inline?: readonly InlineImage[];
}

export interface MailResult {
  id: string;
  driver: "log" | "smtp" | "resend";
}

/** The one door out for mail. Nothing in this process talks to a mail server except through it. */
export interface Mailer {
  send(message: MailMessage): Promise<MailResult>;
}
