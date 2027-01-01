# Proposal

## Why

A organização precisa acompanhar a leitura sem pagar novamente por embeddings. Classificações compartilhadas tornam filtros reutilizáveis entre bibliotecas.

## What Changes

- Organizar sem duplicar o acervo (REQ-CAT-02).
- Aplicar templates e alterações em lote (REQ-CAT-03).
- Combinar filtros tipados (REQ-FILTER-01).
- Expor coleções e campos pelo MCP com list_collections e describe_collection (REQ-CAT-02).

Fora do escopo desta mudança ficam a cópia automática de documentos entre bibliotecas e a busca federada.

## Capabilities

### New Capabilities

- `catalog/organization`: Organizar documentos em pastas, categorias, tags e coleções e aplicar filtros tipados com identidades estáveis.

### Modified Capabilities

Nenhuma.

## Impact

**M2** · Risco alto de mudanças silenciosas em filtros salvos. Conferir referências e exigir prévia de alterações de esquema. Confirmar em revisão o alcance global ou local dos vocabulários.

**Dependências** · [m1-pesquisar-evidencias](../m1-pesquisar-evidencias/proposal.md).

**Áreas** · CAT, FILTER. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Resolver no catálogo apenas campos e operadores válidos. Propor texto, número, data, booleano, opção, lista de textos e conjunto. Prévia de lote contém versões esperadas e plano de migração. Publicar o conjunto validado sob controle do escritor.
