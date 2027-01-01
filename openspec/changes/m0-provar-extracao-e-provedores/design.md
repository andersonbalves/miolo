# Design

## Context

M0 · [m0-validar-publicacao-e-recuperacao](../archive/2026-12-31-m0-validar-publicacao-e-recuperacao/proposal.md). Esta prova precede a importação real de M1.

## Goals / Non-Goals

Demonstrar extração, origem, elegibilidade e contratos de provedores antes de qualquer tela.

Limites desta entrega — painel, fila de trabalhos, reranking, geração e avaliação de qualidade em escala.

## Decisions

Extrair cada formato para uma representação com blocos e intervalos, sem paginação inventada. A consulta recebe filtros como predicado e aplica-os antes do top K em cada ramo. Os provedores ficam atrás de um contrato por capacidade (embedding textual, reranking), com servidores falsos nas verificações padrão.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler amostra sintética"] --> B["P · Extrair blocos e intervalos"]
    B --> C{"D · Origem associada?"}
    C -->|Não| F["F · origin_unavailable"]
    C -->|Sim| D["E · Gravar lote e consultar ramos"]
    D -->|Falha| G["F · provider_contract_failed"]
    D -->|Sucesso| H["P · Medir elegibilidade e registrar versões"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/retrieval/flows/proof/flow.mmd`.

**Servidor e integrações** · Extratores para os quatro formatos em crate de infraestrutura. Gemini e ONNX atrás de porta de embedding. Consulta lexical e vetorial no LanceDB com predicado aplicado antes do limite.

**Experiência e contrato** · Nenhuma tela. Saída em relatório de prova com versões, dimensão, memória e latência.

### Falhas observáveis

| Código | Resultado | Diagnóstico |
|---|---|---|
| `origin_unavailable` | Bloquear publicação sem inventar localizador | `origin_unavailable field=<campo>` |
| `provider_contract_failed` | Registrar a capacidade falha sem expor credenciais | `provider_contract_failed capability=<capacidade>` |

## Risks / Trade-offs

Risco alto de escolher uma biblioteca de extração que não cobre amostras reais. Testar amostras difíceis e fixar versões após o ensaio.

## Evidência por requisito

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-BASE-04 | Dados ainda sem otimização | Origem indisponível, Contrato de provedor com resposta incompleta |
