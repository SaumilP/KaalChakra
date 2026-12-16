import { defineConfig, devices } from "@playwright/test";

const port = 4173;
// KC_CHROMIUM lets a dev container point at a pre-installed Chromium instead of downloading one.
const executablePath = process.env.KC_CHROMIUM || undefined;

export default defineConfig({
  testDir: "./specs",
  fullyParallel: true,
  forbidOnly: !!process.env.CI, // a stray test.only must never reach main
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [["github"], ["html", { open: "never" }]] : "list",
  use: { baseURL: `http://localhost:${port}`, trace: "off", launchOptions: { executablePath } },
  webServer: {
    command: `node serve.mjs ${process.env.KC_DIST ?? "../../dist"} ${port}`,
    url: `http://localhost:${port}/`,
    reuseExistingServer: !process.env.CI,
  },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"], viewport: { width: 1280, height: 900 } } },
    { name: "phone", use: { ...devices["Pixel 7"] } },
  ],
});
