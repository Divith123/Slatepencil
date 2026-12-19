export type Hsv = {
  /** Hue in degrees, 0 to 360. */
  h: number;
  /** Saturation in percent, 0 to 100. */
  s: number;
  /** Brightness in percent, 0 to 100. */
  v: number;
};

const HEX_PATTERN = /^#?([\da-f]{3}|[\da-f]{6})$/i;

/** Normalises `#abc`, `abc`, `#aabbcc` and `aabbcc` to `#aabbcc`, or null when it is not a colour. */
export const normalizeHex = (value: string | null | undefined): string | null => {
  const match = HEX_PATTERN.exec((value ?? "").trim());
  const digits = match?.[1];
  if (digits === undefined) {
    return null;
  }
  const full =
    digits.length === 3
      ? digits
          .split("")
          .map((digit) => digit + digit)
          .join("")
      : digits;

  return `#${full.toLowerCase()}`;
};

export const hexToHsv = (hex: string): Hsv | null => {
  const normalized = normalizeHex(hex);
  if (normalized === null) {
    return null;
  }
  const red = Number.parseInt(normalized.slice(1, 3), 16) / 255;
  const green = Number.parseInt(normalized.slice(3, 5), 16) / 255;
  const blue = Number.parseInt(normalized.slice(5, 7), 16) / 255;
  const max = Math.max(red, green, blue);
  const delta = max - Math.min(red, green, blue);

  let hue = 0;
  if (delta !== 0) {
    if (max === red) {
      hue = ((green - blue) / delta) % 6;
    } else if (max === green) {
      hue = (blue - red) / delta + 2;
    } else {
      hue = (red - green) / delta + 4;
    }
  }

  return {
    h: Math.round(((hue * 60 + 360) % 360) * 10) / 10,
    s: max === 0 ? 0 : Math.round((delta / max) * 1000) / 10,
    v: Math.round(max * 1000) / 10,
  };
};

export const hsvToHex = ({ h, s, v }: Hsv): string => {
  const saturation = s / 100;
  const brightness = v / 100;
  const channel = (offset: number) => {
    const k = (offset + h / 60) % 6;
    const value = brightness - brightness * saturation * Math.max(0, Math.min(k, 4 - k, 1));
    return Math.round(value * 255)
      .toString(16)
      .padStart(2, "0");
  };

  return `#${channel(5)}${channel(3)}${channel(1)}`;
};
