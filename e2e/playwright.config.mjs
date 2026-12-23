import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: ".",
  timeout: 30_000,
  retries: 1,
  use: {
    headless: true,
  },
  webServer: {
    command: "node serve-pages.mjs",
    url: "http://127.0.0.1:4173/viz-learner/",
    reuseExistingServer: !process.env.CI,
    timeout: 15_000,
  },
});
