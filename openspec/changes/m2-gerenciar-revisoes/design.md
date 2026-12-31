# Design

## Context

M2 · [m2-importar-pacotes](../m2-importar-pacotes/proposal.md) e [m2-organizar-acervo](../m2-organizar-acervo/proposal.md).

Uma atualização lenta ou interrompida não pode retirar o manual que o usuário ainda consulta. Uma exclusão precisa prevalecer sobre trabalhos antigos.

## Goals / Non-Goals

Acompanhar e repetir tarefas sem duplicação, substituir um documento e recuperar revisões preservando a identidade e os metadados.

Limites desta entrega — a restauração de uma instalação completa e a troca do espaço vetorial.

## Decisions

Distinguir `JobState` de `ActiveRevision`. Retomar por checkpoints confirmados e tratar repetição pela identidade da operação. Restaurar cria nova revisão para preservar a sequência histórica. A precedência entre idade e quantidade na retenção fica para revisão antes da limpeza automática.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Carregar trabalho e revisão"] --> B["P · Resolver retomada ou restauração"]
    B --> C{"D · Documento ainda elegível?"}
    C -->|Não| F["F · document_removed"]
    C -->|Sim| D["E · Publicar sob versão esperada"]
    D -->|Falha| G["F · replacement_failed"]
    D -->|Sucesso| H["P · Separar progresso de visibilidade"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/catalog/flows/revisions/flow.mmd`.

**Servidor e integrações** · Fila persistente por arquivo com progresso, cancelamento cooperativo e repetição isolada. Substituição passa pela publicação do M0. Exclusão invalida imediatamente a referência e agenda remoção física após liberar leitores, incluindo caches.

**Experiência e contrato** · Detalhes mostram revisão ativa, etapa, erros, última indexação válida e histórico. Exibir quantidades antes da remoção, distinguir limpeza pendente e acervo invisível. Referências expiradas deixam de permitir leitura pelo MCP.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `document_removed` | Invalidar trabalho conflitante | `errors.document_removed` |
| `replacement_failed` | Manter revisão ativa e oferecer repetição | `errors.replacement_failed` |

## Risks / Trade-offs

Risco crítico de perda ou reaparecimento de conteúdo. Revalidar a revisão esperada e as exclusões ao publicar e ao responder.

## Evidência por requisito

Injetar falhas em transferência, lotes e troca de referência. Repetir o cenário dos manuais de 2023 e 2026 pelo painel e pelo cliente MCP com autorização equivalente.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-CAT-04 | Lote interrompido | Navegador fechado, Substituição falha, Restauração |
| REQ-CAT-05 | Exclusão durante processamento | Limpeza adiada, Limite de histórico, Referência vencida |
| REQ-CAT-06 | Dois manuais | Atualização publicada |
| REQ-CAT-07 | Reindexação paga | — |
