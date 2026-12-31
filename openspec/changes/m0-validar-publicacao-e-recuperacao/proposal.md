# Proposal

## Why

Uma queda entre a gravação dos trechos e a ativação de uma revisão pode expor um manual incompleto. A prova técnica precisa preceder a importação real.

## What Changes

- Publicar uma revisão inteira (REQ-BASE-03).
- Validar evidências antes da ativação (REQ-BASE-04).

Fora do escopo desta mudança ficam a troca de gerações inteiras e o ajuste fino de desempenho.

## Capabilities

### New Capabilities

- `indexing/publication`: Garantir que somente revisões completas, consultáveis e rastreáveis sejam visíveis após uma publicação ou reinício.

### Modified Capabilities

Nenhuma.

## Impact

**M0** · Risco crítico de leituras parciais. Medir visibilidade com dados recém-inseridos e bloquear a progressão se a primitiva de publicação não puder ser demonstrada.

**Dependências** · [m0-configurar-execucao-local](../m0-configurar-execucao-local/proposal.md).

**Áreas** · BASE. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Gravar lotes determinísticos no LanceDB, validar cobertura por revisão, testar atualização do ponteiro e reconciliar trabalhos no reinício. Não remover dados usados por leitores. Exercitar os contratos de extração e inferência com amostras controladas.
