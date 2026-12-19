/**
 * What the account's own update route is given, checked. The route takes whatever the browser
 * sends and writes it to the account, and the account's name and picture are shown to every
 * colleague. So a name is held to the same rules as anywhere else, a picture may only be an
 * address this product itself issued (never one a stranger chose, which colleagues' browsers would
 * then load), and the theme must be one of the three.
 */

const NAME_MAX = 80;

const THEME_CHOICES = ["system", "light", "dark"] as const;

const isThemeChoice = (value: unknown): boolean =>
  typeof value === "string" && (THEME_CHOICES as readonly string[]).includes(value);

/** Spaces tidied, and the name a person is known by: at least one letter, not a string of symbols. */
function readName(value: unknown): { name: string } | { error: string } {
  if (typeof value !== "string") return { error: "Give your name." };
  const name = value.trim().replace(/\s+/g, " ");
  if (name === "") return { error: "Give your name." };
  if (name.length > NAME_MAX) return { error: `Keep your name under ${NAME_MAX} characters.` };
  if (!/\p{L}/u.test(name)) return { error: "Your name needs at least one letter." };
  return { name };
}

export interface UpdateBody {
  name?: unknown;
  image?: unknown;
  theme?: unknown;
  [other: string]: unknown;
}

/** The first thing wrong with an update, in words, or null when it can go ahead. */
export function whyNotUpdate(
  body: UpdateBody,
  ownPictures: (url: string) => boolean,
): string | null {
  if (body.name !== undefined) {
    const read = readName(body.name);
    if ("error" in read) return read.error;
  }
  if (body.image !== undefined && body.image !== null) {
    if (typeof body.image !== "string" || !ownPictures(body.image)) {
      return "Choose a picture to upload; a link to one somewhere else is not accepted.";
    }
  }
  if (body.theme !== undefined && !isThemeChoice(body.theme)) {
    return "Choose light, dark or the same as your device.";
  }
  return null;
}
