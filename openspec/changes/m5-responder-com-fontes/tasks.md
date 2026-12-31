# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-ASK-01, REQ-ASK-02, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Simular modelo com fonte inexistente e afirmação não sustentada. Interceptar o contexto enviado e avaliar pelo painel e contrato HTTP os dois modos de geração e três seleções.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-ASK-01 — Escrever o teste e confirmar a falha no cenário “Versão ausente”. Cobrir também “Conhecimento adicional”, “Citação inexistente” e “Cobertura parcial”.
- [ ] 2.2 REQ-ASK-01 — Modelar o resultado por grau de sustentação e validar citações contra a seleção autorizada.
- [ ] 2.3 REQ-ASK-02 — Escrever o teste e confirmar a falha no cenário “Seleção manual”. Cobrir também “Seleção híbrida”, “Acesso retirado” e “Abrir referência”.
- [ ] 2.4 REQ-ASK-02 — Integrar seleção de trechos, revalidação, orçamento e navegação até a fonte.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/answers/flows/grounding/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m5-responder-com-fontes --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
