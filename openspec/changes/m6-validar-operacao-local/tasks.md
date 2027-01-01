# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-OPS-01, REQ-OPS-04, REQ-OPS-05, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Repetir em Windows e Linux com rede externa bloqueada. Conferir destinos, relatórios, citações e credenciais sintéticas. Registrar hardware, versões, tamanho do corpus e configuração das séries frias e aquecidas.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-OPS-01 — Escrever o teste e confirmar a falha no cenário “Acervo offline”. Cobrir também “Geração local” e “Modelo indisponível”.
- [ ] 2.2 REQ-OPS-01 — Automatizar a execução isolada dos fluxos existentes com modelos locais e comparar fontes pelo painel e MCP.
- [ ] 2.3 REQ-OPS-04 — Escrever o teste e confirmar a falha no cenário “Rotação de chave”. Cobrir também “Diagnóstico de falha”, “Arquivo malicioso” e “Instrução embutida”.
- [ ] 2.4 REQ-OPS-04 — Verificar rotação e sanitização nas bordas e exercitar os limites de extração e inferência.
- [ ] 2.5 REQ-OPS-05 — Escrever o teste e confirmar a falha no cenário “Máquina limpa”. Cobrir também “Avaliação comparável”, “Carga documentada” e “Painel nativo e no container”.
- [ ] 2.6 REQ-OPS-05 — Publicar guias no repositório e registrar resultados de recuperação, desempenho e custos por ambiente.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos no guia de avaliação e nos READMEs dos fluxos exercitados.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m6-validar-operacao-local --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
