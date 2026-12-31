import { createBdd, defineParameterType, test as base } from "playwright-bdd";
import { Container } from "./container.ts";
import { Installation } from "./installation.ts";
import { Panel } from "./panel.ts";

export type Locale = "pt-BR" | "en";

defineParameterType<Locale>({
  name: "idioma",
  regexp: /português|inglês/,
  transformer: (language) => (language === "português" ? "pt-BR" : "en"),
});

export const test = base.extend<{ panel: Panel; installation: Installation; container: Container }>(
  {
    panel: async ({ browser, baseURL }, use) => {
      if (!baseURL) throw new Error("Missing acceptance URL");
      const panel = new Panel(browser, baseURL);
      try {
        await use(panel);
      } finally {
        await panel.close();
      }
    },
    // Playwright requires the destructuring form; this fixture has no dependencies.
    // oxlint-disable-next-line eslint/no-empty-pattern
    container: async ({}, use) => {
      const container = new Container();
      try {
        await use(container);
      } finally {
        container.close();
      }
    },
    // Playwright requires the destructuring form; this fixture has no dependencies.
    // oxlint-disable-next-line eslint/no-empty-pattern
    installation: async ({}, use) => {
      const installation = new Installation();
      try {
        await use(installation);
      } finally {
        await installation.close();
      }
    },
  },
);

export const { Given, When, Then } = createBdd(test);
