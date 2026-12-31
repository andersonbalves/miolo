import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const layers = {
  "miolo-domain": [],
  "miolo-infrastructure": ["miolo-domain"],
  "miolo-application": ["miolo-domain", "miolo-infrastructure"],
};

/** Pure rule: returns one message per dependency that a layer may not declare. */
export function violations(packages) {
  const workspace = new Set(packages.map((pkg) => pkg.name));
  const found = [];
  for (const pkg of packages) {
    const allowed = layers[pkg.name];
    if (!allowed) continue;
    for (const dep of pkg.dependencies) {
      if (dep.kind === "dev") continue;
      if (pkg.name === "miolo-infrastructure" && !workspace.has(dep.name)) continue;
      if (!allowed.includes(dep.name)) found.push(pkg.name + " cannot depend on " + dep.name);
    }
  }
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { packages } = JSON.parse(
    execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--no-deps"], {
      encoding: "utf8",
    }),
  );
  const found = violations(packages);
  for (const message of found) console.error(message);
  if (found.length > 0) process.exitCode = 1;
}
