import { expect, it } from "vitest";
import en from "./en.json";
import ptBR from "./pt-BR.json";

function signature(value: unknown): unknown {
  if (typeof value === "string") {
    expect(value.trim()).not.toBe("");
    return [...value.matchAll(/{{\s*([\w.]+)\s*}}/g)].map((match) => match[1]).sort();
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new Error("Expected a translation string or nested catalog");
  }
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, signature(item)]));
}

it("REQ-USE-04 keeps translation keys and interpolation parameters in sync", () => {
  expect(signature(ptBR)).toEqual(signature(en));
});
