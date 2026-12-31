import { expect, test } from "@playwright/test";

test("REQ-BASE-01 serves the compiled panel and its application bundle", async ({
  request,
  baseURL,
}) => {
  const response = await request.get("/");
  expect(response.status()).toBe(200);
  expect(response.headers()["content-type"]).toContain("text/html");
  const script = /<script[^>]+src="([^"]+)"/.exec(await response.text())?.[1];
  if (!script || new URL(script, baseURL).origin !== baseURL)
    throw new Error("Missing local bundle");
  const bundle = await request.get(script);
  expect(bundle.status()).toBe(200);
  expect(bundle.headers()["content-type"]).toContain("javascript");
});
