# Design

## Context

M6 · [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md) e [m5-comparar-estrategias](../m5-comparar-estrategias/proposal.md).

Antes de reconstruir uma biblioteca, o usuário precisa conhecer o custo provável, o destino dos dados e o espaço disponível. Depois, precisa entender a diferença entre previsão e consumo.

## Goals / Non-Goals

Apresentar estimativas, uso medido e alertas por operação, preservando o acervo quando o disco não comporta a escrita.

Limites desta entrega — a compra de créditos e a cobrança automática.

## Decisions

Manter o registro de cada tentativa por identificador de chamada e relacionar seus beneficiários separadamente. Somar por chamada evita duplicação na federação. Conservar moeda, versão do preço e fonte de contagem para que uma mudança de preço não reescreva o histórico.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler inventário e preços"] --> B["P · Estimar custo e espaço"]
    B --> C{"D · Há autorização e espaço?"}
    C -->|Não| F["F · usage_blocked"]
    C -->|Sim| D["E · Registrar execução e uso"]
    D -->|Falha| G["F · storage_exhausted"]
    D -->|Sucesso| H["P · Conciliar consumo e alertas"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/operations/flows/usage/flow.mmd`.

**Servidor e integrações** · Ler espaço livre, inventário, preços e medições nas bordas. Calcular previsão e alertas no núcleo. Persistir eventos de modo idempotente. Revalidar a disponibilidade na escrita, sinalizar falhas de alocação e descartar apenas temporários sem leitores.

**Experiência e contrato** · Mostrar o escopo e a previsão antes da confirmação. Permitir filtros por período, provedor, modelo, finalidade e, quando conhecidos, biblioteca e documento. Exibir reuso e decompor o disco por fontes, recursos, IR, vetores, índices, gerações anteriores e temporários.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `usage_blocked` | Exibir a condição pendente antes de iniciar | `errors.usage_blocked` |
| `storage_exhausted` | Interromper a escrita e manter a geração ativa | `errors.storage_exhausted` |

## Risks / Trade-offs

Risco alto de subestimar o custo quando falta preço ou o serviço só informa parte do uso. Mostrar as lacunas e manter separadas as origens das medidas.

## Evidência por requisito

Usar disco simulado e eventos repetidos de um provedor falso. Comparar o relatório global com os IDs únicos de chamada e testar os limites do alerta.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-OPS-02 | Confirmação de serviço pago | Preço ausente, Alerta de consumo, Sem espaço inicial, Disco esgotado durante escrita |
| REQ-COST-01 | Consulta federada | Entrega repetida, Nova tentativa faturável |
