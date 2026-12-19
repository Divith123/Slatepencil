import { createHmac, timingSafeEqual } from "node:crypto";

export const SESSION_COOKIE = "better-auth.session_token";
export const SECURE_SESSION_COOKIE = `__Secure-${SESSION_COOKIE}`;

/**
 * The check `authz::cookie::session_token` makes in the Rust API, written again in TypeScript so a
 * test here can fail on its own: the value is `encodeURIComponent("<token>.<base64 HMAC-SHA256(secret,
 * token)>")`. Returns the token, or null when the cookie is missing or its signature is wrong.
 */
export function verifySessionCookie(
  header: string,
  secret: string,
  secure: boolean,
): string | null {
  const wanted = secure ? SECURE_SESSION_COOKIE : SESSION_COOKIE;
  for (const part of header.split(";")) {
    const at = part.indexOf("=");
    if (at < 0 || part.slice(0, at).trim() !== wanted) continue;
    const value = decodeURIComponent(part.slice(at + 1).trim());
    const dot = value.lastIndexOf(".");
    if (dot < 1) return null;
    const token = value.slice(0, dot);
    const given = Buffer.from(value.slice(dot + 1), "base64");
    const expected = createHmac("sha256", secret).update(token).digest();
    return given.length === expected.length && timingSafeEqual(given, expected) ? token : null;
  }
  return null;
}
