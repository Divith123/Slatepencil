import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: ["test/**/*.test.ts"],
    // Each file that touches the database starts its own throw-away PostgreSQL cluster, so the
    // files run one after the other.
    fileParallelism: false,
  },
});
