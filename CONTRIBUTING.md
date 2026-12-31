# Como contribuir

Prepare a máquina pelo [README](README.md). Consulte as [regras comuns](AGENTS.md) e o [ciclo do OpenSpec](openspec/config.yaml).

1. Para mudar um comportamento, proponha a mudança com `openspec-propose` e aguarde a revisão antes do apply. Uma única proposta pode cobrir servidor e painel.
2. Na branch da mudança, comece pelo teste que falha. Se o contrato HTTP mudar, execute `task contracts:generate` e revise o diff do OpenAPI e dos tipos gerados.
3. Use `task check` e, para comportamento observável, `task acceptance`. Registre o que passou e o que ficou sem verificação. Siga o lifecycle para verificar, sincronizar, arquivar e propor o PR.

Escreva Conventional Commits com descrição em português, por exemplo `fix(catalog): preservar a categoria ao substituir um documento`. Os escopos opcionais aceitos ficam em [prek.toml](prek.toml). O hook confere a estrutura. O idioma e o sentido da mensagem são conferidos na revisão.
