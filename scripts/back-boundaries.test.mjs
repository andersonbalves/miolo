import assert from "node:assert/strict";
import { test } from "node:test";
import { violations } from "./back-boundaries.mjs";

const crate = (name, dependencies = []) => ({ name, dependencies });

test("domain may not depend on infrastructure", () => {
  const packages = [
    crate("miolo-domain", [{ name: "miolo-infrastructure", kind: null }]),
    crate("miolo-infrastructure", [{ name: "miolo-domain", kind: null }]),
  ];
  assert.deepEqual(violations(packages), ["miolo-domain cannot depend on miolo-infrastructure"]);
});

test("domain may not import an external I/O crate", () => {
  const packages = [crate("miolo-domain", [{ name: "tokio", kind: null }])];
  assert.deepEqual(violations(packages), ["miolo-domain cannot depend on tokio"]);
});

test("dev dependencies do not count as layer dependencies", () => {
  const packages = [crate("miolo-domain", [{ name: "tokio", kind: "dev" }])];
  assert.deepEqual(violations(packages), []);
});
