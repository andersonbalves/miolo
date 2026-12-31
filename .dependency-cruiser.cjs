const src = "^front/src/";
const layer = (name, allowed) => ({
  name: name.replaceAll("/", "-") + "-boundary",
  severity: "error",
  from: { path: src + name + "/", pathNot: "\\.test\\.tsx?$" },
  to: { path: src, pathNot: [name, ...allowed].map((next) => src + next + "/") },
});
module.exports = {
  forbidden: [
    {
      name: "acceptance-black-box",
      severity: "error",
      from: { path: "^acceptance/" },
      to: { path: "^(front|back)/" },
    },
    {
      name: "no-test-imports",
      severity: "error",
      from: { path: src },
      to: { path: "^acceptance/" },
    },
    layer("domain", []),
    layer("application", ["domain", "adapters/outbound"]),
    layer("adapters/inbound", ["domain", "application", "components", "locales"]),
    layer("adapters/outbound", ["domain"]),
    layer("components", ["locales"]),
    {
      name: "pure-domain",
      severity: "error",
      from: { path: "^front/src/domain/", pathNot: "\\.test\\.tsx?$" },
      to: { pathNot: "^front/src/domain/" },
    },
    { name: "no-unresolved", severity: "error", from: {}, to: { couldNotResolve: true } },
    { name: "no-cycles", severity: "error", from: {}, to: { circular: true } },
  ],
  options: {
    exclude: { path: "^acceptance/(\\.features-gen|test-results|playwright-report)/" },
    parser: "swc",
    doNotFollow: { path: "node_modules" },
    tsPreCompilationDeps: true,
  },
};
