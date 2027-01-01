# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-CAT-02, REQ-CAT-03, REQ-FILTER-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Comparar predicados com conjuntos de referência em testes de propriedade. Simular duas edições simultâneas e confirmar ausência de chamadas de embedding ao classificar.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-CAT-02 — Escrever o teste e confirmar a falha no cenário “Classificação atualizada”. Cobrir também “Rótulo alterado” e “Remoção de coleção”.
- [ ] 2.2 REQ-CAT-02 — Implementar associações, hierarquia e atualização das coleções calculadas pelo filtro.
- [ ] 2.3 REQ-CAT-03 — Escrever o teste e confirmar a falha no cenário “Templates compartilhados”. Cobrir também “Migração incompatível” e “Prévia vencida”.
- [ ] 2.4 REQ-CAT-03 — Implementar identidade dos campos, edição de templates e confirmação versionada de lotes.
- [ ] 2.5 REQ-FILTER-01 — Escrever o teste e confirmar a falha no cenário “Ano e tags”. Cobrir também “Categoria ancestral”, “Coleção sem restrições” e “Valores vazios”.
- [ ] 2.6 REQ-FILTER-01 — Implementar predicados compartilhados pela listagem, coleções inteligentes e pesquisa.
- [ ] 2.7 REQ-CAT-02 — Escrever o teste para o cenário “Edição de metadados de documento existente” e implementar `list_collections` e `describe_collection` sobre o mesmo contrato de domínio.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/catalog/flows/organization/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m2-organizar-acervo --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
