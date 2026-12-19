import { run } from "../bench/kernel.ts";
import { writeFixture } from "../lib/emit.ts";

// Not seeded inputs: the batch counts are the input, and the legacy's checksum over them is the output.
const COUNTS = [1, 2, 3, 10, 100, 1000, 5000];
writeFixture(
  "bench_kernel",
  "parity/bench/kernel.ts (uses legacy/src/fees and packages/shared/src/money)",
  (_, seed) => ({ batches: COUNTS[(seed - 1) % COUNTS.length] }),
  (i) => run(i.batches),
  COUNTS.length,
);
