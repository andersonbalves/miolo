# Proposal

## Why

Uma queda entre a gravação dos trechos e a ativação de uma revisão pode expor um manual incompleto. A prova de extração e dos provedores precede a importação real e é tratada na change seguinte.

## What Changes

- Publicar uma revisão inteira e reconciliar a revisão publicada após reinício (REQ-BASE-03). A reconciliação de trabalhos órfãos fica com o registro de trabalhos da M1.
- Validar lotes de vetores e origem antes da ativação, por decisão pura e no armazenamento real.

Fora do escopo desta mudança ficam a prova de extração e dos provedores (REQ-BASE-04, na change m0-provar-extracao-e-provedores), a troca de gerações inteiras e o ajuste fino de desempenho.

## Capabilities

### New Capabilities

- `indexing/publication`: Garantir que somente revisões completas, consultáveis e rastreáveis sejam visíveis após uma publicação ou reinício.

### Modified Capabilities

Nenhuma.

## Impact

**M0** · Risco crítico de leituras parciais. Medir visibilidade com dados recém-inseridos e bloquear a progressão se a primitiva de publicação não puder ser demonstrada.

**Dependências** · [m0-configurar-execucao-local](../archive/2026-12-31-m0-configurar-execucao-local/proposal.md).

**Áreas** · BASE. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Gravar lotes determinísticos no LanceDB, validar cobertura e vetores por revisão, testar atualização do ponteiro e reconciliar a revisão publicada no reinício. Não remover dados usados por leitores.
