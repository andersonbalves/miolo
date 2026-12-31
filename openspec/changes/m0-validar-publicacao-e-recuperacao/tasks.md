# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-BASE-03, REQ-BASE-04, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Injetar falhas antes e depois da troca em LanceDB descartável. Comparar busca exata com itens recém-gravados. Usar Gemini simulado e ensaio real separado sob autorização, além de ONNX local.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-BASE-03 — Escrever o teste e confirmar a falha no cenário “Queda durante a preparação”. Cobrir também “Queda após a troca” e “Escrita atrasada”.
- [ ] 2.2 REQ-BASE-03 — Modelar a decisão de publicação e comprovar a troca e a reconciliação no armazenamento real.
- [ ] 2.3 REQ-BASE-04 — Escrever o teste e confirmar a falha no cenário “Dados ainda sem otimização”. Cobrir também “Vetor incompatível” e “Origem indisponível”.
- [ ] 2.4 REQ-BASE-04 — Construir a matriz de amostras e validar a publicação usando os adaptadores e filtros reais.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/indexing/flows/publication/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m0-validar-publicacao-e-recuperacao --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
