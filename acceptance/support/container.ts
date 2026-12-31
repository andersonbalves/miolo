import { execFileSync, spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { resolve } from "node:path";

const repository = resolve(import.meta.dirname, "../..");
const listening = "miolo: listening on ";
// Paths fixed by the image: the data volume is mounted at this root.
export const dataRoot = "/var/lib/miolo";
export const databasePath = `${dataRoot}/data/lancedb`;
export const documentsPath = `${dataRoot}/data/documents`;
const image = "miolo-acceptance:local";

let built = false;
/** Builds the image once per run; Docker layer cache makes later builds cheap. */
function ensureImage() {
  if (built) return;
  execFileSync("docker", ["build", "--tag", image, repository], { stdio: "inherit" });
  built = true;
}

function docker(args: string[]) {
  const result = spawnSync("docker", args, { encoding: "utf8" });
  if (result.error) throw result.error;
  return { status: result.status, output: result.stdout + result.stderr };
}

/** A private container with its own data volume, removed when the scenario closes. */
export class Container {
  readonly name = `miolo-acceptance-${randomUUID().slice(0, 8)}`;
  readonly volume = `${this.name}-data`;

  private run() {
    const result = docker([
      "run",
      "--detach",
      "--name",
      this.name,
      "--volume",
      `${this.volume}:${dataRoot}`,
      image,
    ]);
    if (result.status !== 0) throw new Error(`docker run falhou: ${result.output}`);
  }

  /** Resolves when the server listens or the container stops. */
  async start(timeoutMs = 60_000): Promise<"listening" | "exited"> {
    ensureImage();
    this.run();
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      if (this.logs().includes(listening)) return "listening";
      if (!this.running()) return "exited";
      await new Promise((done) => setTimeout(done, 200));
    }
    throw new Error(`Tempo esgotado aguardando ${listening.trim()} em ${this.name}`);
  }

  /** Recreates the container with the same volume, as an administrator does after an image update. */
  async recreate() {
    docker(["rm", "--force", this.name]);
    return this.start();
  }

  logs() {
    return docker(["logs", this.name]).output;
  }

  running() {
    const result = docker(["inspect", "--format", "{{.State.Running}}", this.name]);
    return result.status === 0 && result.output.trim() === "true";
  }

  exec(command: string) {
    const result = docker(["exec", this.name, "sh", "-c", command]);
    if (result.status !== 0) throw new Error(`docker exec falhou: ${result.output}`);
  }

  fileExists(path: string) {
    const result = docker(["exec", this.name, "test", "-f", path]);
    return result.status === 0;
  }

  close() {
    docker(["rm", "--force", this.name]);
    docker(["volume", "rm", "--force", this.volume]);
  }
}
