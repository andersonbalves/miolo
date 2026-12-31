# Spec Delta

## Purpose

Restringir o acesso à máquina local e permitir administrar o acervo em dois idiomas sem perder o trabalho em curso.

## ADDED Requirements

### Requirement: REQ-USE-01 Restringir o acesso à instalação

O Miolo SHALL aceitar acesso de entrada ao painel, à API e ao MCP somente pela máquina local e exigir sessão administrativa válida quando a autenticação do painel estiver ativa.

#### Scenario: Entrada remota

- **WHEN** uma máquina vizinha tenta abrir o painel, a API ou o MCP
- **THEN** nenhuma dessas interfaces está publicada para ela

#### Scenario: Sessão encerrada

- **WHEN** a sessão expira ou o administrador sai e repete uma alteração
- **THEN** o servidor recusa a gravação até nova autenticação

#### Scenario: Origem indevida

- **WHEN** uma página de outra origem tenta executar uma alteração com a sessão do navegador
- **THEN** a operação é recusada sem mutação

#### Scenario: Credenciais independentes

- **WHEN** um agente apresenta apenas sua credencial de leitura na administração
- **THEN** o servidor recusa o acesso administrativo

### Requirement: REQ-USE-04 Trocar o idioma sem interromper um fluxo

O Miolo SHALL permitir operar o painel em pt-BR e en preservando dados, trabalho em curso e idioma do conteúdo.

#### Scenario: Edição em curso

- **WHEN** o usuário troca de idioma com campos preenchidos e um erro visível
- **THEN** o rascunho e foco permanecem utilizáveis e a validação é traduzida

#### Scenario: Importação em andamento

- **WHEN** o idioma é alterado enquanto um documento é processado
- **THEN** o progresso muda de idioma sem reiniciar o trabalho nem alterar o conteúdo
