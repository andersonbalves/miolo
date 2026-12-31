# Proposal

## Why

Comparar apenas distribuições de tamanho não revela se a busca melhora. O usuário precisa fazer a mesma pergunta em condições comparáveis sem substituir seu índice.

## What Changes

- Comparar perfis e segmentações sem promover índices (REQ-EXP-01).
- Interpretar os resultados da comparação (REQ-EVAL-01).

Fora do escopo desta mudança ficam experimentos persistentes, otimização automática e comparação entre geradores.

## Capabilities

### New Capabilities

- `evaluation/playground`: Comparar perfis de recuperação e estratégias de segmentação com a mesma amostra autorizada, sem afetar o acervo ativo.

### Modified Capabilities

Nenhuma.

## Impact

**M5** · Risco alto de custos e de contaminação da produção. Reservar recursos em separado, exigir autorização por operação paga e excluir derivados temporários depois do uso.

**Dependências** · [m4-federar-buscas](../m4-federar-buscas/proposal.md).

**Áreas** · EXP, EVAL. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Criar índices temporários no volume gerenciado e restringir a leitura ao experimento. Revalidar remoções e políticas. Agendar descarte após expiração, erro ou solicitação e conferir órfãos no reinício. A duração é parâmetro de operação a calibrar.
