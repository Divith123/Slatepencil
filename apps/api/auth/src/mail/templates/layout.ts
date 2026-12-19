import { shell } from "./blocks.js";
import type { MailContent } from "./content.js";
import { SCENES } from "./scenes.js";

/**
 * Draws a message in its composition: the frame (wordmark, 640 px card, footer) is shared, and the
 * seven scenes in `scenes.ts` decide what sits inside it. Tables and inline styles only, so it draws
 * the same in Gmail, Apple Mail and Outlook.
 */
export function renderMail(content: MailContent): string {
  return shell(content, SCENES[content.scene](content));
}
