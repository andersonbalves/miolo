# Design

## Context

M3 · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md) e [m3-preparar-conteudo](../m3-preparar-conteudo/proposal.md).

Trocar o modelo de uma biblioteca pode invalidar todos os vetores mesmo com a mesma dimensão. O usuário deve manter uma busca confiável durante a migração.

## Goals / Non-Goals

Reconstruir índices por biblioteca com uma geração ativa, preparação isolada, validação de cobertura e reversão segura.

Limites desta entrega — múltiplos espaços vetoriais simultâneos em produção na mesma biblioteca.

## Decisions

Calcular `IndexImpact` por assinatura de modelo, revisão, dimensão, normalização, tokenizer, instruções e identidade do espaço. Versionar extração e cortes separadamente. Endpoint novo exige evidência de equivalência ou reconstrução. Reutilizar derivados reduz custo frente à reconstrução indiscriminada.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler assinaturas e revisões"] --> B["P · Planejar reutilização"]
    B --> C{"D · Candidata completa e autorizada?"}
    C -->|Não| F["F · generation_incompatible"]
    C -->|Sim| D["E · Trocar ponteiro sob escritor único"]
    D -->|Falha| G["F · generation_failed"]
    D -->|Sucesso| H["P · Informar geração ativa"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/indexing/flows/generations/flow.mmd`.

**Servidor e integrações** · O escritor prepara a candidata separadamente, enfileira mudanças de conteúdo, prioriza remoções e aceita edições puramente cadastrais. Fixar geração por consulta. Promover após validação e liberar dados após os leitores. Conservar a anterior apenas pelo período configurado.

**Experiência e contrato** · Exibir impacto por etapa, espaço extra, estimativa financeira, estado e progresso. Oferecer cancelamento, ativação e rollback condicionado. Se o modelo anterior não estiver mais permitido, sinalizar busca vetorial suspensa e respeitar a política de fallback.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `generation_incompatible` | Bloquear promoção ou reversão incompatível | `errors.generation_incompatible` |
| `generation_failed` | Conservar o ponteiro anterior e permitir nova tentativa | `errors.generation_failed` |

## Risks / Trade-offs

Risco crítico de promoção parcial e reaparecimento de excluídos. Conferir cobertura, permissões e revisões imediatamente antes de trocar a referência ativa.

## Evidência por requisito

Testar falhas antes e depois da troca, leitores concorrentes, credencial rotacionada e exclusão durante reconstrução. Verificar por propriedade que toda evidência retornada pertence ao conjunto elegível.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-IDX-04 | Mesma dimensão e outro modelo | Migração em andamento, Candidata inválida, Configuração compatível |
| REQ-IDX-05 | Capítulo corrigido | Exclusão prioritária, Escrita concorrente |
