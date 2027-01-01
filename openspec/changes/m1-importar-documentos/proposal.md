# Proposal

## Why

O primeiro uso deve levar de uma biblioteca vazia a um trecho pesquisável, explicando o que sairá da máquina antes da primeira chamada paga.

## What Changes

- Importar e inspecionar documentos (REQ-USE-02).
- Autorizar inferência externa antes do envio (REQ-USE-05).
- Conservar a origem de cada trecho (REQ-ING-01).
- Acompanhar o progresso ao trocar de idioma sem reiniciar o trabalho (REQ-USE-06).

Fora do escopo desta mudança ficam a seleção recursiva de pastas, o Advisor e perfis experimentais.

## Capabilities

### New Capabilities

- `ingestion/document-import`: Receber documentos individuais, preservar sua origem e acompanhar a indexação sem publicar conteúdo incompleto.

### Modified Capabilities

Nenhuma.

## Impact

**M1** · Risco crítico de saída indevida e duplicação de custo. Vincular a autorização ao destino e ao conteúdo e conferir novamente antes de enviar.

**Dependências** · [m0-validar-publicacao-e-recuperacao](../archive/2026-12-31-m0-validar-publicacao-e-recuperacao/proposal.md), [m0-provar-extracao-e-provedores](../m0-provar-extracao-e-provedores/proposal.md) e [m1-proteger-acesso-local](../m1-proteger-acesso-local/proposal.md).

**Áreas** · USE, ING. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Receber multipart, atribuir ID de trabalho, gravar cópia privada e hash por biblioteca. Persistir progresso e IDs determinísticos, usar Gemini via Google AI Studio por padrão autorizado, validar lotes e entregar a revisão ao fluxo de publicação. Guardar a assinatura do espaço vetorial.
