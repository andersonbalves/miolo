# Spec Delta

## Purpose

Garantir que somente revisões completas, consultáveis e rastreáveis sejam visíveis após uma publicação ou reinício.

## ADDED Requirements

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

### Requirement: REQ-BASE-04 Validar evidências antes da ativação

O Miolo SHALL exigir que cada ramo habilitado consiga recuperar o conteúdo elegível da revisão com origem verificável e representação compatível.

#### Scenario: Dados ainda sem otimização

- **WHEN** um PDF, um DOCX, um Markdown e um TXT válidos contêm termos conhecidos e o filtro seleciona apenas um deles
- **THEN** cada ramo recupera o trecho correto mesmo antes da otimização do índice

#### Scenario: Vetor incompatível

- **WHEN** um lote vem incompleto, fora de ordem, com dimensão incorreta ou valor não finito
- **THEN** a revisão permanece invisível e o trabalho informa a falha

#### Scenario: Origem indisponível

- **WHEN** a extração não consegue associar os trechos à fonte
- **THEN** a publicação é bloqueada sem inventar página ou seção
