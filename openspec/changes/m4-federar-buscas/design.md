# Design

## Context

M4 · [m2-organizar-acervo](../m2-organizar-acervo/proposal.md) e [m4-resolver-modelos-e-permissoes](../m4-resolver-modelos-e-permissoes/proposal.md).

Pesquisar várias bibliotecas pode misturar modelos incompatíveis ou excluir um resultado raro quando os filtros são aplicados tarde demais.

## Goals / Non-Goals

Consultar múltiplos documentos, coleções e bibliotecas com filtros prévios, ordenação explicável e expansão de contexto controlada.

Limites desta entrega — Query Decomposition, HyDE e fusão por soma de scores normalizados.

## Decisions

Expandir `SearchScope` em conjuntos de revisões por biblioteca. Usar IDs de campo compartilhados em vez do nome exibido. Fundir por posição com contribuição peso/(k + posição) para evitar comparação direta de distâncias de espaços diferentes. Desempatar por ID e conservar a ordem anterior nos empates do reranker.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler escopos autorizados"] --> B["P · Expandir associações e predicados"]
    B --> C{"D · Há revisões elegíveis?"}
    C -->|Não| F["F · no_candidates"]
    C -->|Sim| D["E · Recuperar por geração e reordenar"]
    D -->|Falha| G["F · branch_unavailable"]
    D -->|Sucesso| H["P · Diversificar e expandir contexto"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/search/flows/federation/flow.mmd`.

**Servidor e integrações** · Resolver permissões e escopo antes de reformular. Despachar BM25 e vetores por geração, compartilhando o embedding da pergunta só sob assinatura e política compatíveis. Em listas grandes, comparar filtros materializados com lotes e mesclagem global por ramo antes da fusão.

**Experiência e contrato** · Painel e MCP recebem escopos explícitos, orçamento, perfil e filtros tipados. Diagnóstico mostra ramos, candidatos, posições, tempos, cortes e avisos por escopo autorizado. Não apresentar score de ranking como probabilidade.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `no_candidates` | Devolver lista vazia sem inferência | `errors.no_candidates` |
| `branch_unavailable` | Sinalizar ramo indisponível sem fallback oculto | `errors.branch_unavailable` |

## Risks / Trade-offs

Risco alto de resultados omitidos ou indevidos. Comparar com busca exata sob filtros seletivos e definir a composição de seletores mistos em revisão antes de expor combinações ambíguas.

## Evidência por requisito

Comparar resultados com referência exata em filtros raros, coleções sobrepostas e consultas multilíngues. Usar propriedades de estabilidade, unicidade, limites e isolamento por revisão.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-RET-01 | Filtro raro | Mesmo nome de campo, Apenas termos, Escopo vazio |
| REQ-RET-05 | Busca mista | Reordenação incompatível |
| REQ-RET-06 | Saída defeituosa | — |
| REQ-RET-04 | Perfil padrão | Pergunta multilíngue, Diversidade, Contexto expandido, Trecho isolado |
