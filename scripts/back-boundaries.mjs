import { execFileSync } from "node:child_process";

const { packages } = JSON.parse(
  execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--no-deps"], {
    encoding: "utf8",
  }),
);
const layers = {
  "miolo-domain": [],
  "miolo-infrastructure": ["miolo-domain"],
  "miolo-application": ["miolo-domain", "miolo-infrastructure"],
};
const workspace = new Set(packages.map((pkg) => pkg.name));
for (const pkg of packages) {
  const allowed = layers[pkg.name];
  if (!allowed) continue;
  for (const dep of pkg.dependencies) {
    if (dep.kind === "dev") continue;
    if (pkg.name === "miolo-infrastructure" && !workspace.has(dep.name)) continue;
    if (!allowed.includes(dep.name)) {
      console.error(pkg.name + " cannot depend on " + dep.name);
      process.exitCode = 1;
    }
  }
}
