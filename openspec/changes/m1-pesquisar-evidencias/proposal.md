# Proposal

## Why

Uma pergunta deve levar à mesma fonte pelo painel ou por um agente local, inclusive quando a geração de respostas estiver desligada.

## What Changes

- Consultar a mesma evidência por painel e MCP (REQ-USE-03).
- Recuperar por termos e similaridade (REQ-SEARCH-01).

Fora do escopo desta mudança ficam a busca entre bibliotecas, o reranking avançado e a geração de respostas.

## Capabilities

### New Capabilities

- `search/evidence`: Recuperar trechos verificáveis em uma biblioteca por termos, similaridade ou busca híbrida com o mesmo contrato em todos os canais.

### Modified Capabilities

Nenhuma.

## Impact

**M1** · Risco crítico de vazamento por referência antiga. Fixar geração e revisão por consulta e revalidar a leitura antes de devolver conteúdo.

**Dependências** · [m1-importar-documentos](../m1-importar-documentos/proposal.md).

**Áreas** · USE, SEARCH. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Unificar POST /search e a ferramenta search. Em cada ramo aplicar escopo e revisões elegíveis antes do limite. Expor MCP Streamable HTTP e ponte STDIO com logs em stderr, sem outro processo abrir LanceDB. Propor list_libraries, describe_library, search e read_chunk.
