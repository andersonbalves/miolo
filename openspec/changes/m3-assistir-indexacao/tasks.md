# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-IDX-02, REQ-ADVICE-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Simular resposta com propriedades desconhecidas, campos protegidos e instrução maliciosa. Contar envios e verificar que a edição de rascunho não altera a versão consultável.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-IDX-02 — Escrever o teste e confirmar a falha no cenário “Revisão seletiva”. Cobrir também “Valores protegidos”, “Análise indisponível” e “Mudança de extração”.
- [ ] 2.2 REQ-IDX-02 — Implementar revisão de sugestões, autorização independente e continuidade manual.
- [ ] 2.3 REQ-ADVICE-01 — Escrever o teste e confirmar a falha no cenário “Envio por amostra”. Cobrir também “Mudança do perfil base” e “Análise antiga”.
- [ ] 2.4 REQ-ADVICE-01 — Calcular o plano de análise e a configuração efetiva e registrar a procedência sanitizada.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/indexing/flows/advisor/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m3-assistir-indexacao --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
