/** RFC 6238 the way better-auth computes it: HMAC-SHA1 over the UTF-8 bytes of the secret. */
export async function totpCode(secret: string, at = Date.now()): Promise<string> {
  const counter = Math.floor(at / 30_000);
  const message = new Uint8Array(8);
  new DataView(message.buffer).setBigUint64(0, BigInt(counter));
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(secret),
    { name: "HMAC", hash: "SHA-1" },
    false,
    ["sign"],
  );
  const digest = new Uint8Array(await crypto.subtle.sign("HMAC", key, message));
  const offset = (digest.at(-1) ?? 0) & 0xf;
  const byte = (index: number) => digest[offset + index] ?? 0;
  const binary =
    ((byte(0) & 0x7f) << 24) |
    ((byte(1) & 0xff) << 16) |
    ((byte(2) & 0xff) << 8) |
    (byte(3) & 0xff);
  return String(binary % 1_000_000).padStart(6, "0");
}

const BASE32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/** The secret in an `otpauth://` link is base32 text of the secret's own bytes. */
export function secretOfTotpUri(uri: string): string {
  const encoded = new URL(uri).searchParams.get("secret") ?? "";
  let bits = 0;
  let buffer = 0;
  const bytes: number[] = [];
  for (const char of encoded.toUpperCase()) {
    const index = BASE32.indexOf(char);
    if (index === -1) continue;
    buffer = (buffer << 5) | index;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push((buffer >> bits) & 0xff);
    }
  }
  return new TextDecoder().decode(new Uint8Array(bytes));
}
