// tsx parity/gen/profile.ts
//
// The rules for a person's devices and picture, run through the real legacy functions
// (`profile/devices.ts`, `profile/pictures.ts`, `profile/fields.ts`).
import { Buffer } from "node:buffer";
import { nameDevice, toDevices } from "../legacy/src/profile/devices.ts";
import { PICTURE_MAX_BYTES, readPicture } from "../legacy/src/profile/fields.ts";
import { isOwnPicture, keyOfOwnPicture, pictureKey } from "../legacy/src/profile/pictures.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const AGENTS = [
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36 Edg/120.0",
  "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/120.0 Mobile/15E148 Safari/604.1",
  "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Version/17.0 Mobile Safari/604.1",
  "Mozilla/5.0 (X11; Linux x86_64; rv:121.0) Gecko/20100101 Firefox/121.0",
  "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/120 Mobile Safari/537.36 OPR/80",
  "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 Chrome/120 Safari/537.36",
  "curl/8.4.0",
  "",
  "éChrome/1",
  "Chrome/1",
  "xChrome/1",
  "_Firefox/9",
  "Windowsx",
  "Android",
  "Linux",
  "Safari/",
  "Opera/9 Linux",
  "FxiOS/1 iPad",
];

function agent(r: Rng): string | null | undefined {
  const kind = r.int(0, 9);
  if (kind === 0) return null;
  if (kind === 1) return undefined;
  const base = r.pick(AGENTS);
  return r.chance(0.15) ? `${"é".repeat(r.pick([350, 399, 401]))}${base}` : base;
}

writeFixture(
  "profile_device_name",
  "legacy/src/profile/devices.ts",
  (r) => ({ agent: agent(r) ?? null }),
  (i) => {
    const out = nameDevice(i.agent);
    return { browser: out.browser, system: out.system, label: out.label };
  },
  400,
);

const ID_CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
function sessionId(r: Rng): string {
  if (r.chance(0.3)) {
    const h = "0123456789abcdef";
    return [8, 4, 4, 4, 12]
      .map((n) => Array.from({ length: n }, () => h[r.int(0, 15)]).join(""))
      .join("-");
  }
  return Array.from(
    { length: r.pick([1, 3, 32]) },
    () => ID_CHARS[r.int(0, ID_CHARS.length - 1)],
  ).join("");
}

writeFixture(
  "profile_devices",
  "legacy/src/profile/devices.ts",
  (r) => {
    const now = Date.UTC(2025, 5, 1, 12, 0, 0);
    const sessions = Array.from({ length: r.int(0, 6) }, () => {
      const updated = now - r.pick([0, 1, 1000, 60_000, 86_400_000]) - r.int(0, 3) * 1000;
      return {
        id: sessionId(r),
        userAgent: agent(r) ?? null,
        ipAddress: r.chance(0.3) ? null : `10.0.0.${r.int(1, 9)}`,
        createdAt: new Date(updated - r.int(0, 100_000)).toISOString(),
        updatedAt: new Date(updated).toISOString(),
        expiresAt: new Date(now + r.pick([-1000, 0, 1, 1000, 86_400_000])).getTime(),
      };
    });
    const dup = sessions.length > 1 && r.chance(0.4);
    if (dup) {
      sessions[1] = { ...sessions[1]!, updatedAt: sessions[0]!.updatedAt };
    }
    return {
      now,
      sessions,
      current: r.chance(0.7)
        ? (sessions[r.int(0, Math.max(0, sessions.length - 1))]?.id ?? "")
        : "",
    };
  },
  (i) => ({
    devices: toDevices(
      i.sessions.map((s) => ({
        ...s,
        createdAt: new Date(s.createdAt),
        updatedAt: new Date(s.updatedAt),
        expiresAt: new Date(s.expiresAt),
      })),
      i.current,
      new Date(i.now),
    ),
  }),
  400,
);

const PNG = [137, 80, 78, 71, 13, 10, 26, 10];
const JPG = [0xff, 0xd8, 0xff, 0xe0];
const WEBP = [0x52, 0x49, 0x46, 0x46, 1, 2, 3, 4, 0x57, 0x45, 0x42, 0x50];

function picture(r: Rng): string {
  const kind = r.int(0, 11);
  if (kind <= 6) {
    const type = r.pick(["png", "jpeg", "webp"]);
    const sig = { png: PNG, jpeg: JPG, webp: WEBP }[type]!;
    const good = r.chance(0.7);
    const size = r.chance(0.04) ? PICTURE_MAX_BYTES + r.pick([-5, 0, 1, 2000]) : r.int(0, 30);
    const body = Buffer.from([
      ...(good ? sig : [1, 2, 3]),
      ...Array.from({ length: size }, () => 7),
    ]);
    const claimed = r.chance(0.8) ? type : r.pick(["gif", "svg+xml", "bmp"]);
    return `data:image/${claimed};base64,${body.toString("base64")}`;
  }
  return r.pick([
    "",
    "x",
    "data:image/png;base64,",
    "data:image/png;base64,%%%",
    "data:IMAGE/png;base64,AAAA",
    "data:image/png;base64,iVBORw0KGgo=\n",
    "data:image/png;base64,AAAA=A",
    "data:image/png;charset=utf-8;base64,AAAA",
    "data:image/jpeg;base64,/9j/4A==",
    "data:image/webp;base64,UklGRgECAwQ=",
  ]);
}

writeFixture(
  "profile_picture",
  "legacy/src/profile/fields.ts",
  (r) => ({ dataUrl: picture(r) }),
  (i) => {
    const out = readPicture(i.dataUrl);
    return "error" in out
      ? { err: out.error }
      : { ok: { contentType: out.picture.contentType, bytes: out.picture.bytes.toString("hex") } };
  },
  600,
);

const publicUrlOf = (key: string) => `https://files.example/bucket/${key}`;
writeFixture(
  "profile_own_picture",
  "legacy/src/profile/pictures.ts",
  (r) => {
    const user = r.pick(["u1", "u10", "abc"]);
    const folder = `users/${r.pick(["u1", "u10", "abc", "u1-evil"])}/${r.pick(["avatar", "avatar-evil", "photo"])}`;
    const file = r.pick([
      "a-1.png",
      "b.jpg",
      "c.webp",
      "d.gif",
      "../x.png",
      "e.png/",
      "f g.png",
      "",
    ]);
    const prefix = r.pick(["https://files.example/bucket/", "https://evil.example/", ""]);
    return {
      user,
      url: `${prefix}${folder}/${file}`,
      type: r.pick(["image/png", "image/jpeg", "image/webp", "image/gif"]),
    };
  },
  (i) => ({
    own: isOwnPicture(i.url, i.user, publicUrlOf),
    key: keyOfOwnPicture(i.url, i.user, publicUrlOf),
    made: pictureKey(i.user, i.type, "id-1"),
  }),
  300,
);
