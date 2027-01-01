# Tasks

## 1. Amostras

- [ ] 1.1 Criar amostras sintéticas dos quatro formatos em português e inglês, com termos conhecidos e uma amostra difícil por formato.
- [ ] 1.2 Registrar o ambiente de referência (CPU, RAM, disco) e as versões candidatas de extrator, LanceDB e modelos.

## 2. Decisões e efeitos

- [ ] 2.1 REQ-BASE-04 — Escrever o teste que falha no cenário "Dados ainda sem otimização" com os quatro formatos.
- [ ] 2.2 REQ-BASE-04 — Implementar extração para blocos e intervalos e a associação à origem, com testes do cenário "Origem indisponível".
- [ ] 2.3 REQ-BASE-04 — Implementar consulta lexical e vetorial com predicado antes do limite e validar a elegibilidade no LanceDB real.
- [ ] 2.4 REQ-BASE-04 — Exercitar o contrato de embedding com Gemini simulado e ONNX local, incluindo o cenário "Contrato de provedor incompleto".

## 3. Verificação local

- [ ] 3.1 Registrar os vínculos em README e em `back/crates/application/src/retrieval/flows/proof/flow.mmd`.
- [ ] 3.2 Executar `pnpm exec openspec validate m0-provar-extracao-e-provedores --strict --no-interactive`, `task check` e `task acceptance` (sem cenários de tela nesta change, registrar a dispensa). Registrar comandos, resultados e limitações.
