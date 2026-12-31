import { globSync, readFileSync } from "node:fs";
import { relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const read = (path) => readFileSync(path, "utf8").replaceAll("\r\n", "\n");
const idPattern = /\bREQ-[A-Z]+-\d{2,}\b/g;

export function requirements() {
  const planned = new Set(read("docs/miolo-specification.md").match(idPattern));
  const current = new Map();
  const added = new Map();
  const history = new Set();
  for (const path of globSync("openspec/changes/archive/**/spec.md")) {
    for (const id of read(path).match(idPattern) ?? []) history.add(id);
  }

  for (const path of globSync([
    "openspec/specs/**/spec.md",
    "openspec/changes/*/specs/**/spec.md",
  ])) {
    const main = relative("openspec", path).split(sep)[0] === "specs";
    let section = "";
    for (const line of read(path).split("\n")) {
      if (line.startsWith("## ")) section = line;
      if (!line.startsWith("### Requirement:")) continue;
      const id = /^### Requirement: (REQ-[A-Z]+-\d{2,}) .+/.exec(line)?.[1];
      if (!id) throw new Error(path + ": missing requirement ID in " + line);
      // A modification or removal repeats the main title, not a new declaration.
      if (!main && !section.startsWith("## ADDED")) continue;
      const declarations = main ? current : added;
      if (declarations.has(id))
        throw new Error(id + " duplicated in " + path + " and " + declarations.get(id));
      declarations.set(id, path);
    }
  }
  for (const [id, path] of added) {
    if (current.has(id) || history.has(id)) throw new Error(path + ": ID already used: " + id);
  }
  return { planned, declared: new Set([...current.keys(), ...added.keys()]) };
}

if (import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const { planned, declared } = requirements();
  const known = new Set([...planned, ...declared]);
  for (const path of globSync([
    "front/src/**/*.test.{ts,tsx}",
    "back/**/*.rs",
    "acceptance/http/**/*.spec.ts",
  ])) {
    const content = read(path);
    const references = path.endsWith(".rs")
      ? [...content.matchAll(/\bfn (req_[a-z]+_\d+)_/g)].map(([, id]) =>
          id.toUpperCase().replaceAll("_", "-"),
        )
      : (content.match(idPattern) ?? []);
    for (const id of references) {
      if (!known.has(id)) throw new Error(path + ": unknown requirement " + id);
    }
  }
  console.log(planned.size + " product criteria, " + declared.size + " OpenSpec requirements");
}
