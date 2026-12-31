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

O OpenSpec é local ao workspace. Use `pnpm exec openspec` para obter a versão fixada. Para contribuir, leia [CONTRIBUTING.md](CONTRIBUTING.md).
