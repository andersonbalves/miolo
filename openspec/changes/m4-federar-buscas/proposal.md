# Proposal

## Why

Pesquisar várias bibliotecas pode misturar modelos incompatíveis ou excluir um resultado raro quando os filtros são aplicados tarde demais.

## What Changes

- Aplicar elegibilidade antes do limite de candidatos (REQ-RET-01).
- Configurar recuperação, diversidade e expansão (REQ-RET-04).
- Fundir bibliotecas com políticas distintas e tratar reordenação inválida (REQ-RET-05, REQ-RET-06).

Fora do escopo desta mudança ficam Query Decomposition, HyDE e fusão por soma de scores normalizados.

## Capabilities

### New Capabilities

- `search/federation`: Consultar múltiplos documentos, coleções e bibliotecas com filtros prévios, ordenação explicável e expansão de contexto controlada.

### Modified Capabilities

Nenhuma.

## Impact

**M4** · Risco alto de resultados omitidos ou indevidos. Comparar com busca exata sob filtros seletivos e definir a composição de seletores mistos em revisão antes de expor combinações ambíguas.

**Dependências** · [m2-organizar-acervo](../m2-organizar-acervo/proposal.md) e [m4-resolver-modelos-e-permissoes](../m4-resolver-modelos-e-permissoes/proposal.md).

**Áreas** · RET. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Resolver permissões e escopo antes de reformular. Despachar BM25 e vetores por geração, compartilhando o embedding da pergunta só sob assinatura e política compatíveis. Em listas grandes, comparar filtros materializados com lotes e mesclagem global por ramo antes da fusão.
