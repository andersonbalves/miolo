# Tasks

## 1. Exemplos de aceitação

- [ ] 1.1 Para REQ-OPS-03, REQ-BACKUP-01, traduzir os cenários observáveis do delta em Gherkin em português com as tags correspondentes. Reutilizar exemplos existentes, observar a falha antes de implementar os steps e registrar invariantes internas em testes de integração.
- [ ] 1.2 Preparar a evidência isolada. Restaurar os dois tipos em diretórios temporários limpos e comparar IDs, fontes e revisões. Injetar falhas na troca, procurar credenciais fictícias na saída e verificar que o simulador de cobrança não recebeu chamadas.

## 2. Decisões, efeitos e integração

Para cada requisito, testar primeiro as decisões puras. Integrar os efeitos externos depois de verificar as invariantes.

- [ ] 2.1 REQ-OPS-03 — Escrever o teste e confirmar a falha no cenário “Cópia completa em ambiente limpo”. Cobrir também “Cópia compacta”, “Manifesto corrompido”, “Credencial ausente”, “Exclusão posterior” e “Edição durante a conferência”.
- [ ] 2.2 REQ-OPS-03 — Implementar captura consistente, inspeção, restauração isolada e ativação sob controle do escritor.
- [ ] 2.3 REQ-BACKUP-01 — Escrever o teste e confirmar a falha no cenário “Documento composto”. Cobrir também “Documento isolado” e “Permissão retirada”.
- [ ] 2.4 REQ-BACKUP-01 — Produzir a exportação individual com caminhos relativos e verificar permissões antes da entrega.

## 3. Verificação local

- [ ] 3.1 Concluir os steps, refatorar com os testes verdes e registrar os vínculos dos requisitos em README e `back/crates/application/src/operations/flows/backup/flow.mmd`.
- [ ] 3.2 Atualizar documentação e, conforme o impacto, OpenAPI, tipos gerados, contratos MCP e catálogos pt-BR e en. Conferir as duas localidades em alterações visíveis.
- [ ] 3.3 Executar `pnpm exec openspec validate m6-restaurar-acervo --strict --no-interactive`, `task check` e `task acceptance`. Registrar comandos, resultados reais e limitações antes do arquivamento.
