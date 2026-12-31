# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-USE-03, REQ-SEARCH-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Comparar a ordem de IDs com dados determinísticos no painel, HTTP, cliente MCP e ponte STDIO. Exercitar perda do embedder e ausência de chave de geração.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-USE-03 — Escrever o teste e confirmar a falha no cenário “Consulta pelo agente”. Cobrir também “Referência vencida”, “Leitura limitada” e “Tentativa de escrita”.
- [ ] 2.2 REQ-USE-03 — Compartilhar a consulta entre os transportes e validar o mapeamento de resultados, limites e avisos.
- [ ] 2.3 REQ-SEARCH-01 — Escrever o teste e confirmar a falha no cenário “Consulta híbrida”. Cobrir também “Acervo sem candidatos” e “Falha de embedding”.
- [ ] 2.4 REQ-SEARCH-01 — Implementar a fusão por posição, a ordenação de empates e a sinalização de falhas.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/search/flows/evidence/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m1-pesquisar-evidencias --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
