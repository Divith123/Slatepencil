/** The pictures every message carries, referred to from the markup as `cid:` images. */
export const CID = { wordmark: "slatepencil-wordmark", mascot: "slatepencil-mascot" } as const;

/** The colours a mail is dressed in: its picture panel, and the panel its code sits on. */
export interface Tone {
  hero: string;
  panel: string;
  panelText: string;
}

/** A short titled paragraph under the main content. */
export interface Note {
  color: string;
  heading: string;
  body: string;
}

/** A labelled fact about the message, such as who invited you or how long a link lasts. */
interface Fact {
  label: string;
  value: string;
}

/** Which of the seven compositions draws the message. */
type Scene = "poster" | "steps" | "letter" | "switch" | "reset" | "ticket" | "portal";

export interface MailContent {
  scene: Scene;
  preheader: string;
  eyebrow: string;
  heading: string;
  tone: Tone;
  /** Paragraphs of the message, as plain text. */
  paragraphs: readonly string[];
  code?: string;
  action?: { label: string; url: string };
  /** Small print under the button or code, as plain text. */
  fineprint?: string;
  notes?: readonly Note[];
  facts?: readonly Fact[];
  /** Short labels, such as what a portal shows, under a heading. */
  chips?: readonly string[];
  chipsLabel?: string;
  /** What the closing block says, as plain text. */
  closing: readonly string[];
  /** Where the wordmark and "Open Slatepencil" in the footer go. */
  homeUrl: string;
}
