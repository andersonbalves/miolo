# Proposal

## Why

Um manual mistura texto, tabelas, exemplos e diagramas. O usuário precisa conferir onde o conteúdo foi dividido e distinguir o original das inferências feitas sobre ele.

## What Changes

- Inspecionar estratégias de segmentação (REQ-IDX-01).
- Pesquisar imagens preservando sua procedência (REQ-IDX-03).
- Ler seções e recursos por ID com read_section e read_asset (REQ-IDX-03).

Fora do escopo desta mudança ficam o laboratório comparativo e o leitor universal.

## Capabilities

### New Capabilities

- `indexing/content-preparation`: Preparar trechos e recursos visuais rastreáveis com estratégias de segmentação configuráveis e contexto hierárquico.

### Modified Capabilities

Nenhuma.

## Impact

**M3** · Risco alto de truncamento e de atribuir à fonte texto inventado pelo modelo. Reservar tokens especiais, mostrar cortes e rotular derivados.

**Dependências** · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md) e [m1-importar-documentos](../m1-importar-documentos/proposal.md), que define a política de envio usada por OCR e visão.

**Áreas** · IDX. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Ler Document IR, executar tokenizer, OCR local, visão e embedding multimodal conforme capacidade e política. Reusar derivados de imagem por hash e transformação compatível sem perder ocorrência. Vincular descrições e OCR à revisão e ao recurso original.
