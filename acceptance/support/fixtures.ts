import { createBdd, defineParameterType, test as base } from "playwright-bdd";
import { Panel } from "./panel.ts";

export type Locale = "pt-BR" | "en";

defineParameterType<Locale>({
  name: "idioma",
  regexp: /português|inglês/,
  transformer: (language) => (language === "português" ? "pt-BR" : "en"),
});

export const test = base.extend<{ panel: Panel }>({
  panel: async ({ browser, baseURL }, use) => {
    if (!baseURL) throw new Error("Missing acceptance URL");
    const panel = new Panel(browser, baseURL);
    try {
      await use(panel);
    } finally {
      await panel.close();
    }
  },
});

export const { Given, When, Then } = createBdd(test);
