# Painel React

Use a skill `flow-first-fcis-typescript` e a [matriz de imports](../.dependency-cruiser.cjs). O domínio compila sem DOM, Node e React. Use tipos imutáveis, uniões discriminadas e transições puras. Aplique FCIS a regras e fluxos. Um componente que só apresenta dados não precisa de orquestrador.

- Componentes e hooks de entrada ficam em `adapters/inbound`. Mantenha HTTP, SSE e conversão de DTOs em `adapters/outbound`. Valide dados recebidos em tempo de execução. Não edite `api.gen.ts` manualmente.
- Ao usar `useReducer`, separe transição e efeitos. Proteja rascunhos de respostas atrasadas. O servidor é a autoridade sobre permissões e gravações.
- Textos visíveis, avisos e nomes acessíveis pertencem aos catálogos `pt-BR.json` e `en.json`. Preserve parâmetros e pluralização. Não traduza dados do usuário.
- Nomes de testes Vitest começam pelo ID literal, por exemplo `REQ-USE-04 keeps translations in sync`. Teste decisões sem montar React e adaptadores com respostas simuladas.
- Fixe versões exatas das dependências diretas e atualize o lockfile do pnpm.
