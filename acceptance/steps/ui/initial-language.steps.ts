import { Given, When, Then, type Locale } from "../../support/fixtures.ts";

Given("que meu idioma preferido é {idioma}", async ({ panel }, locale: Locale) => {
  await panel.prefer(locale);
});

When("abro o Miolo", async ({ panel }) => {
  await panel.open();
});

Then("o painel se identifica em {idioma}", async ({ panel }, locale: Locale) => {
  await panel.checkLanguage(locale);
});
