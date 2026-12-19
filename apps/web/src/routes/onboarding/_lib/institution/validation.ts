import { EMAIL_RE } from "@/lib/forms/email";

import { isReservedSubdomain } from "../host";

export type ErrorMap = Record<string, string>;

const NAME_RE = /^[\p{L}][\p{L}\p{M}'’.\- ]*$/u;
/** Institution name, address, city or state. */
export const PLACE_RE = /^[\p{L}\p{N}][\p{L}\p{N} .,'’&#/()-]*$/u;
export const CODE_RE = /^[A-Za-z0-9][A-Za-z0-9-]*$/;
export const REFERENCE_RE = /^[A-Za-z0-9][A-Za-z0-9/.\- ]*$/;
const YEAR_RE = /^\d{4}$/;
const TIME_RE = /^([01]\d|2[0-3]):[0-5]\d$/;
const HEX_RE = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i;
const WEBSITE_RE = /^(https?:\/\/)?[\w-]+(\.[\w-]+)+(:\d{2,5})?(\/\S*)?$/i;
const PROMO_RE = /^[A-Za-z0-9][A-Za-z0-9-]{2,19}$/;

export interface TextRule {
  label?: string;
  required?: boolean;
  requiredMessage?: string;
  min?: number;
  max?: number;
  tooShortMessage?: string;
  tooLongMessage?: string;
  re?: RegExp;
  reMessage?: string;
}

export function text(value: string, rule: TextRule): string | null {
  const trimmed = value.trim();

  if (trimmed.length === 0) {
    if (rule.required === false) return null;
    if (rule.requiredMessage) return rule.requiredMessage;
    if (rule.label) return `Enter ${rule.label}.`;
    return "This field is required.";
  }

  if (rule.min !== undefined && trimmed.length < rule.min) {
    return rule.tooShortMessage ?? `Use at least ${rule.min} characters.`;
  }
  if (rule.max !== undefined && trimmed.length > rule.max) {
    return rule.tooLongMessage ?? `Use at most ${rule.max} characters.`;
  }
  if (rule.re && !rule.re.test(trimmed)) {
    return rule.reMessage ?? "That value doesn't look right.";
  }
  return null;
}

export function personName(
  value: string,
  label: string,
  options?: { optional?: boolean },
): string | null {
  return text(value, {
    label,
    required: options?.optional !== true,
    requiredMessage: options?.optional === true ? undefined : `Enter ${label}.`,
    min: options?.optional === true ? undefined : 2,
    max: 80,
    re: NAME_RE,
    reMessage: "Use letters, spaces, hyphens, apostrophes or dots only.",
  });
}

export function email(value: string, label = "your email address"): string | null {
  const error = text(value, { label, max: 254 });
  if (error) return error;
  return EMAIL_RE.test(value.trim()) ? null : "Enter a valid email address, e.g. name@example.org.";
}

function digitsOnly(value: string): string {
  return value.replace(/[^\d]/g, "");
}

export function phone(value: string, label = "your phone number"): string | null {
  const error = text(value, { label });
  if (error) return error;

  const raw = value.trim();
  if (!/^\+?[\d\s().-]+$/.test(raw)) {
    return "Use digits only, with an optional leading +.";
  }
  if (raw.startsWith("+") && digitsOnly(raw).length < 8) {
    return "Enter a full international number, e.g. +91 98765 43210.";
  }

  const count = digitsOnly(raw).length;
  if (count < 7 || count > 15) {
    return "Enter a phone number with 7 to 15 digits.";
  }
  return null;
}

export function emailOrPhone(value: string, label: string): string | null {
  const error = text(value, { label, min: 3, max: 254 });
  if (error) return error;

  const raw = value.trim();
  if (raw.includes("@")) return email(raw, label);
  return phone(raw, label);
}

export function website(value: string): string | null {
  if (value.trim().length === 0) return null;
  if (value.trim().length > 200) return "Keep the address under 200 characters.";
  return WEBSITE_RE.test(value.trim()) ? null : "Enter a valid website, e.g. yourschool.edu.";
}

export function year(value: string, label: string): string | null {
  const error = text(value, { label });
  if (error) return error;

  const raw = value.trim();
  if (!YEAR_RE.test(raw)) return "Enter a 4-digit year, e.g. 1998.";
  const parsed = Number(raw);
  const now = new Date().getFullYear();
  if (parsed < 1500 || parsed > now) {
    return `Enter a year between 1500 and ${now}.`;
  }
  return null;
}

export function time(value: string, label: string): string | null {
  const error = text(value, { label });
  if (error) return error;
  return TIME_RE.test(value.trim()) ? null : "Use a 24-hour time, e.g. 09:00.";
}

export function laterThan(value: string, other: string, message: string): string | null {
  if (value.trim().length === 0 || other.trim().length === 0) return null;
  if (!TIME_RE.test(value.trim()) || !TIME_RE.test(other.trim())) return null;
  return value <= other ? message : null;
}

export function hexColor(value: string): string | null {
  if (value.trim().length === 0) return null;
  return HEX_RE.test(value.trim()) ? null : "Use a 6-digit hex colour, e.g. 1A73E8.";
}

export function promoCode(value: string): string | null {
  if (value.trim().length === 0) return null;
  return PROMO_RE.test(value.trim()) ? null : "Codes are 3-20 letters, numbers or hyphens.";
}

/** DNS rules, so an address accepted here will resolve. */
export function subdomain(value: string): string | null {
  const slug = value.trim();
  if (slug.length === 0) return "Choose an address for your workspace.";
  if (slug.length > 63) return "Use 63 characters or fewer.";
  if (!/^[a-z0-9-]+$/.test(slug)) return "Use lowercase letters, numbers and hyphens only.";
  if (!/^[a-z0-9]/.test(slug) || !/[a-z0-9]$/.test(slug)) {
    return "Start and end with a letter or number.";
  }
  if (isReservedSubdomain(slug)) return "That address is reserved. Pick another one.";
  return null;
}

export function normalizeHex(value: string): string {
  const raw = value.trim();
  const digits = HEX_RE.exec(raw)?.[1];
  if (!digits) return raw.toUpperCase();
  if (digits.length === 3) {
    return `#${digits
      .split("")
      .map((char) => char + char)
      .join("")}`.toUpperCase();
  }
  return `#${digits}`.toUpperCase();
}

function channel(value: number): number {
  const ratio = value / 255;
  return ratio <= 0.03928 ? ratio / 12.92 : ((ratio + 0.055) / 1.055) ** 2.4;
}

/** Relative luminance of a hex colour, used to warn about unreadable brand colours. */
function luminance(hex: string): number | null {
  const digits = HEX_RE.exec(hex.trim())?.[1];
  if (!digits) return null;
  const expanded =
    digits.length === 3
      ? digits
          .split("")
          .map((char) => char + char)
          .join("")
      : digits;
  const number = Number.parseInt(expanded, 16);
  return (
    0.2126 * channel((number >> 16) & 255) +
    0.7152 * channel((number >> 8) & 255) +
    0.0722 * channel(number & 255)
  );
}

/** Contrast ratio against white; below 3 a brand colour stops reading on light surfaces. */
export function contrastOnWhite(hex: string): number | null {
  const value = luminance(hex);
  if (value === null) return null;
  return 1.05 / (value + 0.05);
}

export function focusFirstInvalid(errors: ErrorMap): void {
  for (const name of Object.keys(errors)) {
    // Error keys are field names, DOM ids are often prefixed per step
    // (`type` vs `institution-type`), so the suffix counts as a match too.
    const suffix = name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
    const group =
      document.querySelector(`[data-field="${name}"]`) ??
      document.querySelector(`[data-field$="-${suffix}"]`);
    if (!group) continue;
    const control = group.querySelector<HTMLElement>(
      '[role="radio"], [role="switch"], [role="checkbox"], input:not([type="hidden"]), textarea, button',
    );
    if (!control) continue;
    control.focus({ preventScroll: true });
    control.scrollIntoView({ block: "center" });
    return;
  }
}
