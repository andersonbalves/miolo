import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const repository = resolve(import.meta.dirname, "../..");
const listening = "miolo: listening on ";
// Synthetic credential: it must never reach stdout or stderr.
export const sensitiveValue = "segredo-sintetico-123";

export type Outcome = "listening" | "exited";

let built = false;
/** Builds the server binary once, so each start runs the binary itself and stopping it stops the server. */
function serverBinary() {
  const binary = join(repository, "target", "debug", "miolo-server");
  if (!built) {
    execFileSync(
      "cargo",
      [
        "build",
        "--manifest-path",
        join(repository, "Cargo.toml"),
        "--offline",
        "--locked",
        "--quiet",
        "-p",
        "miolo-server",
        "--bin",
        "miolo-server",
      ],
      { stdio: "inherit" },
    );
    built = true;
  }
  return binary;
}

/** A private installation: its own directories, configuration file and child process. */
export class Installation {
  readonly root = mkdtempSync(join(tmpdir(), "miolo-configuracao-"));
  readonly databasePath = join(this.root, "data", "lancedb");
  readonly documentsPath = join(this.root, "data", "documents");
  private readonly variables = new Map<string, string>([
    ["RAG__STORAGE__DATABASE_PATH", this.databasePath],
    ["RAG__STORAGE__DOCUMENTS_PATH", this.documentsPath],
  ]);
  private configFile: string | undefined;
  private child?: ChildProcess;
  private output = "";
  private errors = "";
  private exitCode: number | null = null;
  private outcome?: Promise<Outcome>;

  setVariable(name: string, value: string) {
    this.variables.set(name, value);
  }

  storagePath(name: "RAG__STORAGE__DATABASE_PATH" | "RAG__STORAGE__DOCUMENTS_PATH") {
    return this.variables.get(name) ?? "";
  }

  /** Writes a configuration file inside the private root and points the bootstrap at it. */
  writeConfigFile(content: string, name = "config.toml") {
    const path = join(this.root, name);
    writeFileSync(path, content);
    this.configFile = path;
    return path;
  }

  pointConfigFileTo(path: string) {
    this.configFile = path;
  }

  withoutConfigFile() {
    this.configFile = undefined;
  }

  writeFile(relativePath: string, content: string) {
    const path = join(this.root, relativePath);
    mkdirSync(join(path, ".."), { recursive: true });
    writeFileSync(path, content);
    return path;
  }

  /** Starts the real server binary; resolves when it listens or exits. */
  start(): Promise<Outcome> {
    this.output = "";
    this.errors = "";
    this.exitCode = null;
    const environment: NodeJS.ProcessEnv = Object.fromEntries(
      Object.entries(process.env).filter(([key]) => !/^(RAG_|RAG__|MIOLO_)/.test(key)),
    );
    for (const [name, value] of this.variables) environment[name] = value;
    if (this.configFile) environment.RAG_CONFIG_FILE = this.configFile;
    this.child = spawn(serverBinary(), [], {
      cwd: this.root,
      env: { ...environment, RAG__SERVER__ADDRESS: "127.0.0.1:0" },
    });
    const child = this.child;
    this.outcome = new Promise<Outcome>((resolveOutcome) => {
      child.stdout?.on("data", (chunk: Buffer) => {
        this.output += chunk.toString();
        if (this.output.includes(listening)) resolveOutcome("listening");
      });
      child.stderr?.on("data", (chunk: Buffer) => {
        this.errors += chunk.toString();
      });
      child.on("exit", (code) => {
        this.exitCode = code;
        resolveOutcome("exited");
      });
    });
    return this.outcome;
  }

  get stdout() {
    return this.output;
  }

  get stderr() {
    return this.errors;
  }

  get listening() {
    return this.output.includes(listening);
  }

  /** Summary lines are printed before the listening line, so they are complete once it appears. */
  summaryHas(line: string) {
    return this.output.split("\n").includes(line);
  }

  diagnosticHas(token: string) {
    return this.errors.split(/\s+/).includes(token);
  }

  get exited() {
    return this.exitCode !== null;
  }

  get code() {
    return this.exitCode;
  }

  async stop() {
    const child = this.child;
    if (!child || child.exitCode !== null || child.signalCode !== null) return;
    await new Promise<void>((done) => {
      child.once("exit", () => done());
      child.kill("SIGTERM");
    });
  }

  directoryExists(path: string) {
    return existsSync(path) && statSync(path).isDirectory();
  }

  fileExists(path: string) {
    return existsSync(path) && statSync(path).isFile();
  }

  async close() {
    await this.stop();
    rmSync(this.root, { recursive: true, force: true });
  }
}
