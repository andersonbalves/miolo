# Design

## Context

M0 · [m0-configurar-execucao-local](../archive/2026-12-31-m0-configurar-execucao-local/proposal.md).

Uma queda entre a gravação dos trechos e a ativação de uma revisão pode expor um manual incompleto. A prova de extração e dos provedores (REQ-BASE-04) é tratada na change [m0-provar-extracao-e-provedores](../m0-provar-extracao-e-provedores/proposal.md), que precede a importação.

## Goals / Non-Goals

Garantir que somente revisões completas, consultáveis e rastreáveis sejam visíveis após uma publicação ou reinício.

Limites desta entrega — a troca de gerações inteiras e o ajuste fino de desempenho.

## Decisions

Modelar `StagedRevision` e `PublishedRevision`. Decidir a troca com versão esperada sob escritor único. A referência ativa determina visibilidade porque não há pressuposto de transação envolvendo todas as tabelas.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler lotes e revisão esperada"] --> B["P · Comparar cobertura e assinatura"]
    B --> C{"D · Ambos os ramos prontos?"}
    C -->|Não| F["F · revision_incomplete"]
    C -->|Sim| D["E · Ativar revisão sob exclusão mútua"]
    D -->|Falha| G["F · revision_conflict"]
    D -->|Sucesso| H["P · Identificar versão publicada"]
```

Destino do fluxo em Rust — `back/crates/application/src/indexing/flows/publication/flow.mmd`.

**Servidor e integrações** · Gravar lotes determinísticos no LanceDB, validar cobertura e vetores por revisão, testar atualização do ponteiro e reconciliar a revisão publicada no reinício. A reconciliação de trabalhos órfãos pertence ao registro de trabalhos da M1. Não remover dados usados por leitores.

**Experiência e contrato** · Nenhuma tela nova. A validação de lotes e origem é interna; a superfície de consulta chega com M1.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `revision_incomplete` | Reter candidata invisível | `errors.revision_incomplete` |
| `revision_conflict` | Reconciliar sem substituir versão mais recente | `errors.revision_conflict` |

## Risks / Trade-offs

Risco crítico de leituras parciais. Medir visibilidade com dados recém-inseridos e bloquear a progressão se a primitiva de publicação não puder ser demonstrada.

## Evidência por requisito

Injetar falhas antes e depois da troca em LanceDB descartável, com reinício simulado por reabertura do armazenamento.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-BASE-03 | Queda durante a preparação | Queda após a troca, Escrita atrasada |

O REQ-BASE-04 foi movido para [m0-provar-extracao-e-provedores](../m0-provar-extracao-e-provedores/proposal.md). Esta change mantém as validações de vetor e origem como invariantes internas da publicação, cobertas pelos testes `req_base_04_*`.
