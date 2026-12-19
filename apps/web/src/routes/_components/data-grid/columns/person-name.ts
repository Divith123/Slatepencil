/** First and last name as one line, for a person's name cell, heading or label. */
export const fullName = (person: { firstName: string; lastName: string }): string =>
  `${person.firstName} ${person.lastName}`.trim();

/**
 * Splits what was typed into a name cell into first and last name. A part that is still there is
 * kept as it was, so "Van Der Berg" stays a surname when only the first name is retyped.
 */
export function splitName(
  text: string,
  current: { firstName: string; lastName: string },
): { firstName: string; lastName: string } {
  const next = text.trim().replace(/\s+/g, " ");
  const { firstName, lastName } = current;

  if (lastName !== "" && next.endsWith(` ${lastName}`)) {
    const first = next.slice(0, next.length - lastName.length - 1).trim();
    if (first !== "") return { firstName: first, lastName };
  }
  if (firstName !== "" && next.startsWith(`${firstName} `)) {
    return { firstName, lastName: next.slice(firstName.length + 1).trim() };
  }
  const space = next.lastIndexOf(" ");
  return space === -1
    ? { firstName: next, lastName: "" }
    : { firstName: next.slice(0, space), lastName: next.slice(space + 1) };
}
