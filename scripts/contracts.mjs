import { createClient } from "@hey-api/openapi-ts";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const schema = execFileSync(
  "cargo",
  ["run", "--quiet", "--locked", "-p", "miolo-server", "--example", "export_openapi"],
  { encoding: "utf8" },
).replaceAll("\r\n", "\n");
const temp = mkdtempSync(join(tmpdir(), "miolo-contract-"));
try {
  await createClient({
    input: JSON.parse(schema),
    output: temp,
    plugins: ["@hey-api/typescript"],
  });
  const artifacts = {
    "contracts/openapi.json": schema,
    "front/src/adapters/outbound/api.gen.ts": readFileSync(join(temp, "types.gen.ts"), "utf8"),
  };
  for (const [path, content] of Object.entries(artifacts)) {
    if (process.argv[2] === "--write") writeFileSync(path, content);
    else if (readFileSync(path, "utf8").replaceAll("\r\n", "\n") !== content) {
      console.error(path + " is stale. Run task contracts:generate");
      process.exitCode = 1;
    }
  }
} finally {
  rmSync(temp, { recursive: true, force: true });
}
