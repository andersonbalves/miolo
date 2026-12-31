# Proposal

## Why

Ao perguntar sobre uma edição ausente, o usuário precisa identificar o que foi encontrado nos documentos e o que o modelo completou por conta própria.

## What Changes

- Distinguir resposta fundamentada e complemento (REQ-ASK-01).
- Escolher e revisar o contexto (REQ-ASK-02).

Fora do escopo desta mudança ficam histórico conversacional, memória de chat e gravação da resposta como documento.

## Capabilities

### New Capabilities

- `answers/grounding`: Gerar respostas pontuais com evidências selecionadas, referências verificáveis e lacunas explícitas na cobertura documental.

### Modified Capabilities

Nenhuma.

## Impact

**M5** · Risco crítico de atribuir ao acervo afirmações não sustentadas. Validar a identidade da citação e avaliar separadamente a fidelidade semântica com exemplos revisados.

**Dependências** · [m4-federar-buscas](../m4-federar-buscas/proposal.md).

**Áreas** · ASK. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Propor POST /answer com IDs de evidências e modo. Recarregar referências no servidor, impedir execução de instruções embutidas e chamadas a ferramentas pelo gerador. Sem gerador autorizado manter a busca disponível e explicar a restrição.
