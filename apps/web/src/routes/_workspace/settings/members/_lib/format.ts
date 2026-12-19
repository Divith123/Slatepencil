const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

function unit(count: number, name: string): string {
  return `${count} ${name}${count === 1 ? "" : "s"}`;
}

/** How long until a moment, in the largest whole unit: "7 days", "5 hours", "12 minutes". */
export function formatTimeLeft(expiresAt: string, now = Date.now()): string {
  const left = new Date(expiresAt).getTime() - now;
  if (left <= 0) return "Expired";
  if (left >= DAY) return unit(Math.floor(left / DAY), "day");
  if (left >= HOUR) return unit(Math.floor(left / HOUR), "hour");
  return unit(Math.max(1, Math.floor(left / MINUTE)), "minute");
}
