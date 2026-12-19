/** Where the product lives, and the places the public page links out to. */
const trimSlash = (value: string) => value.replace(/\/+$/, "");

/** Local development uses loopback; production builds default to the public hosts. */
const DEV = import.meta.env.DEV;
const APP_FALLBACK = DEV ? "http://localhost:3000" : "https://slatepencil.byonedot.in";
const SITE_FALLBACK = DEV ? "http://localhost:3001" : "https://www.slatepencil.byonedot.in";

export const SITE_URL = trimSlash(import.meta.env.PUBLIC_SITE_URL ?? SITE_FALLBACK);
export const APP_ORIGIN = trimSlash(import.meta.env.PUBLIC_APP_URL ?? APP_FALLBACK);

export const TITLE = "Slatepencil — Open-source school management software";
export const DESCRIPTION =
  "An independent educational software project by Divith Selvam. Discover its purpose, explore the source code and help shape its future.";

export const GITHUB_URL = "https://github.com/Divith123/Slatepencil";
export const GITHUB_PROFILE_URL = "https://github.com/Divith123";
export const CONTRIBUTE_URL = `${GITHUB_URL}/issues/new/choose`;
export const LICENSE_URL = `${GITHUB_URL}/blob/main/LICENSE`;
export const CONTRIBUTING_URL = `${GITHUB_URL}/blob/main/CONTRIBUTING.md`;
export const SECURITY_URL = `${GITHUB_URL}/blob/main/SECURITY.md`;
export const LOGIN_URL = `${APP_ORIGIN}/login`;
