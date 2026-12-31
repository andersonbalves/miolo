# Miolo

Em português, o miolo do livro reúne as páginas entre as capas. É onde encontramos o texto, as ilustrações e as ideias da obra. O Miolo ajuda você a reencontrar, nos seus documentos, o trecho que responde à sua pergunta.

> **Why Miolo?** In Portuguese, *miolo* is the word for the pages between a book’s covers. That’s where the reader finds the text, illustrations, and ideas. Miolo helps you find the passage in your documents that answers your question.

O repositório está na preparação do ambiente. O [planejamento do produto](docs/miolo-specification.md) descreve as capacidades previstas. A importação, o acervo e a busca ainda não estão implementados.

## Primeiro uso

Instale Git, Rust estável com rustfmt e Clippy, Node.js 26, pnpm 12.30.1, Task 3 e prek. Execute na raiz do clone.

```sh
task setup
task check
```

O setup usa os lockfiles e instala os hooks de pre-commit, commit-msg e pre-push. O pre-push executa a verificação padrão, que dispensa credenciais e serviços externos de inferência.

| Comando | Uso |
|---|---|
| `task` | Listar tarefas |
| `task back:check`, `task front:check` | Verificar uma parte do monorepo |
| `task contracts:check` | Conferir o contrato gerado pelo Rust e os tipos do painel |
| `task format` | Formatar código e configurações |
| `task hooks:run` | Executar o pre-commit sobre os arquivos versionados |
| `task specs`, `task traceability` | Validar artefatos e conferir IDs |

## Configuração local

O binário `miolo-server` resolve a configuração antes de escutar. Os padrões internos são sobrepostos pelo arquivo indicado em `RAG_CONFIG_FILE`, que por sua vez é sobreposto pelas variáveis `RAG__SECAO__CHAVE`, com seções e chaves separadas por dois sublinhados. Caminhos relativos se resolvem na pasta do arquivo ou, sem arquivo, no diretório de trabalho. O servidor só aceita endereços de loopback.

```toml
[storage]
database_path = "data/lancedb"
documents_path = "data/documents"

[search]
result_limit = 10

[connections.gemini]
api_key_file = "secrets/gemini" # ou api_key, nunca os dois

[profiles.padrao]
connection = "gemini" # use "local" para modelo local, sem credencial
```

Variáveis equivalentes: `RAG__STORAGE__DATABASE_PATH`, `RAG__SEARCH__RESULT_LIMIT`, `RAG__CONNECTIONS__GEMINI__API_KEY_FILE`, `RAG__PROFILES__PADRAO__CONNECTION`. Uma configuração inválida interrompe o início com uma linha `invalid_config` que indica campo e origem, nunca o valor. O fluxo está em [local_configuration](back/crates/application/src/runtime/flows/local_configuration/README.md).

## Container

`docker build -t miolo .` gera a imagem com o binário `miolo-server`, o painel em `/opt/miolo/panel` e um usuário sem privilégios. Os dados ficam no volume montado em `/var/lib/miolo`:

```sh
docker run -d --name miolo -v miolo-dados:/var/lib/miolo miolo
```

Recriar o container com o mesmo volume preserva o acervo. O servidor escuta em `127.0.0.1` dentro do container, sem porta publicada.

## Aceitação local

Rode `task acceptance` para gerar os cenários, preparar o Chromium e iniciar o servidor de testes em `127.0.0.1:41876`. A primeira execução pode precisar de rede para instalar o navegador. Uma porta ocupada interrompe a execução. O servidor atual entrega o painel compilado, sem conectar um acervo.

Use `task acceptance:ui` para o navegador, `task acceptance:api` para HTTP ou `task acceptance:validate` para checar os arquivos sem iniciar o servidor. Os relatórios ficam em `acceptance/playwright-report/`. As [regras da suíte](acceptance/AGENTS.md) orientam a escrita dos cenários.

O OpenSpec é local ao workspace. Use `pnpm exec openspec` para obter a versão fixada. Para contribuir, leia [CONTRIBUTING.md](CONTRIBUTING.md).
