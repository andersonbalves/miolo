# Design

## Context

M2 · [m1-pesquisar-evidencias](../m1-pesquisar-evidencias/proposal.md).

A organização precisa acompanhar a leitura sem pagar novamente por embeddings. Classificações compartilhadas tornam filtros reutilizáveis entre bibliotecas.

## Goals / Non-Goals

Organizar documentos em pastas, categorias, tags e coleções e aplicar filtros tipados com identidades estáveis.

Limites desta entrega — a cópia automática de documentos entre bibliotecas e a busca federada.

## Decisions

Um `DocumentId` pertence a uma biblioteca, opcionalmente a uma pasta, categoria hierárquica e template. Associações manuais usam IDs. Coleções inteligentes armazenam predicados em vez de listas congeladas. Deduplicar por documento.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler catálogo e versões"] --> B["P · Validar valores e filtros"]
    B --> C{"D · Prévia ainda vigente?"}
    C -->|Não| F["F · invalid_metadata"]
    C -->|Sim| D["E · Aplicar alteração no catálogo"]
    D -->|Falha| G["F · stale_preview"]
    D -->|Sucesso| H["P · Atualizar participação e contagens"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/catalog/flows/organization/flow.mmd`.

**Servidor e integrações** · Resolver no catálogo apenas campos e operadores válidos. Propor texto, número, data, booleano, opção, lista de textos e conjunto. Prévia de lote contém versões esperadas e plano de migração. Publicar o conjunto validado sob controle do escritor.

**Experiência e contrato** · Tabela paginada com busca por título, ordenação, filtros e seleção múltipla. Compartilhar a descrição de biblioteca, campos e opções autorizadas com o MCP. Descartar prévia que chegue após nova edição.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `invalid_metadata` | Indicar campo e motivo | `errors.invalid_metadata` |
| `stale_preview` | Solicitar nova prévia sem aplicar alterações | `errors.stale_preview` |

## Risks / Trade-offs

Risco alto de mudanças silenciosas em filtros salvos. Conferir referências e exigir prévia de alterações de esquema. Confirmar em revisão o alcance global ou local dos vocabulários.

## Evidência por requisito

Comparar predicados com conjuntos de referência em testes de propriedade. Simular duas edições simultâneas e confirmar ausência de chamadas de embedding ao classificar.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-CAT-02 | Classificação atualizada | Rótulo alterado, Remoção de coleção |
| REQ-CAT-03 | Templates compartilhados | Migração incompatível, Prévia vencida |
| REQ-FILTER-01 | Ano e tags | Categoria ancestral, Coleção sem restrições, Valores vazios |
