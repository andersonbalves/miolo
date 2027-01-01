# Proposal

## Why

Escolher parâmetros para cada documento heterogêneo exige inspeção. O usuário quer avaliar sugestões antes de gastar com uma reindexação definitiva.

## What Changes

- Revisar sugestões antes de indexar (REQ-IDX-02).
- Escolher conteúdo e registrar a origem dos valores (REQ-ADVICE-01).

Fora do escopo desta mudança ficam a otimização autônoma do índice e a escrita por agentes MCP.

## Capabilities

### New Capabilities

- `indexing/advisor`: Analisar um documento a pedido e permitir revisar recomendações de processamento e metadados sem conceder poder de escrita ao agente.

### Modified Capabilities

Nenhuma.

## Impact

**M3** · Risco alto de envio excessivo e sugestão malformada. Limitar dados por política, validar a saída e invalidar prévias obsoletas.

**Dependências** · [m3-preparar-conteudo](../m3-preparar-conteudo/proposal.md).

**Áreas** · IDX, ADVICE. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Analisar estrutura e estatísticas do IR, esquema, campos e vocabulário disponíveis. Usar provedor de geração com saída estruturada e visão se suportada. Validar valores, IDs e política no servidor. O modelo não tem ferramentas de escrita. Esta mudança cria o adaptador de geração com saída estruturada usado pelo Advisor; a troca entre modelos e o protocolo compatível ficam para M4.
