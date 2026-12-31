# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-RET-01, REQ-RET-04, REQ-RET-05, REQ-RET-06, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Comparar resultados com referência exata em filtros raros, coleções sobrepostas e consultas multilíngues. Usar propriedades de estabilidade, unicidade, limites e isolamento por revisão.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-RET-01 — Escrever o teste e confirmar a falha no cenário “Filtro raro”. Cobrir também “Mesmo nome de campo”, “Apenas termos” e “Escopo vazio”.
- [ ] 2.2 REQ-RET-01 — Resolver os escopos e filtros por biblioteca e comparar a seleção por lotes com a seleção global.
- [ ] 2.3 REQ-RET-04 — Escrever o teste e confirmar a falha no cenário “Perfil padrão”. Cobrir também “Pergunta multilíngue”, “Diversidade”, “Contexto expandido” e “Trecho isolado”.
- [ ] 2.4 REQ-RET-04 — Implementar decisões determinísticas de ordenação e contexto e integrar diagnósticos dos ramos.
- [ ] 2.5 REQ-RET-05 — Escrever o teste e confirmar a falha no cenário “Busca mista”, cobrindo “Reordenação incompatível”.
- [ ] 2.6 REQ-RET-06 — Escrever o teste e confirmar a falha no cenário “Saída defeituosa” e implementar a preservação da ordem da fusão com aviso.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/search/flows/federation/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m4-federar-buscas --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
