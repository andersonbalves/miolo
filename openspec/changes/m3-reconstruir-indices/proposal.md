# Proposal

## Why

Trocar o modelo de uma biblioteca pode invalidar todos os vetores mesmo com a mesma dimensão. O usuário deve manter uma busca confiável durante a migração.

## What Changes

- Ativar apenas uma geração validada (REQ-IDX-04).
- Reutilizar derivados compatíveis e respeitar exclusões (REQ-IDX-05).

Fora do escopo desta mudança ficam múltiplos espaços vetoriais simultâneos em produção na mesma biblioteca.

## Capabilities

### New Capabilities

- `indexing/generations`: Reconstruir índices por biblioteca com uma geração ativa, preparação isolada, validação de cobertura e reversão segura.

### Modified Capabilities

Nenhuma.

## Impact

**M3** · Risco crítico de promoção parcial e reaparecimento de excluídos. Conferir cobertura, permissões e revisões imediatamente antes de trocar a referência ativa.

**Dependências** · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md) e [m3-preparar-conteudo](../m3-preparar-conteudo/proposal.md).

**Áreas** · IDX. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

O escritor prepara a candidata separadamente, enfileira mudanças de conteúdo, prioriza remoções e aceita edições puramente cadastrais. Fixar geração por consulta. Promover após validação e liberar dados após os leitores. Conservar a anterior apenas pelo período configurado.
