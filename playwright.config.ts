import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "./e2e", use: { baseURL: "http://localhost:1420", viewport: { width: 1280, height: 800 } },
  webServer: { command: "npm run dev -- --host 127.0.0.1", url: "http://localhost:1420", reuseExistingServer: !process.env.CI },
});
