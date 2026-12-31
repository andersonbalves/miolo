import { join } from "node:path";
import { expect } from "@playwright/test";
import { Given, When, Then } from "../../support/fixtures.ts";
import { type Installation, sensitiveValue } from "../../support/installation.ts";
import { databasePath, documentsPath } from "../../support/container.ts";

const documentName = "documento-de-teste.txt";

async function startAndExpectListening(installation: Installation) {
  const outcome = await installation.start();
  expect(outcome, installation.stderr).toBe("listening");
}

const problems: Record<string, (installation: Installation) => void> = {
  "arquivo de configuração inexistente": (installation) =>
    installation.pointConfigFileTo(join(installation.root, "ausente.toml")),
  "caminho do acervo inacessível": (installation) => {
    const blocker = installation.writeFile("bloqueio", "não é um diretório");
    installation.setVariable("RAG__STORAGE__DATABASE_PATH", blocker);
  },
  "opção desconhecida": (installation) => installation.writeConfigFile("[search]\nresultado = 3\n"),
  "perfil apontando para conexão inexistente": (installation) =>
    installation.writeConfigFile('[profiles.padrao]\nconnection = "gemini"\n'),
  "chave direta e arquivo de chave juntos": (installation) => {
    installation.writeFile("segredo.txt", sensitiveValue);
    installation.writeConfigFile(
      `[connections.gemini]\napi_key = "${sensitiveValue}"\napi_key_file = "segredo.txt"\n`,
    );
  },
  "credencial obrigatória vazia": (installation) =>
    installation.writeConfigFile('[connections.gemini]\napi_key = ""\n'),
};

Given(
  "um arquivo de configuração com limite de consulta {int}",
  ({ installation }, limit: number) => {
    installation.writeConfigFile(`[search]\nresult_limit = ${limit}\n`);
  },
);

Given(
  "que o ambiente define o limite de consulta como {int}",
  ({ installation }, limit: number) => {
    installation.setVariable("RAG__SEARCH__RESULT_LIMIT", String(limit));
  },
);

When("inicio o Miolo com o arquivo de configuração", async ({ installation }) => {
  await startAndExpectListening(installation);
});

When("inicio o Miolo somente com o ambiente", async ({ installation }) => {
  await installation.stop();
  installation.withoutConfigFile();
  await startAndExpectListening(installation);
});

Then(
  "a configuração efetiva usa limite de consulta {int} com origem ambiente",
  ({ installation }, limit: number) => {
    expect(installation.summaryHas(`search.result_limit = ${limit} (source: environment)`)).toBe(
      true,
    );
  },
);

Given(/^que a configuração tem (.+)$/, ({ installation }, problem: string) => {
  const setup = problems[problem];
  if (!setup) throw new Error(`Unknown configuration problem: ${problem}`);
  setup(installation);
});

When("inicio o Miolo", async ({ installation }) => {
  const outcome = await installation.start();
  expect(outcome).toBe("exited");
});

Then("o início é recusado no campo {word}", ({ installation }, field: string) => {
  expect(installation.code, installation.stdout).not.toBe(0);
  expect(installation.diagnosticHas(`field=${field}`), installation.stderr).toBe(true);
});

Then("nenhuma base é criada", ({ installation }) => {
  expect(
    installation.directoryExists(installation.storagePath("RAG__STORAGE__DATABASE_PATH")),
  ).toBe(false);
  expect(installation.directoryExists(installation.documentsPath)).toBe(false);
});

Then("o valor sensível não aparece no diagnóstico", ({ installation }) => {
  expect(installation.stdout + installation.stderr).not.toContain(sensitiveValue);
});

Given("que caminhos e perfil local vêm do ambiente", ({ installation }) => {
  installation.setVariable("RAG__PROFILES__PADRAO__CONNECTION", "local");
});

When("inicio o Miolo sem arquivo de configuração", async ({ installation }) => {
  installation.withoutConfigFile();
  await startAndExpectListening(installation);
});

Then("o Miolo inicia", ({ installation }) => {
  expect(installation.listening, installation.stderr).toBe(true);
});

Then("a configuração efetiva declara o perfil padrao com conexão local", ({ installation }) => {
  expect(installation.summaryHas("profiles.padrao.connection = local (source: environment)")).toBe(
    true,
  );
});

Then("nenhuma credencial é exigida", ({ installation }) => {
  expect(installation.stdout).not.toContain(".credential");
});

Given("que o Miolo foi iniciado com os caminhos do acervo", async ({ installation }) => {
  await startAndExpectListening(installation);
  await installation.stop();
});

Given("que o diretório do acervo contém um documento de teste", ({ installation }) => {
  installation.writeFile(join("data", "documents", documentName), "conteúdo sintético");
});

When("reinicio o Miolo com os mesmos caminhos", async ({ installation }) => {
  await startAndExpectListening(installation);
});

Then("o Miolo inicia no destino configurado", ({ installation }) => {
  expect(
    installation.summaryHas(
      `storage.database_path = ${installation.databasePath} (source: environment)`,
    ),
  ).toBe(true);
});

Then("o documento de teste continua no diretório do acervo", ({ installation }) => {
  expect(installation.fileExists(join(installation.documentsPath, documentName))).toBe(true);
});

Given("que o Miolo roda em container com volume de dados", async ({ container }) => {
  const outcome = await container.start();
  expect(outcome, container.logs()).toBe("listening");
});

Given("que o volume contém um documento de teste", ({ container }) => {
  container.exec(
    `mkdir -p ${documentsPath} && echo conteudo-sintetico > ${documentsPath}/${documentName}`,
  );
});

When("recrio o container com o mesmo volume", async ({ container }) => {
  const outcome = await container.recreate();
  expect(outcome, container.logs()).toBe("listening");
});

Then("o Miolo inicia no destino configurado do container", ({ container }) => {
  expect(container.logs().split("\n")).toContain(
    `storage.database_path = ${databasePath} (source: environment)`,
  );
});

Then("o documento de teste continua no volume", ({ container }) => {
  expect(container.fileExists(`${documentsPath}/${documentName}`)).toBe(true);
});
