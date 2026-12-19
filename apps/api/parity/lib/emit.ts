import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { rng, type Rng } from "./prng.ts";

const here = dirname(fileURLToPath(import.meta.url));
const FIXTURES = resolve(here, "../fixtures");

/** How many deterministic seeds every fixture runs. Raise it here, regenerate, and Rust follows. */
const SEEDS = 200;

interface Case {
  seed: number;
  input: unknown;
  output: unknown;
}

/**
 * Runs `legacy` once per seed, on inputs `make` draws from that seed, and writes
 * `parity/fixtures/<name>.json` for the Rust test of the same name to read.
 */
export function writeFixture<I, O>(
  name: string,
  legacy: string,
  make: (r: Rng, seed: number) => I,
  run: (input: I) => O,
  seeds: number = SEEDS,
): void {
  const cases: Case[] = [];
  for (let seed = 1; seed <= seeds; seed++) {
    const input = make(rng(seed), seed);
    cases.push({ seed, input, output: run(input) });
  }
  save(name, legacy, cases);
}

/** The same, for a legacy function that answers asynchronously (a validation pipe). */
export async function writeFixtureAsync<I, O>(
  name: string,
  legacy: string,
  make: (r: Rng, seed: number) => I,
  run: (input: I) => Promise<O>,
  seeds: number = SEEDS,
): Promise<void> {
  const cases: Case[] = [];
  for (let seed = 1; seed <= seeds; seed++) {
    const input = make(rng(seed), seed);
    // Seeds are answered in order: the fixture must not depend on scheduling.
    cases.push({ seed, input, output: await run(input) });
  }
  save(name, legacy, cases);
}

function save(name: string, legacy: string, cases: Case[]): void {
  mkdirSync(FIXTURES, { recursive: true });
  writeFileSync(`${FIXTURES}/${name}.json`, `${JSON.stringify({ module: name, legacy, cases })}\n`);
  console.log(`parity: wrote ${name}.json (${cases.length} seeds)`);
}
