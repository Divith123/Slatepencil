import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = fileURLToPath(new URL("../..", import.meta.url));

const toLinear = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const fromLinear = (c) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);
const clamp = (c) => Math.min(1, Math.max(0, c));
const byte = (c) => c.toString(16).padStart(2, "0");

/** A `--t-*` value (display-P3, optionally with `/ alpha`) as sRGB channels 0-255 and an alpha 0-1. */
function parse(value) {
  const p3 = /display-p3 ([\d.]+) ([\d.]+) ([\d.]+)(?: \/ ([\d.]+))?/.exec(value);
  if (!p3) throw new Error(`unreadable colour: ${value}`);
  const [r, g, b] = p3.slice(1, 4).map(Number).map(toLinear);
  const channels = [
    1.2249401 * r - 0.2249404 * g,
    -0.0420569 * r + 1.0420571 * g,
    -0.0196376 * r - 0.0786361 * g + 1.0982735 * b,
  ].map((c) => Math.round(clamp(fromLinear(clamp(c))) * 255));
  return { channels, alpha: p3[4] === undefined ? 1 : Number(p3[4]) };
}

/** A `--t-*` value as `#RRGGBB`, or `#RRGGBBAA` when it is translucent. */
export function toHex(value) {
  const { channels, alpha } = parse(value);
  const rgb = "#" + channels.map(byte).join("");
  return alpha === 1 ? rgb : rgb + byte(Math.round(alpha * 255));
}

/** Every `--t-*` custom property of a generated theme sheet, by name without the `--t-`. */
export function sheetOf(scheme) {
  const css = readFileSync(
    join(REPO, `packages/ui/src/theme/generated/theme-${scheme}.css`),
    "utf8",
  );
  return Object.fromEntries(
    [...css.matchAll(/--t-([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]),
  );
}
