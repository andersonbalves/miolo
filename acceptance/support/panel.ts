import { expect, type Browser, type Page } from "@playwright/test";

export class Panel {
  private page?: Page;
  constructor(
    private readonly browser: Browser,
    private readonly baseURL: string,
  ) {}

  async prefer(locale: string) {
    const context = await this.browser.newContext({
      baseURL: this.baseURL,
      locale,
      serviceWorkers: "block",
    });
    this.page = await context.newPage();
    await context.route("**/*", (route) =>
      new URL(route.request().url()).origin === this.baseURL ? route.continue() : route.abort(),
    );
  }

  private get current() {
    if (!this.page) throw new Error("Choose a language before opening the panel");
    return this.page;
  }

  async open() {
    await this.current.goto("/");
  }

  async checkLanguage(locale: string) {
    await expect(this.current.getByRole("heading", { name: "Miolo", exact: true })).toBeVisible();
    await expect(this.current.locator("html")).toHaveAttribute("lang", locale);
  }

  async close() {
    await this.page?.context().close();
  }
}
