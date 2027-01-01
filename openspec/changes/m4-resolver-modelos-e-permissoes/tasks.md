# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-RET-02, REQ-RET-03, REQ-MODEL-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Usar servidores falsos com registro de payloads por capacidade e identidades MCP disjuntas. Verificar matriz de permissões, timeouts, cotas, falhas de autenticação e reordenação inválida.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-RET-02 — Escrever o teste e confirmar a falha no cenário “Descoberta restrita”. Cobrir também “Acesso revogado”.
- [ ] 2.2 REQ-RET-02 — Aplicar interseção das políticas antes de transformar perguntas, ler evidências e compartilhar conteúdo.
- [ ] 2.3 REQ-RET-03 — Escrever o teste e confirmar a falha no cenário “Outra finalidade”. Cobrir também “Falha transitória”, “Lote parcial de vetores”, “Troca em tempo de execução” e “Erro permanente”.
- [ ] 2.4 REQ-RET-03 — Conectar resolução por finalidade aos adaptadores locais e remotos e implementar falhas tipadas.
- [ ] 2.5 REQ-MODEL-01 — Escrever o teste e confirmar a falha no cenário “Novo perfil”. Cobrir também “Permissão retirada” e “Teste de capacidade”.
- [ ] 2.6 REQ-MODEL-01 — Persistir somente referências e opções públicas e mostrar origem efetiva no painel.
- [ ] 2.7 REQ-MODEL-01 — Escrever o teste para o cenário “Perfil efetivo visível” e expor origem por campo sem valores sensíveis.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/inference/flows/model_access/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m4-resolver-modelos-e-permissoes --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
