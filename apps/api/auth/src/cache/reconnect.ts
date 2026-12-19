const FIRST_DELAY_MS = 200;
const LONGEST_DELAY_MS = 5000;

/**
 * How long to wait before the next try at reaching Redis, given how many tries have failed in a
 * row. It never gives up: a cache that was unreachable for a moment has to come back on its own,
 * not stay off until someone restarts the process. The wait grows to a few seconds and stays there.
 */
export function reconnectDelay(failedTries: number): number {
  return Math.min(FIRST_DELAY_MS * 2 ** Math.max(0, failedTries - 1), LONGEST_DELAY_MS);
}
