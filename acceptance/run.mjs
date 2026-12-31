import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

const playwright = createRequire(import.meta.url).resolve("@playwright/test/cli");
const dir = mkdtempSync(join(tmpdir(), "miolo-acceptance-"));
try {
  const env = Object.fromEntries(
    Object.entries(process.env).filter(
      ([key]) => !/^(RAG_|MIOLO_|GEMINI_|OPENAI_|GOOGLE_|ANTHROPIC_)/i.test(key),
    ),
  );
  env.RAG__STORAGE__DATABASE_PATH = join(dir, "lancedb");
  env.RAG__STORAGE__DOCUMENTS_PATH = join(dir, "documents");
  const result = spawnSync(process.execPath, [playwright, "test", ...process.argv.slice(2)], {
    cwd: import.meta.dirname,
    env,
    stdio: "inherit",
  });
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  rmSync(dir, { recursive: true, force: true });
}
