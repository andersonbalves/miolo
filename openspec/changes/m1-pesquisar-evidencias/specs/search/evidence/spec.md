# Spec Delta

## Purpose

Recuperar trechos verificáveis em uma biblioteca por termos, similaridade ou busca híbrida com o mesmo contrato em todos os canais.

## ADDED Requirements

### Requirement: REQ-USE-03 Consultar a mesma evidência por painel e MCP

O Miolo SHALL entregar as mesmas evidências ordenadas para consulta, permissões, perfil e geração equivalentes em execução determinística.

#### Scenario: Consulta pelo agente

- **WHEN** o usuário repete a pesquisa do painel por MCP HTTP e STDIO com o mesmo orçamento
- **THEN** os trechos e a ordem coincidem e a fonte pode ser conferida sem chave de geração

#### Scenario: Referência vencida

- **WHEN** o documento foi removido ou substituído antes da leitura do trecho
- **THEN** o conteúdo antigo não é devolvido

#### Scenario: Leitura limitada

- **WHEN** o resultado excede o orçamento do cliente
- **THEN** o retorno indica o corte e não revela caminhos absolutos ou credenciais

#### Scenario: Tentativa de escrita

- **WHEN** o cliente examina as ações disponíveis
- **THEN** não encontra ferramentas de alteração do acervo

### Requirement: REQ-SEARCH-01 Recuperar por termos e similaridade

O Miolo SHALL oferecer busca lexical, vetorial e híbrida com ordenação determinística e limite máximo de evidências.

#### Scenario: Consulta híbrida

- **WHEN** um trecho aparece nos dois ramos
- **THEN** as posições contribuem para sua classificação e ele aparece apenas uma vez

#### Scenario: Acervo sem candidatos

- **WHEN** nenhum trecho é elegível
- **THEN** o retorno é vazio sem inventar evidências ou completar artificialmente o limite

#### Scenario: Falha de embedding

- **WHEN** o modelo ativo está indisponível
- **THEN** a busca puramente lexical continua disponível e a híbrida só degrada se permitido, com aviso
