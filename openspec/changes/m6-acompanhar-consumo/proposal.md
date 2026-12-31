# Proposal

## Why

Antes de reconstruir uma biblioteca, o usuário precisa conhecer o custo provável, o destino dos dados e o espaço disponível. Depois, precisa entender a diferença entre previsão e consumo.

## What Changes

- Estimar consumo e proteger o espaço livre (REQ-OPS-02).
- Contabilizar chamadas compartilhadas uma única vez (REQ-COST-01).

Fora do escopo desta mudança ficam a compra de créditos e a cobrança automática.

## Capabilities

### New Capabilities

- `operations/usage`: Apresentar estimativas, uso medido e alertas por operação, preservando o acervo quando o disco não comporta a escrita.

### Modified Capabilities

Nenhuma.

## Impact

**M6** · Risco alto de subestimar o custo quando falta preço ou o serviço só informa parte do uso. Mostrar as lacunas e manter separadas as origens das medidas.

**Dependências** · [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md) e [m5-comparar-estrategias](../m5-comparar-estrategias/proposal.md).

**Áreas** · OPS, COST. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Ler espaço livre, inventário, preços e medições nas bordas. Calcular previsão e alertas no núcleo. Persistir eventos de modo idempotente. Revalidar a disponibilidade na escrita, sinalizar falhas de alocação e descartar apenas temporários sem leitores.
