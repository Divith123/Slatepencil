const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** Polls `check` every `everyMs` until it answers true, and gives up with a message after `tries`. */
export async function until(
  check: () => Promise<boolean>,
  what: string,
  { tries = 100, everyMs = 100 } = {},
): Promise<void> {
  if (await check().catch(() => false)) return;
  if (tries <= 1) throw new Error(`timed out waiting for ${what}`);
  await sleep(everyMs);
  return until(check, what, { tries: tries - 1, everyMs });
}

/** Runs `step` on each item, one after the other, and collects the results. */
export async function inOrder<T, R>(
  items: readonly T[],
  step: (item: T, index: number) => Promise<R>,
): Promise<R[]> {
  const results: R[] = [];
  await items.reduce(async (previous, item, index) => {
    await previous;
    results.push(await step(item, index));
  }, Promise.resolve());
  return results;
}
