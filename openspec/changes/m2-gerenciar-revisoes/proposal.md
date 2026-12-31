# Proposal

## Why

Uma atualização lenta ou interrompida não pode retirar o manual que o usuário ainda consulta. Uma exclusão precisa prevalecer sobre trabalhos antigos.

## What Changes

- Retomar operações e restaurar versões (REQ-CAT-04).
- Excluir conteúdo e controlar retenção (REQ-CAT-05).
- Preservar classificação e identidade na substituição (REQ-CAT-06).
- Reindexar um documento sob a configuração vigente, com custo confirmado (REQ-CAT-07).

Fora do escopo desta mudança ficam a restauração de uma instalação completa e a troca do espaço vetorial.

## Capabilities

### New Capabilities

- `catalog/revisions`: Acompanhar e repetir tarefas sem duplicação, substituir um documento e recuperar revisões preservando a identidade e os metadados.

### Modified Capabilities

Nenhuma.

## Impact

**M2** · Risco crítico de perda ou reaparecimento de conteúdo. Revalidar a revisão esperada e as exclusões ao publicar e ao responder.

**Dependências** · [m2-importar-pacotes](../m2-importar-pacotes/proposal.md) e [m2-organizar-acervo](../m2-organizar-acervo/proposal.md).

**Áreas** · CAT. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Fila persistente por arquivo com progresso, cancelamento cooperativo e repetição isolada. Substituição passa pela publicação do M0. Exclusão invalida imediatamente a referência e agenda remoção física após liberar leitores, incluindo caches.
