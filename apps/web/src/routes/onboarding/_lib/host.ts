export const ROOT_DOMAIN = (import.meta.env.VITE_WORKSPACE_DOMAIN ?? "").trim().toLowerCase();

/** Labels DNS cannot delegate twice, so an institution may never claim one. */
const RESERVED = new Set([
  "admin",
  "api",
  "app",
  "assets",
  "auth",
  "billing",
  "cdn",
  "dashboard",
  "docs",
  "help",
  "login",
  "mail",
  "onboarding",
  "portal",
  "signup",
  "static",
  "status",
  "support",
  "webmail",
  "www",
]);

export function isReservedSubdomain(value: string): boolean {
  return RESERVED.has(value.trim().toLowerCase());
}

export function workspaceHost(subdomain: string): string {
  return `${subdomain.trim().toLowerCase()}.${ROOT_DOMAIN}`;
}

/** Starting label from the name already entered; "" offers nothing rather than a guess. */
export function suggestSubdomain(name: string, code: string): string {
  for (const candidate of [name, code]) {
    const slug = candidate
      .normalize("NFKD")
      .replace(/[\u0300-\u036f]/g, "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "")
      .slice(0, 40)
      .replace(/-+$/g, "");
    const usable =
      slug.length >= 3 &&
      /^[a-z0-9]/.test(slug) &&
      /[a-z0-9]$/.test(slug) &&
      !isReservedSubdomain(slug);
    if (usable) return slug;
  }
  return "";
}
