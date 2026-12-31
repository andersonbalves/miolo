# Design

## Context

M0 · [m0-configurar-execucao-local](../m0-configurar-execucao-local/proposal.md).

Uma queda entre a gravação dos trechos e a ativação de uma revisão pode expor um manual incompleto. A prova técnica precisa preceder a importação real.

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

Destino previsto do fluxo em Rust — `back/crates/application/src/indexing/flows/publication/flow.mmd`.

**Servidor e integrações** · Gravar lotes determinísticos no LanceDB, validar cobertura por revisão, testar atualização do ponteiro e reconciliar trabalhos no reinício. Não remover dados usados por leitores. Exercitar os contratos de extração e inferência com amostras controladas.

**Experiência e contrato** · Registrar versão do extrator, modelo, dimensão, memória e latência na prova. As consultas da prova devolvem IDs e localizadores. Nenhuma tela nova é necessária.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `revision_incomplete` | Reter candidata invisível | `errors.revision_incomplete` |
| `revision_conflict` | Reconciliar sem substituir versão mais recente | `errors.revision_conflict` |

## Risks / Trade-offs

Risco crítico de leituras parciais. Medir visibilidade com dados recém-inseridos e bloquear a progressão se a primitiva de publicação não puder ser demonstrada.

## Evidência por requisito

Injetar falhas antes e depois da troca em LanceDB descartável. Comparar busca exata com itens recém-gravados. Usar Gemini simulado e ensaio real separado sob autorização, além de ONNX local.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-BASE-03 | Queda durante a preparação | Queda após a troca, Escrita atrasada |
| REQ-BASE-04 | Dados ainda sem otimização | Vetor incompatível, Origem indisponível |
