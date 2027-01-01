# Proposal

## Why

Uma interface compatível com chat pode não oferecer visão ou embeddings. Uma biblioteca local também pode proibir destinos disponíveis para outras bibliotecas.

## What Changes

- Respeitar políticas por cliente, biblioteca e operação (REQ-RET-02).
- Trocar modelos compatíveis e tratar falhas (REQ-RET-03).
- Salvar preferências sem alterar conexões (REQ-MODEL-01).
- Expor o perfil efetivo e a origem de cada valor no painel e no HTTP (REQ-MODEL-01).

Fora do escopo desta mudança ficam cadastro de endpoints e chaves no painel, escrita MCP e troca dinâmica do espaço vetorial de produção.

## Capabilities

### New Capabilities

- `inference/model-access`: Resolver modelos intercambiáveis por capacidade, perfil e operação, respeitando os limites administrativos, a privacidade da biblioteca e as permissões do cliente.

### Modified Capabilities

Nenhuma.

## Impact

**M4** · Risco crítico de envio indevido por fallback. Revalidar destino, operação e identidade antes de cada efeito e na entrega. Não confiar em capacidades inferidas a partir do nome comercial.

**Dependências** · [m3-assistir-indexacao](../m3-assistir-indexacao/proposal.md) e [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md).

**Áreas** · RET, MODEL. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Implementar adaptadores Gemini, ONNX para embedding e reranking e protocolo compatível com OpenAI. Testar texto, saída estruturada, visão, vetorização e reordenação separadamente. Limitar repetições transitórias com espera informada pelo provedor. Não repetir lotes confirmados.
