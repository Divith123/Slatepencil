/* The rules of calling the API, kept apart from React Native so they can be tested. */

export interface Problem {
  status: number;
  code: string | null;
  detail: string;
  traceId: string | null;
}

export function parseProblem(status: number, body: unknown): Problem {
  const record = typeof body === "object" && body !== null ? (body as Record<string, unknown>) : {};
  const text = (value: unknown): string | null =>
    typeof value === "string" && value !== "" ? value : null;
  return {
    status,
    code: text(record.code),
    detail: text(record.detail) ?? text(record.message) ?? "The request could not be completed.",
    traceId: text(record.traceId) ?? text(record.trace_id),
  };
}

/** A failure a retry can change: the server restarting, a gateway timing out. Never a refusal. */
export const isTransient = (status: number): boolean =>
  status === 502 || status === 503 || status === 504;

export const RETRIES = 3;

/** Waits before retry `attempt` (0 for the first retry): exponential, with jitter from `random`. */
export function retryDelay(attempt: number, random: () => number = Math.random): number {
  const base = 300 * 2 ** Math.min(attempt, 5);
  return Math.round(base * (0.75 + 0.5 * random()));
}
