import { globSync, readFileSync } from "node:fs";
import { generateMessages } from "@cucumber/gherkin";
import { IdGenerator, SourceMediaType } from "@cucumber/messages";
import { requirements } from "../scripts/traceability.mjs";

const { planned, declared } = requirements();
// The bootstrap language check predates the first change. Product scenarios require a spec.
const known = new Set(declared);

const features = globSync("acceptance/features/**/*.feature");
if (!features.length) throw new Error("No acceptance features found");
for (const path of features) {
  const source = readFileSync(path, "utf8");
  const messages = generateMessages(source, path, SourceMediaType.TEXT_X_CUCUMBER_GHERKIN_PLAIN, {
    includePickles: true,
    newId: IdGenerator.incrementing(),
  });
  if (!/^# language: pt\r?\n/.test(source))
    throw new Error(path + ": missing Portuguese language directive");
  for (const { pickle, parseError } of messages) {
    if (parseError) throw new Error(path + ": " + parseError.message);
    if (!pickle) continue;
    const tags = pickle.tags.map((tag) => tag.name);
    const ids = tags.filter((tag) => tag.startsWith("@REQ-")).map((tag) => tag.slice(1));
    const location = path + ": " + pickle.name;
    const foundation = path.endsWith("initial-language.feature") && planned.has("REQ-BASE-01");
    if (!ids.length || ids.some((id) => !known.has(id) && !(foundation && id === "REQ-BASE-01")))
      throw new Error(location + ": missing or unknown requirement " + ids);
    if (tags.some((tag) => /^@(retries|skip|fixme|fail|only)(:|$)/i.test(tag)))
      throw new Error(location + ": forbidden tag");
    for (const text of [pickle.name, ...pickle.steps.map((step) => step.text)]) {
      if (/\b(?:CSS|HTML|JSON|DOM|SQL|HTTP|API|endpoint|seletor|clico|clique)\b/iu.test(text))
        throw new Error(location + ": describe the intent instead of " + text);
    }
  }
  if (!messages.some((message) => message.pickle)) throw new Error(path + ": no scenarios");
}
console.log(features.length + " Gherkin feature(s) validated");
