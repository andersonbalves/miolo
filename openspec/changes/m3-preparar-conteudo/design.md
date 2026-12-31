# Design

## Context

M3 · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md).

Um manual mistura texto, tabelas, exemplos e diagramas. O usuário precisa conferir onde o conteúdo foi dividido e distinguir o original das inferências feitas sobre ele.

## Goals / Non-Goals

Preparar trechos e recursos visuais rastreáveis com estratégias de segmentação configuráveis e contexto hierárquico.

Limites desta entrega — o laboratório comparativo e o leitor universal.

## Decisions

Usar `BlockRange`, `ParentId` e `AssetOccurrence`. Segmentação estrutural recorre à divisão recursiva quando necessário. A segmentação semântica recebe as similaridades já obtidas pelo adaptador. A relação pai-filho é independente da estratégia de corte.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler estrutura e recursos"] --> B["P · Planejar cortes e enriquecimento"]
    B --> C{"D · Perfil e orçamento de entrada válidos?"}
    C -->|Não| F["F · invalid_chunk_limits"]
    C -->|Sim| D["E · Extrair e enriquecer sob autorização"]
    D -->|Falha| G["F · asset_processing_failed"]
    D -->|Sucesso| H["P · Associar trechos e proveniência"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/indexing/flows/content_preparation/flow.mmd`.

**Servidor e integrações** · Ler Document IR, executar tokenizer, OCR local, visão e embedding multimodal conforme capacidade e política. Reusar derivados de imagem por hash e transformação compatível sem perder ocorrência. Vincular descrições e OCR à revisão e ao recurso original.

**Experiência e contrato** · Exibir prévia sincronizada com blocos, limites, sobreposição, contagem, recursos ignorados, fragmentação e custo disponível. Obter aprovação antes de qualquer processamento pago, inclusive para a segmentação semântica.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `invalid_chunk_limits` | Exibir limites e impedir execução | `errors.invalid_chunk_limits` |
| `asset_processing_failed` | Marcar recurso afetado sem atribuir texto inexistente | `errors.asset_processing_failed` |

## Risks / Trade-offs

Risco alto de truncamento e de atribuir à fonte texto inventado pelo modelo. Reservar tokens especiais, mostrar cortes e rotular derivados.

## Evidência por requisito

Gerar sequências de blocos curtos e longos para testar limites e intervalos. Usar um código de erro em imagem, uma figura repetida e um diagrama com descrição simulada.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-IDX-01 | Comparação de limites | Estrutura preservada, Configuração impossível, Unidade grande |
| REQ-IDX-03 | Código em captura de tela | Diagrama explicado, Recurso repetido, Processamento restrito |
