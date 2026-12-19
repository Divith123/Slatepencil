/**
 * Where the shell sends people for a plan, help and support. They are public settings inlined at
 * build time (see `.env.example`); a link that is not set is not shown, so the product never points
 * anywhere it was not told to.
 */
const clean = (value: string | undefined): string | undefined => {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
};

export const UPGRADE_URL = clean(import.meta.env.VITE_UPGRADE_URL);
export const SUPPORT_EMAIL = clean(import.meta.env.VITE_SUPPORT_EMAIL);
export const DOCS_URL = clean(import.meta.env.VITE_DOCS_URL);
