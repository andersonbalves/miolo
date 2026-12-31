import { defineConfig } from "@playwright/test";
import { defineBddProject } from "playwright-bdd";

const baseURL = "http://127.0.0.1:41876";

export default defineConfig({
  forbidOnly: true,
  retries: 0,
  use: { baseURL, trace: "retain-on-failure", screenshot: "only-on-failure" },
  reporter: [["list"], ["html", { open: "never" }]],
  webServer: {
    command: "cargo run --offline --locked --quiet -p miolo-server --example acceptance_server",
    url: baseURL,
    reuseExistingServer: false,
    env: { MIOLO_TEST_ADDRESS: new URL(baseURL).host },
  },
  projects: [
    defineBddProject({
      name: "ui",
      language: "pt",
      features: "features/ui/**/*.feature",
      steps: ["support/fixtures.ts", "steps/ui/**/*.steps.ts"],
    }),
    defineBddProject({
      name: "api",
      language: "pt",
      features: "features/api/**/*.feature",
      steps: ["support/fixtures.ts", "steps/api/**/*.steps.ts"],
    }),
    { name: "http", testDir: "http" },
  ],
});
