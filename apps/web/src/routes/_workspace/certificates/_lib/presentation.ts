import {
  CERTIFICATE_KINDS,
  CERTIFICATE_STATUS_LABELS,
  type CertificateKind,
  type CertificateStatus,
} from "@/lib/domain/certificates";
import type { ThemeColor } from "@repo/ui";

/** The colour of a status means the same in the register, the panel and the paper. */
export const STATUS_COLORS: Record<CertificateStatus, ThemeColor> = {
  draft: "sky",
  issued: "green",
  revoked: "red",
};

export const statusLabel = (status: CertificateStatus): string => CERTIFICATE_STATUS_LABELS[status];

export const kindLabel = (kind: CertificateKind): string => CERTIFICATE_KINDS[kind].label;

/** The wording, cut into its paragraphs as the paper sets them out. */
export const paragraphsOf = (text: string): string[] =>
  text.split(/\n\s*\n/).filter((paragraph) => paragraph.trim() !== "");
