import { randomUUID } from "node:crypto";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { defineConfig, devices } from "@playwright/test";

/**
 * Port of the server started for the E2E run (the dev server uses 4318). `E2E_PORT`
 * overrides it, so agents running in parallel worktrees never reuse each other's server.
 */
const E2E_PORT = Number(process.env["E2E_PORT"] ?? "4319");
const E2E_ORIGIN = `http://127.0.0.1:${String(E2E_PORT)}`;
const isCi = process.env["CI"] !== undefined;
const sessionTestDir = join(tmpdir(), `ai-fantasy-e2e-${randomUUID()}`);

/**
 * Playwright: Chromium only, against the built site served by the local server on
 * 127.0.0.1:4319 (testing-strategy §10). No retries: a flaky test is a bug (§15).
 */
export default defineConfig({
  testDir: "apps/web/e2e",
  outputDir: "test-results",
  fullyParallel: true,
  workers: 1,
  forbidOnly: isCi,
  retries: 0,
  reporter: isCi ? [["list"], ["html", { open: "never" }]] : [["list"]],
  use: {
    baseURL: E2E_ORIGIN,
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: "npm run start",
    url: `${E2E_ORIGIN}/api/health`,
    // The test mode answers the AI routes with the fakes, and an empty key counts as absent: the
    // E2E never uses the network or a real OpenRouter key (testing-strategy §9 and §10).
    env: {
      PORT: String(E2E_PORT),
      OPENROUTER_API_KEY: "",
      AI_MODE: "fake",
      DATA_DIR: sessionTestDir,
    },
    reuseExistingServer: false,
    timeout: 180_000,
  },
});
