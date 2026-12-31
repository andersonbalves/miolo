# Design

## Context

M1 · [m1-importar-documentos](../m1-importar-documentos/proposal.md).

Uma pergunta deve levar à mesma fonte pelo painel ou por um agente local, inclusive quando a geração de respostas estiver desligada.

## Goals / Non-Goals

Recuperar trechos verificáveis em uma biblioteca por termos, similaridade ou busca híbrida com o mesmo contrato em todos os canais.

Limites desta entrega — a busca entre bibliotecas, o reranking avançado e a geração de respostas.

## Decisions

O núcleo recebe listas ordenadas de `ChunkId` e pesos. RRF soma 1/(k + posição) por ocorrência, a partir de 1. Ausência soma zero e o ID desempata. Preservar uma lista única evita reordenar resultados sem motivo.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler biblioteca e credencial"] --> B["P · Resolver escopo e limite"]
    B --> C{"D · Leitura permitida?"}
    C -->|Não| F["F · reference_expired"]
    C -->|Sim| D["E · Buscar candidatos na geração fixada"]
    D -->|Falha| G["F · embedding_unavailable"]
    D -->|Sucesso| H["P · Fundir e citar trechos válidos"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/search/flows/evidence/flow.mmd`.

**Servidor e integrações** · Unificar POST /search e a ferramenta search. Em cada ramo aplicar escopo e revisões elegíveis antes do limite. Expor MCP Streamable HTTP e ponte STDIO com logs em stderr, sem outro processo abrir LanceDB. Propor list_libraries, describe_library, search e read_chunk.

**Experiência e contrato** · Separar pesquisa por título da busca no conteúdo. Entregar IDs de documento, revisão, geração, trecho, título, localização, avisos e indicação de corte. Permitir abrir contexto e copiar referência. MCP autentica por credencial independente e não publica operações de escrita.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `reference_expired` | Recusar a leitura sem expor conteúdo | `errors.reference_expired` |
| `embedding_unavailable` | Informar indisponibilidade ou degradação autorizada | `errors.embedding_unavailable` |

## Risks / Trade-offs

Risco crítico de vazamento por referência antiga. Fixar geração e revisão por consulta e revalidar a leitura antes de devolver conteúdo.

## Evidência por requisito

Comparar a ordem de IDs com dados determinísticos no painel, HTTP, cliente MCP e ponte STDIO. Exercitar perda do embedder e ausência de chave de geração.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-USE-03 | Consulta pelo agente | Referência vencida, Leitura limitada, Tentativa de escrita |
| REQ-SEARCH-01 | Consulta híbrida | Acervo sem candidatos, Falha de embedding |
