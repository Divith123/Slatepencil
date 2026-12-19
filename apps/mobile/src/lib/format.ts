const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const pad = (value: number) => String(value).padStart(2, "0");

/** A date as `YYYY-MM-DD` on the device's calendar. */
export function toIso(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

function fromIso(iso: string): Date {
  const [year, month, day] = iso.split("-").map(Number);
  return new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1);
}

/** `2005-09-12` as `9/12/2005`, the sign-up form's date style. */
export function formatFormDate(iso: string): string {
  const date = fromIso(iso);
  return `${date.getMonth() + 1}/${date.getDate()}/${date.getFullYear()}`;
}

export function addDays(iso: string, days: number): string {
  const date = fromIso(iso);
  date.setDate(date.getDate() + days);
  return toIso(date);
}

/** `2026-10-10` as `10 Oct`. */
export function formatShortDate(iso: string): string {
  const date = fromIso(iso);
  return `${date.getDate()} ${MONTHS[date.getMonth()]}`;
}

/** `2026-10-10` as `Sat, 10 Oct`. */
export function formatDay(iso: string): string {
  const date = fromIso(iso);
  return `${WEEKDAYS[date.getDay()]}, ${date.getDate()} ${MONTHS[date.getMonth()]}`;
}

/** `2014-03-05` as `05/03/2014`, as the web app writes birthdays. */
export function formatBirthday(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

// One formatter per currency: building an Intl.NumberFormat is slow, and every fee row calls this.
const moneyFormats = new Map<string, Intl.NumberFormat>();

export function formatMoney(amount: number, currency: string): string {
  let format = moneyFormats.get(currency);
  if (!format) {
    format = new Intl.NumberFormat("en-IN", {
      style: "currency",
      currency,
      maximumFractionDigits: 0,
    });
    moneyFormats.set(currency, format);
  }
  return format.format(amount);
}

const LONG_WEEKDAYS = [
  "Sunday",
  "Monday",
  "Tuesday",
  "Wednesday",
  "Thursday",
  "Friday",
  "Saturday",
];
const LONG_MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

/** A moment as `15:40`, on the device's clock. */
export function formatTime(date: Date): string {
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** A moment as `Wednesday, 4 November`. */
export function formatLongDay(date: Date): string {
  return `${LONG_WEEKDAYS[date.getDay()]}, ${date.getDate()} ${LONG_MONTHS[date.getMonth()]}`;
}

/** Whole days from `from` to `to`, both `YYYY-MM-DD`; negative when `to` is earlier. */
export function daysBetween(from: string, to: string): number {
  return Math.round((fromIso(to).getTime() - fromIso(from).getTime()) / 86_400_000);
}

/** `Good morning`, `Good afternoon` or `Good evening`, by the device's clock. */
export function greeting(date: Date): string {
  const hour = date.getHours();
  if (hour < 12) return "Good morning";
  if (hour < 17) return "Good afternoon";
  return "Good evening";
}

const trim = (value: number) => String(Math.round(value * 10) / 10);

/** An amount in lakh and crore, the way Indian institutions read it: 1441000 as `14.4 L`. */
export function formatLakh(amount: number): string {
  if (amount >= 10_000_000) return `${trim(amount / 10_000_000)} Cr`;
  if (amount >= 100_000) return `${trim(amount / 100_000)} L`;
  if (amount >= 1_000) return `${trim(amount / 1_000)} K`;
  return String(amount);
}
