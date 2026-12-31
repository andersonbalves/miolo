# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-OPS-02, REQ-COST-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Usar disco simulado e eventos repetidos de um provedor falso. Comparar o relatório global com os IDs únicos de chamada e testar os limites do alerta.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-OPS-02 — Escrever o teste e confirmar a falha no cenário “Confirmação de serviço pago”. Cobrir também “Preço ausente”, “Alerta de consumo”, “Sem espaço inicial” e “Disco esgotado durante escrita”.
- [ ] 2.2 REQ-OPS-02 — Integrar a previsão de gasto ao início dos trabalhos e a verificação de espaço à reconstrução.
- [ ] 2.3 REQ-COST-01 — Escrever o teste e confirmar a falha no cenário “Consulta federada”. Cobrir também “Entrega repetida” e “Nova tentativa faturável”.
- [ ] 2.4 REQ-COST-01 — Registrar chamadas e atribuições separadas e projetar os totais do painel.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/operations/flows/usage/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m6-acompanhar-consumo --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
