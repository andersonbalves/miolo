# Spec Delta

## Purpose

Resolver modelos intercambiáveis por capacidade, perfil e operação, respeitando os limites administrativos, a privacidade da biblioteca e as permissões do cliente.

## ADDED Requirements

### Requirement: REQ-RET-02 Respeitar políticas por cliente, biblioteca e operação

O Miolo SHALL restringir descoberta, leitura e uso externo conforme as permissões do cliente e as políticas de embedding, OCR, visão, Advisor, geração, reranking e exposição MCP de cada biblioteca.

#### Scenario: Busca mista

- **WHEN** uma busca cobre uma biblioteca local e outra que permite inferência externa
- **THEN** as chamadas autorizadas respeitam cada escopo e a fusão é local
- **AND** nenhum conteúdo restrito chega ao serviço remoto

#### Scenario: Reordenação incompatível

- **WHEN** a etapa compartilhada enviaria um trecho protegido para fora
- **THEN** o sistema utiliza uma alternativa local autorizada ou conserva a ordem anterior com aviso

#### Scenario: Descoberta restrita

- **WHEN** uma credencial está limitada a uma coleção
- **THEN** não descobre nomes ou contagens fora dela nem obtém conteúdo por ID direto

#### Scenario: Acesso revogado

- **WHEN** a permissão muda entre recuperação e resposta
- **THEN** o conteúdo agora restrito é retido antes de qualquer novo envio

### Requirement: REQ-RET-03 Trocar modelos compatíveis e tratar falhas

O Miolo SHALL aceitar troca autorizada de geração, Advisor, visão e reranking sem reinício e validar as respostas segundo a capacidade solicitada.

#### Scenario: Outra finalidade

- **WHEN** o usuário escolhe um modelo de geração sem capacidade visual
- **THEN** a escolha não habilita análise de imagens

#### Scenario: Falha transitória

- **WHEN** o provedor retorna 429 ou excede o tempo máximo
- **THEN** há tentativas limitadas apenas para falhas transitórias e nenhum lote concluído é repetido

#### Scenario: Saída defeituosa

- **WHEN** o reranker devolve IDs repetidos, ausentes ou desconhecidos
- **THEN** a ordem da fusão é preservada com aviso

#### Scenario: Lote parcial de vetores

- **WHEN** o provedor retorna menos vetores que as entradas enviadas
- **THEN** o lote é rejeitado antes da publicação e a revisão ativa permanece disponível

#### Scenario: Troca em tempo de execução

- **WHEN** o usuário troca o modelo de geração por outro compatível e autorizado
- **THEN** a próxima solicitação usa o modelo escolhido sem reiniciar o serviço nem reconstruir os embeddings

#### Scenario: Erro permanente

- **WHEN** o provedor rejeita a credencial ou a entrada
- **THEN** a chamada termina sem repetição automática e indica a configuração ou entrada a corrigir

### Requirement: REQ-MODEL-01 Salvar preferências sem alterar conexões

O Miolo SHALL permitir descobrir e testar capacidades de provedores cadastrados e salvar escolhas pessoais dentro das restrições do servidor.

#### Scenario: Novo perfil

- **WHEN** o usuário salva um modelo permitido e muda somente a próxima operação
- **THEN** a execução pontual não sobrescreve o perfil salvo nem modifica o endpoint

#### Scenario: Permissão retirada

- **WHEN** uma opção salva deixa de ser autorizada
- **THEN** o perfil fica indisponível até revisão sem troca automática de destino

#### Scenario: Teste de capacidade

- **WHEN** o usuário inicia um teste pago após ver o aviso
- **THEN** a amostra é sintética e o resultado mostra a operação e diagnóstico sanitizado
