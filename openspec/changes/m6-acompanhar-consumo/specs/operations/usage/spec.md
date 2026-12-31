# Spec Delta

## Purpose

Apresentar estimativas, uso medido e alertas por operação, preservando o acervo quando o disco não comporta a escrita.

## ADDED Requirements

### Requirement: REQ-OPS-02 Estimar consumo e proteger o espaço livre

O Miolo SHALL exibir estimativas, uso reportado, alertas e ocupação do disco e preservar a geração ativa se faltar espaço.

#### Scenario: Confirmação de serviço pago

- **WHEN** o usuário prepara indexação, reindexação ou análise paga
- **THEN** a interface informa escopo, destino, reutilização e estimativa disponível
- **AND** o serviço só é acionado após confirmação explícita

#### Scenario: Preço ausente

- **WHEN** o preço do modelo não está configurado
- **THEN** a previsão monetária aparece como indisponível e a estimativa de tokens permanece visível quando disponível

#### Scenario: Alerta de consumo

- **WHEN** o uso reportado cruza o limiar configurado no período
- **THEN** o painel indica o alerta e distingue os tokens medidos dos estimados

#### Scenario: Sem espaço inicial

- **WHEN** a reconstrução exigiria mais espaço que o disponível
- **THEN** o trabalho não inicia e o painel explica o déficit e a distribuição do espaço

#### Scenario: Disco esgotado durante escrita

- **WHEN** a capacidade acaba após a verificação inicial
- **THEN** a geração ativa continua pesquisável e a falha é informada

### Requirement: REQ-COST-01 Contabilizar chamadas compartilhadas uma única vez

O Miolo SHALL distinguir tentativas reais, dados reutilizados e eventos repetidos ao consolidar consumo por período e origem.

#### Scenario: Consulta federada

- **WHEN** duas bibliotecas usam a mesma chamada vetorial
- **THEN** o relatório global soma o uso uma única vez e identifica o compartilhamento

#### Scenario: Entrega repetida

- **WHEN** o mesmo evento de consumo chega duas vezes
- **THEN** a segunda entrega não altera o total

#### Scenario: Nova tentativa faturável

- **WHEN** duas tentativas distintas da operação têm consumo reportado
- **THEN** o total inclui ambas e permite identificar cada tentativa
