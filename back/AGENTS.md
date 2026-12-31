# Backend Rust

Use a skill `flow-first-fcis-rust`. O workspace separa camadas em crates. O grafo permitido é verificado por [back-boundaries.mjs](../scripts/back-boundaries.mjs).

- `domain` usa `core` e, quando necessário, `alloc`. Modele IDs e estados incompatíveis com tipos distintos. Use construtores validados, enums e `Result`. Faça correspondência exaustiva. Nunca use panic, unwrap ou expect para uma falha esperada.
- Organize decisões em `domain/src/<area>/decisions/` e fluxos em `application/src/<area>/flows/<flow>/`. A aplicação orquestra as decisões e os efeitos de saída. Concentre chamadas externas em `infrastructure`. Não deixe tipos de driver vazarem para as decisões.
- Componha entradas HTTP e MCP no servidor. Converta DTOs em tipos validados. Registre rotas HTTP no mesmo roteador do exportador Utoipa. O contrato versionado não deve conter segredos. Mapeie falhas de infraestrutura separadamente de rejeições do domínio.
- Novos membros herdam os lints do workspace. Use `req_cat_01_imports_supported_files` para uma função que comprova `REQ-CAT-01`. Inclua o ID literal na rastreabilidade do fluxo.
- Teste decisões com valores simples e propriedades. Teste persistência em diretórios isolados e provedores com respostas simuladas. A aceitação pública do projeto usa Playwright BDD, inclusive para regras observáveis pela API.
