# Spec Delta

## Purpose

Gerar respostas pontuais com evidências selecionadas, referências verificáveis e lacunas explícitas na cobertura documental.

## ADDED Requirements

### Requirement: REQ-ASK-01 Distinguir resposta fundamentada e complemento

O Miolo SHALL usar grounded por padrão, admitir resposta parcial com lacunas e, em augmented, separar conhecimento do modelo das afirmações atribuídas ao acervo.

#### Scenario: Versão ausente

- **WHEN** a pergunta trata de 2026 e as fontes cobrem apenas até 2024
- **THEN** o modo padrão informa a lacuna sem inventar o conteúdo de 2026

#### Scenario: Conhecimento adicional

- **WHEN** a mesma pergunta é feita em augmented
- **THEN** o complemento é rotulado separadamente e não recebe referências documentais indevidas

#### Scenario: Citação inexistente

- **WHEN** o modelo atribui uma afirmação a uma evidência que não recebeu
- **THEN** a referência é rejeitada e não aparece como fonte confirmada

#### Scenario: Cobertura parcial

- **WHEN** somente parte da pergunta é sustentada
- **THEN** a parte documentada pode ser respondida com citações e o restante aparece como lacuna

### Requirement: REQ-ASK-02 Escolher e revisar o contexto

O Miolo SHALL aceitar seleção automática, manual ou híbrida, limitar o contexto efetivo e revalidar as permissões antes de transmitir as evidências.

#### Scenario: Seleção manual

- **WHEN** o usuário fixa dois trechos e desabilita recuperação automática
- **THEN** apenas os itens escolhidos ainda válidos podem compor a resposta

#### Scenario: Seleção híbrida

- **WHEN** há itens fixados e pesquisa automática habilitada
- **THEN** os itens fixados são considerados primeiro e a recuperação complementa o contexto sem duplicação

#### Scenario: Acesso retirado

- **WHEN** um item fixado perde autorização antes da geração
- **THEN** o trecho não chega ao provedor e o painel explica a limitação sem expor conteúdo

#### Scenario: Abrir referência

- **WHEN** o usuário escolhe uma citação válida da resposta automática
- **THEN** o painel localiza a evidência e seu contexto na revisão correspondente
