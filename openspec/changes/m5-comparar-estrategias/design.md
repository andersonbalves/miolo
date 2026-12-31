# Design

## Context

M5 · [m4-federar-buscas](../m4-federar-buscas/proposal.md).

Comparar apenas distribuições de tamanho não revela se a busca melhora. O usuário precisa fazer a mesma pergunta em condições comparáveis sem substituir seu índice.

## Goals / Non-Goals

Comparar perfis de recuperação e estratégias de segmentação com a mesma amostra autorizada, sem afetar o acervo ativo.

Limites desta entrega — experimentos persistentes, otimização automática e comparação entre geradores.

## Decisions

Fixar `ExperimentSample` com IDs de revisão, pergunta, filtros, orçamento e condições. Perfis compatíveis usam a geração atual. Segmentações incompatíveis usam espaços temporários com identidade e expiração próprias. Essa separação evita promover uma candidata só para medir qualidade.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Fixar amostra de revisões"] --> B["P · Comparar assinaturas e estimar custo"]
    B --> C{"D · Amostra autorizada?"}
    C -->|Não| F["F · sample_expired"]
    C -->|Sim| D["E · Consultar ou construir índices isolados"]
    D -->|Falha| G["F · experiment_failed"]
    D -->|Sucesso| H["P · Apresentar diferenças e métricas"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/evaluation/flows/playground/flow.mmd`.

**Servidor e integrações** · Criar índices temporários no volume gerenciado e restringir a leitura ao experimento. Revalidar remoções e políticas. Agendar descarte após expiração, erro ou solicitação e conferir órfãos no reinício. A duração é parâmetro de operação a calibrar.

**Experiência e contrato** · Mostrar trechos alinhados à fonte, distribuição de tokens, cortes, posições por etapa, relevância, tempo e consumo. Aceitar marcações explícitas. Salvar só parâmetros de perfil autorizados. Diferenciar ausência de julgamento de relevância de pontuação zero.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `sample_expired` | Informar mudança de amostra e interromper comparação inválida | `errors.sample_expired` |
| `experiment_failed` | Limpar derivados sem promover o índice | `errors.experiment_failed` |

## Risks / Trade-offs

Risco alto de custos e de contaminação da produção. Reservar recursos em separado, exigir autorização por operação paga e excluir derivados temporários depois do uso.

## Evidência por requisito

Capturar a geração antes e depois do ensaio, simular expiração e exclusão durante execução e confrontar a ordenação obtida com referências sintéticas conhecidas.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-EXP-01 | Mesma geração | Dois cortes, Encerramento, Amostra modificada |
| REQ-EVAL-01 | Evidência perdida na recuperação | Sem referência esperada, Perfil salvo |
