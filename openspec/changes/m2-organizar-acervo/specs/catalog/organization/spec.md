# Spec Delta

## Purpose

Organizar documentos em pastas, categorias, tags e coleções e aplicar filtros tipados com identidades estáveis.

## ADDED Requirements

### Requirement: REQ-CAT-02 Organizar sem duplicar o acervo

O Miolo SHALL permitir até uma categoria principal, várias tags e participação em múltiplas coleções manuais ou inteligentes da biblioteca sem reindexar o conteúdo.

#### Scenario: Classificação atualizada

- **WHEN** a categoria de um documento passa a atender ao filtro salvo
- **THEN** ele aparece na coleção inteligente sem novo embedding

#### Scenario: Rótulo alterado

- **WHEN** uma opção usada por um filtro muda de nome
- **THEN** a mesma opção permanece selecionada

#### Scenario: Remoção de coleção

- **WHEN** o usuário exclui uma coleção manual ou move um arquivo entre pastas
- **THEN** o documento conserva identidade, conteúdo e demais associações

#### Scenario: Edição de metadados de documento existente

- **WHEN** o mesmo conteúdo ativo volta com outro nome na biblioteca
- **THEN** o painel permite editar os metadados do documento existente sem duplicar trechos ou repetir embeddings

### Requirement: REQ-CAT-03 Aplicar templates e alterações em lote

O Miolo SHALL permitir até um template por documento, com campos de sistema protegidos, campos comuns editáveis e campos do template validados antes da gravação.

#### Scenario: Templates compartilhados

- **WHEN** o mesmo template global é habilitado em duas bibliotecas
- **THEN** os campos compartilhados têm os mesmos IDs e templates locais continuam restritos à origem

#### Scenario: Migração incompatível

- **WHEN** uma troca de tipo invalida valores ou remove uma opção em uso
- **THEN** a operação exige remapeamento ou limpeza explícita antes de concluir

#### Scenario: Prévia vencida

- **WHEN** o conteúdo do lote muda entre prévia e confirmação
- **THEN** a alteração obsoleta é recusada sem atualizar parcialmente os itens

### Requirement: REQ-FILTER-01 Combinar filtros tipados

O Miolo SHALL aplicar conjunção entre campos e disjunção em listas por padrão, com intervalos inclusivos, teste de ausência e escolha entre qualquer ou todas as tags.

#### Scenario: Ano e tags

- **WHEN** o usuário exige o ano de 2026 e todas as tags selecionadas
- **THEN** um documento sem ano ou sem uma das tags fica fora dos resultados

#### Scenario: Categoria ancestral

- **WHEN** a seleção inclui descendentes da categoria principal
- **THEN** documentos das subcategorias também são elegíveis

#### Scenario: Coleção sem restrições

- **WHEN** a lista de filtros está vazia
- **THEN** todos os documentos autorizados do escopo são elegíveis

#### Scenario: Valores vazios

- **WHEN** um operador de inclusão recebe uma lista de valores vazia
- **THEN** o filtro é rejeitado e a busca não é ampliada
