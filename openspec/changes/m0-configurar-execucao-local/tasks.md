# Tasks

## 1. Exemplos de aceitação

- [x] 1.1 Para REQ-BASE-01, REQ-BASE-02, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Comparar instalação nativa e container em ambiente isolado. Executar o cenário inicial bilíngue, compilar para Windows e Linux e provar a rejeição de uma importação de infraestrutura pelo domínio.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-BASE-01 — Escrever o teste e confirmar a falha no cenário “Preferência inicial”. Cobrir também “Reinício no Docker”.
- [ ] 2.2 REQ-BASE-01 — Completar o empacotamento do painel e registrar a matriz local de plataformas e idiomas.
- [x] 2.3 REQ-BASE-02 — Escrever o teste e confirmar a falha no cenário “Precedência previsível”. Cobrir também “Configuração incompleta”, “Chave ambígua” e “Apenas ambiente”.
- [x] 2.4 REQ-BASE-02 — Testar a resolução pura e conectar leitura, validação e diagnóstico ao bootstrap.

## 3. Verificação local

- [x] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/runtime/flows/local_configuration/flow.mmd`.
- [x] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [x] 3.3 Executar `pnpm exec openspec validate m0-configurar-execucao-local --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
