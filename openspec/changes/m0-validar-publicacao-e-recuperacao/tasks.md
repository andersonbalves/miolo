# Tasks

## 1. Exemplos de aceitação

- [x] 1.1 Para REQ-BASE-03, decidir se os cenários deste delta ganham aceitação HTTP ou MCP. Sem superfície pública nesta etapa, registrar a dispensa e manter os testes de integração como evidência.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [x] 2.1 REQ-BASE-03 — Escrever o teste e confirmar a falha no cenário "Queda durante a preparação". Cobrir também "Queda após a troca" e "Escrita atrasada".
- [x] 2.2 REQ-BASE-03 — Modelar a decisão de publicação e comprovar a troca e a reconciliação no armazenamento real.

## 3. Verificação local

- [x] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/indexing/flows/publication/flow.mmd`.
- [x] 3.2 Atualizar documentação afetada e conferir que nenhuma tela foi alterada.
- [x] 3.3 Executar `pnpm exec openspec validate m0-validar-publicacao-e-recuperacao --strict --no-interactive`, `task check`. Registrar comandos, resultados reais e limitações antes do arquivamento.
