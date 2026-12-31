# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-IDX-04, REQ-IDX-05, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Testar falhas antes e depois da troca, leitores concorrentes, credencial rotacionada e exclusão durante reconstrução. Verificar por propriedade que toda evidência retornada pertence ao conjunto elegível.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-IDX-04 — Escrever o teste e confirmar a falha no cenário “Mesma dimensão e outro modelo”. Cobrir também “Migração em andamento”, “Candidata inválida” e “Configuração compatível”.
- [ ] 2.2 REQ-IDX-04 — Calcular impactos de mudanças, isolar candidatos e promover sob comparação de versão.
- [ ] 2.3 REQ-IDX-05 — Escrever o teste e confirmar a falha no cenário “Capítulo corrigido”. Cobrir também “Exclusão prioritária” e “Escrita concorrente”.
- [ ] 2.4 REQ-IDX-05 — Comparar hashes e dependências, aplicar invalidações e conferir o conjunto elegível no rollback.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/indexing/flows/generations/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m3-reconstruir-indices --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
