# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-EXP-01, REQ-EVAL-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Capturar a geração antes e depois do ensaio, simular expiração e exclusão durante execução e confrontar a ordenação obtida com referências sintéticas conhecidas.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-EXP-01 — Escrever o teste e confirmar a falha no cenário “Mesma geração”. Cobrir também “Dois cortes”, “Encerramento” e “Amostra modificada”.
- [ ] 2.2 REQ-EXP-01 — Separar plano de comparação, execução temporária, apresentação das diferenças e limpeza.
- [ ] 2.3 REQ-EVAL-01 — Escrever o teste e confirmar a falha no cenário “Evidência perdida na recuperação”. Cobrir também “Sem referência esperada” e “Perfil salvo”.
- [ ] 2.4 REQ-EVAL-01 — Calcular indicadores por etapa e expor o salvamento de configurações permitidas.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/evaluation/flows/playground/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m5-comparar-estrategias --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
