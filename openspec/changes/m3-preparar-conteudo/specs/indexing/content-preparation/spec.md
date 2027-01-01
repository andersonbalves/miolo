# Spec Delta

## Purpose

Preparar trechos e recursos visuais rastreáveis com estratégias de segmentação configuráveis e contexto hierárquico.

## ADDED Requirements

### Requirement: REQ-IDX-01 Inspecionar estratégias de segmentação

O Miolo SHALL oferecer janelas fixas, divisão recursiva, estrutural e semântica com prévia e vínculos entre unidades menores e contexto pai.

#### Scenario: Comparação de limites

- **WHEN** o usuário seleciona qualquer estratégia sobre texto, tabela e código
- **THEN** vê tokens, sobreposições e limites válidos, com referências de cada trecho aos blocos originais

#### Scenario: Estrutura preservada

- **WHEN** uma tabela ou um bloco de código cabe no limite estrutural
- **THEN** o elemento é mantido inteiro e vinculado à sua seção

#### Scenario: Configuração impossível

- **WHEN** a sobreposição é negativa ou igual ou superior ao tamanho da janela
- **THEN** o processamento é recusado antes de consumir o modelo

#### Scenario: Unidade grande

- **WHEN** um bloco excede a entrada disponível após reservar instruções
- **THEN** o trecho é subdividido ou a limitação é indicada sem corte silencioso

### Requirement: REQ-IDX-03 Pesquisar imagens preservando sua procedência

O Miolo SHALL preservar recursos originais e permitir indexar contexto textual, OCR, descrição por visão e representação multimodal quando autorizados.

#### Scenario: Código em captura de tela

- **WHEN** o usuário busca um código presente apenas em uma captura com OCR habilitado
- **THEN** o resultado remete à captura correta e identifica o texto reconhecido

#### Scenario: Diagrama explicado

- **WHEN** uma pergunta recupera um diagrama cuja descrição foi gerada
- **THEN** a descrição está identificada como derivada e a figura original pode ser aberta

#### Scenario: Recurso repetido

- **WHEN** a mesma imagem aparece em dois capítulos
- **THEN** as duas ocorrências conservam seu contexto mesmo com reaproveitamento dos derivados

#### Scenario: Processamento restrito

- **WHEN** a política não permite visão externa
- **THEN** a imagem permanece preservada sem envio e as referências textuais locais continuam utilizáveis

#### Scenario: Leitura do recurso pelo MCP

- **WHEN** um cliente pede o recurso de uma captura citada por uma evidência
- **THEN** o conteúdo devolvido pertence à revisão correta e não expõe caminho absoluto
