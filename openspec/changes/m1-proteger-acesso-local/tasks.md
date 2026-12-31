# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-USE-01, REQ-USE-04, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Testar relógio controlado e invalidação pelo servidor, requisições com origem indevida e os fluxos de edição pelo teclado em pt-BR e en.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-USE-01 — Escrever o teste e confirmar a falha no cenário “Entrada remota”. Cobrir também “Sessão encerrada”, “Origem indevida” e “Credenciais independentes”.
- [ ] 2.2 REQ-USE-01 — Aplicar decisão de acesso ao servidor, ao mapeamento de portas e ao ciclo de login.
- [ ] 2.3 REQ-USE-04 — Escrever o teste e confirmar a falha no cenário “Edição em curso”.
- [ ] 2.4 REQ-USE-04 — Completar a integração dos catálogos com transições de idioma e preservar estado de formulários.
- [ ] 2.5 Montar o arquivo de configuração somente para leitura e separar o volume de secrets no container, com teste de montagem e de permissão.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/access/flows/local_session/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m1-proteger-acesso-local --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
