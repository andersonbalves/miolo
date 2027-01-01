# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-USE-02, REQ-USE-05, REQ-USE-06, REQ-ING-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Usar arquivos sintéticos em português e inglês, contador de chamadas por lote e modelo simulado. Conferir no painel os quatro formatos e a correspondência entre trechos e fonte.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-USE-02 — Escrever o teste e confirmar a falha no cenário “Primeiro documento”. Cobrir também “Documento sem texto”, “Repetição” e “Homônimo”.
- [ ] 2.2 REQ-USE-02 — Conectar catálogo, fila, normalização, segmentação estrutural e publicação à seleção no painel.
- [ ] 2.3 REQ-USE-05 — Escrever o teste e confirmar a falha no cenário “Recusa inicial”. Cobrir também “Perfil alterado” e “Execução autorizada”.
- [ ] 2.4 REQ-USE-05 — Vincular autorização e perfil, aplicar a política antes de cada lote e impedir substituição silenciosa do provedor.
- [ ] 2.5 REQ-ING-01 — Escrever o teste e confirmar a falha no cenário “Trecho entre blocos”. Cobrir também “Sem página confiável”.
- [ ] 2.6 REQ-ING-01 — Persistir a representação intermediária e validar a recomposição dos trechos, inclusive sobreposições.
- [ ] 2.7 REQ-USE-06 — Escrever o teste e confirmar a falha no cenário “Importação em andamento”, com troca de idioma durante o processamento.
- [ ] 2.8 REQ-USE-06 — Manter o progresso do trabalho independente do idioma da interface.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/ingestion/flows/document_import/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m1-importar-documentos --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
