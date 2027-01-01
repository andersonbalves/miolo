# Spec Delta

## Purpose

Receber documentos individuais, preservar sua origem e acompanhar a indexação sem publicar conteúdo incompleto.

## ADDED Requirements

### Requirement: REQ-USE-02 Importar e inspecionar documentos

O Miolo SHALL permitir criar uma biblioteca, importar PDF, DOCX, Markdown e TXT individualmente ou em lote e acompanhar o estado de cada arquivo.

#### Scenario: Primeiro documento

- **WHEN** o usuário cria a biblioteca e confirma um arquivo válido
- **THEN** o trabalho informa progresso e, após publicação, permite conferir o trecho no arquivo de origem

#### Scenario: Documento sem texto

- **WHEN** o lote contém um arquivo escaneado sem texto recuperável e um TXT válido
- **THEN** o primeiro indica necessidade de OCR e o segundo permanece processável

#### Scenario: Repetição

- **WHEN** o mesmo conteúdo ativo volta com outro nome na mesma biblioteca
- **THEN** o painel oferece abrir o existente sem duplicar trechos ou repetir embeddings válidos

#### Scenario: Homônimo

- **WHEN** o nome coincide mas o conteúdo mudou
- **THEN** o sistema cria um documento novo e não substitui o existente

### Requirement: REQ-USE-05 Autorizar inferência externa antes do envio

O Miolo SHALL informar destino, conteúdo envolvido e estimativa disponível, exigindo autorização antes de transmitir dados ou iniciar processamento pago.

#### Scenario: Recusa inicial

- **WHEN** o usuário rejeita o envio ao provedor indicado
- **THEN** nenhum conteúdo é transmitido e o destino pode ser revisto

#### Scenario: Perfil alterado

- **WHEN** o destino muda entre a confirmação e a execução
- **THEN** o envio é suspenso até nova avaliação e autorização

#### Scenario: Execução autorizada

- **WHEN** o titular confirma um destino permitido
- **THEN** somente o conteúdo necessário à operação aprovada pode ser enviado

### Requirement: REQ-ING-01 Conservar a origem de cada trecho

O Miolo SHALL manter a estrutura disponível e a correspondência dos trechos com seus blocos e intervalos na revisão de origem.

#### Scenario: Trecho entre blocos

- **WHEN** um resultado usa texto de dois parágrafos consecutivos
- **THEN** é possível localizar os dois intervalos na revisão original

#### Scenario: Sem página confiável

- **WHEN** um DOCX não fornece paginação estável
- **THEN** a referência usa seção ou parágrafo disponível sem inventar número de página

### Requirement: REQ-USE-06 Acompanhar o progresso ao trocar de idioma

O Miolo SHALL manter o progresso de um trabalho de importação independente do idioma da interface.

#### Scenario: Importação em andamento

- **WHEN** o idioma é alterado enquanto um documento é processado
- **THEN** o progresso muda de idioma sem reiniciar o trabalho nem alterar o conteúdo
