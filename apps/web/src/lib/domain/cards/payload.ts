import { CARD_LIMITS } from "./credential.js";

/** What opens every code a card carries, so a scanner can tell ours from any other QR at a glance. */
const PREFIX = "SP1";

/** A card's id and the signature that proves the server made the code. */
export interface Payload {
  cardId: string;
  signature: string;
}

const PATTERN =
  /^SP1\.([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\.([A-Za-z0-9_-]{22})$/;

/** The text a card's QR code holds: `SP1.<card id>.<signature>`. */
export const payloadText = ({ cardId, signature }: Payload): string =>
  `${PREFIX}.${cardId}.${signature}`;

/**
 * Reads what a scanner sent. Anything that is not exactly a code of ours, or is too long to be one,
 * is null and is never looked up: it cannot name a card.
 */
export function readPayload(text: string): Payload | null {
  const trimmed = text.trim();
  if (trimmed.length > CARD_LIMITS.payloadMax) return null;
  const match = PATTERN.exec(trimmed);
  return match ? { cardId: match[1] as string, signature: match[2] as string } : null;
}
