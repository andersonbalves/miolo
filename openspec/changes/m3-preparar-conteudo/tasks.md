# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-IDX-01, REQ-IDX-03, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Gerar sequências de blocos curtos e longos para testar limites e intervalos. Usar um código de erro em imagem, uma figura repetida e um diagrama com descrição simulada.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-IDX-01 — Escrever o teste e confirmar a falha no cenário “Comparação de limites”. Cobrir também “Estrutura preservada”, “Configuração impossível” e “Unidade grande”.
- [ ] 2.2 REQ-IDX-01 — Implementar os quatro planejadores, a divisão de blocos grandes e os vínculos da prévia ao original.
- [ ] 2.3 REQ-IDX-03 — Escrever o teste e confirmar a falha no cenário “Código em captura de tela”. Cobrir também “Diagrama explicado”, “Recurso repetido” e “Processamento restrito”.
- [ ] 2.4 REQ-IDX-03 — Adaptar o processamento por tipo de imagem e disponibilizar o recurso da ocorrência citada. Expor read_section e read_asset com o cenário “Leitura do recurso pelo MCP”.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/indexing/flows/content_preparation/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m3-preparar-conteudo --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
