# publication Specification

## Purpose

Garantir que somente revisões completas, consultáveis e rastreáveis sejam visíveis após uma publicação ou reinício.

## Requirements

### Requirement: REQ-BASE-03 Publicar uma revisão inteira

O Miolo SHALL manter uma única revisão completa visível por documento mesmo após interrupção ou repetição.

#### Scenario: Queda durante a preparação

- **WHEN** o processo termina após gravar somente parte da substituição
- **THEN** após reiniciar a busca ainda encontra a versão anterior e nenhum trecho novo

#### Scenario: Queda após a troca

- **WHEN** a ativação termina antes da atualização final do trabalho
- **THEN** o reinício reconhece a nova versão uma única vez sem duplicar evidências

#### Scenario: Escrita atrasada

- **WHEN** outra operação altera a versão esperada antes da troca
- **THEN** a candidata obsoleta não substitui os dados atuais
