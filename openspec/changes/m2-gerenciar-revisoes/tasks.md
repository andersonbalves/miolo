# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-CAT-04, REQ-CAT-05, REQ-CAT-06, REQ-CAT-07, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Injetar falhas em transferência, lotes e troca de referência. Repetir o cenário dos manuais de 2023 e 2026 pelo painel e pelo cliente MCP com autorização equivalente.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-CAT-04 — Escrever o teste e confirmar a falha no cenário “Lote interrompido”. Cobrir também “Navegador fechado”, “Substituição falha” e “Restauração”.
- [ ] 2.2 REQ-CAT-04 — Implementar transições da fila, recuperação por etapa, histórico e restauração.
- [ ] 2.3 REQ-CAT-05 — Escrever o teste e confirmar a falha no cenário “Exclusão durante processamento”. Cobrir também “Limpeza adiada”, “Limite de histórico” e “Referência vencida”.
- [ ] 2.4 REQ-CAT-05 — Invalidar referências, implementar retenção configurável por idade e quantidade e separar a limpeza física.
- [ ] 2.5 REQ-CAT-06 — Escrever o teste e confirmar a falha no cenário “Dois manuais”. Cobrir também “Atualização publicada”.
- [ ] 2.6 REQ-CAT-06 — Integrar troca de revisão, filtro compartilhado e resolução de referência.
- [ ] 2.7 REQ-CAT-07 — Escrever o teste e confirmar a falha no cenário “Reindexação paga”, sem iniciar trabalho antes da confirmação.
- [ ] 2.8 REQ-CAT-07 — Implementar a reindexação sobre a revisão ativa e publicar pelo fluxo do M0.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/catalog/flows/revisions/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m2-gerenciar-revisoes --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
