# Design

## Context

M5 · [m4-federar-buscas](../m4-federar-buscas/proposal.md).

Ao perguntar sobre uma edição ausente, o usuário precisa identificar o que foi encontrado nos documentos e o que o modelo completou por conta própria.

## Goals / Non-Goals

Gerar respostas pontuais com evidências selecionadas, referências verificáveis e lacunas explícitas na cobertura documental.

Limites desta entrega — histórico conversacional, memória de chat e gravação da resposta como documento.

## Decisions

Modelar `ContextSelection` e `CitationSet` como dados. Resolver autorização e orçamento antes da inferência. Validar cada referência contra o conjunto efetivamente enviado. Distinguir sustentação parcial, insuficiência e conteúdo complementar em vez de tratar resposta livre como citação.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler seleção e contexto"] --> B["P · Limitar fontes e conferir permissões"]
    B --> C{"D · Geração permitida?"}
    C -->|Não| F["F · context_forbidden"]
    C -->|Sim| D["E · Solicitar resposta com evidências"]
    D -->|Falha| G["F · invalid_citation"]
    D -->|Sucesso| H["P · Validar citações e distinguir lacunas"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/answers/flows/grounding/flow.mmd`.

**Servidor e integrações** · Propor POST /answer com IDs de evidências e modo. Recarregar referências no servidor, impedir execução de instruções embutidas e chamadas a ferramentas pelo gerador. Sem gerador autorizado manter a busca disponível e explicar a restrição.

**Experiência e contrato** · Permitir partir de Search ou pergunta independente. Mostrar fontes selecionadas, orçamento, modo e avisos. Exibir o complemento separado. Abrir trecho ou recurso no local da revisão quando ainda elegível.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `context_forbidden` | Preservar os resultados permitidos e informar o bloqueio | `errors.context_forbidden` |
| `invalid_citation` | Não apresentar referência inválida como verificada | `errors.invalid_citation` |

## Risks / Trade-offs

Risco crítico de atribuir ao acervo afirmações não sustentadas. Validar a identidade da citação e avaliar separadamente a fidelidade semântica com exemplos revisados.

## Evidência por requisito

Simular modelo com fonte inexistente e afirmação não sustentada. Interceptar o contexto enviado e avaliar pelo painel e contrato HTTP os dois modos de geração e três seleções.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-ASK-01 | Versão ausente | Conhecimento adicional, Citação inexistente, Cobertura parcial |
| REQ-ASK-02 | Seleção manual | Seleção híbrida, Acesso retirado, Abrir referência |
