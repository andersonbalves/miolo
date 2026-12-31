# Spec Delta

## Purpose

Analisar um documento a pedido e permitir revisar recomendações de processamento e metadados sem conceder poder de escrita ao agente.

## ADDED Requirements

### Requirement: REQ-IDX-02 Revisar sugestões antes de indexar

O Miolo SHALL oferecer análise opcional na importação e na reindexação com aceitação, edição e recusa individual ou em lote de recomendações.

#### Scenario: Revisão seletiva

- **WHEN** o usuário aceita o template sugerido, corrige o ano e recusa a mudança de segmentação
- **THEN** a prévia reflete somente suas escolhas sem iniciar a indexação

#### Scenario: Valores protegidos

- **WHEN** a resposta tenta trocar o embedding da biblioteca ou criar uma categoria sem autorização
- **THEN** o primeiro ajuste é recusado e a criação exige confirmação específica

#### Scenario: Análise indisponível

- **WHEN** a resposta é inválida ou o provedor fica indisponível
- **THEN** o formulário permanece utilizável sem perda das escolhas

#### Scenario: Mudança de extração

- **WHEN** o usuário aceita habilitar OCR
- **THEN** a nova extração autorizada atualiza a prévia antes da confirmação definitiva

### Requirement: REQ-ADVICE-01 Escolher conteúdo e registrar a origem dos valores

O Miolo SHALL permitir análise integral, amostrada ou adaptativa por padrão e separar personalizações desejadas dos parâmetros aplicados por revisão.

#### Scenario: Envio por amostra

- **WHEN** o usuário revisa o plano de análise antes de autorizar
- **THEN** o painel indica o conteúdo selecionado, o modelo, o destino e o custo estimado quando disponível

#### Scenario: Mudança do perfil base

- **WHEN** um parâmetro herdado muda e outro tem personalização válida
- **THEN** o painel sinaliza somente as diferenças efetivas e conserva a informação do que foi herdado, manual, aceito ou corrigido

#### Scenario: Análise antiga

- **WHEN** uma recomendação retorna para uma revisão substituída
- **THEN** o novo rascunho não é alterado
