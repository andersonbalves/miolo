# Design

## Context

M3 · [m3-preparar-conteudo](../m3-preparar-conteudo/proposal.md).

Escolher parâmetros para cada documento heterogêneo exige inspeção. O usuário quer avaliar sugestões antes de gastar com uma reindexação definitiva.

## Goals / Non-Goals

Analisar um documento a pedido e permitir revisar recomendações de processamento e metadados sem conceder poder de escrita ao agente.

Limites desta entrega — a otimização autônoma do índice e a escrita por agentes MCP.

## Decisions

Separar `SuggestedValue`, `DraftOverride` e `AppliedProfile`. O núcleo resolve herança e limites, identifica etapas invalidadas e impede trocar o espaço vetorial por documento. Isso permite reaplicar padrões sem perder a explicação do processamento anterior.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler amostra e política"] --> B["P · Determinar dados permitidos"]
    B --> C{"D · Usuário autorizou o destino?"}
    C -->|Não| F["F · analysis_denied"]
    C -->|Sim| D["E · Consultar modelo sem acesso de escrita"]
    D -->|Falha| G["F · invalid_advice"]
    D -->|Sucesso| H["P · Validar e mostrar diferenças"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/indexing/flows/advisor/flow.mmd`.

**Servidor e integrações** · Analisar estrutura e estatísticas do IR, esquema, campos e vocabulário disponíveis. Usar provedor de geração com saída estruturada e visão se suportada. Validar valores, IDs e política no servidor. O modelo não tem ferramentas de escrita.

**Experiência e contrato** · O painel compara valor atual, sugestão, justificativa e evidência disponível. A decisão edita o rascunho. A alteração efetiva de dados e a execução de inferência exigem confirmações correspondentes. Descartar respostas de outra revisão.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `analysis_denied` | Manter configuração manual | `errors.analysis_denied` |
| `invalid_advice` | Indicar sugestões rejeitadas e preservar rascunho | `errors.invalid_advice` |

## Risks / Trade-offs

Risco alto de envio excessivo e sugestão malformada. Limitar dados por política, validar a saída e invalidar prévias obsoletas.

## Evidência por requisito

Simular resposta com propriedades desconhecidas, campos protegidos e instrução maliciosa. Contar envios e verificar que a edição de rascunho não altera a versão consultável.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-IDX-02 | Revisão seletiva | Valores protegidos, Análise indisponível, Mudança de extração |
| REQ-ADVICE-01 | Envio por amostra | Mudança do perfil base, Análise antiga |
