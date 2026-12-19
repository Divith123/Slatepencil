import { defineConfig, devices } from "@playwright/test";

/* Point SLATEPENCIL_E2E_URL at an existing portal, or let Playwright start the development stack. */
const baseURL = process.env.SLATEPENCIL_E2E_URL ?? "http://localhost:3000";

export default defineConfig({
  testDir: "./e2e",
  fullyParallel: true,
  reporter: [["list"]],
  use: { baseURL, trace: "retain-on-failure" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: process.env.SLATEPENCIL_E2E_URL
    ? undefined
    : { command: "pnpm --workspace-root dev", url: baseURL, timeout: 120_000 },
});
