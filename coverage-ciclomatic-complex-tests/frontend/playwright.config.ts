import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "e2e",
  retries: 0,
  reporter: [["list"], ["junit", { outputFile: "../reports/frontend/tests-e2e.xml" }]],
  use: {
    baseURL: process.env.FRONTEND_URL ?? "http://localhost:3090",
    headless: true,
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
