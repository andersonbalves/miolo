# Spec Delta

## Purpose

Acompanhar e repetir tarefas sem duplicação, substituir um documento e recuperar revisões preservando a identidade e os metadados.

## ADDED Requirements

### Requirement: REQ-CAT-04 Retomar operações e restaurar versões

O Miolo SHALL permitir retomar a partir de dados disponíveis, cancelar ou repetir uma falha isolada e restaurar uma revisão retida como nova versão ativa.

#### Scenario: Lote interrompido

- **WHEN** uma transferência incompleta é retomada com acesso aos arquivos originais
- **THEN** os dados já confirmados são reaproveitados e os demais são solicitados

#### Scenario: Navegador fechado

- **WHEN** o usuário fecha o painel depois que o servidor recebeu todos os arquivos
- **THEN** o processamento aceito prossegue e o progresso pode ser consultado após reabrir

#### Scenario: Substituição falha

- **WHEN** ocorre timeout ou cancelamento antes da publicação
- **THEN** o documento anterior permanece consultável e a falha pode ser repetida isoladamente

#### Scenario: Restauração

- **WHEN** uma revisão retida é escolhida para restauração
- **THEN** o conteúdo é validado com o perfil vigente e só então ganha uma nova revisão ativa

### Requirement: REQ-CAT-05 Excluir conteúdo e controlar retenção

O Miolo SHALL dar prioridade à exclusão sobre trabalhos pendentes, proteger a revisão ativa da limpeza e preservar o arquivo externo.

#### Scenario: Exclusão durante processamento

- **WHEN** uma remoção é confirmada enquanto ocorre reindexação e o serviço reinicia
- **THEN** nem a pesquisa nem uma leitura pelo ID antigo devolvem conteúdo

#### Scenario: Limpeza adiada

- **WHEN** há leitores ou versões físicas ainda em retenção
- **THEN** o painel indica limpeza pendente sem reincluir o documento nem apagar a origem

#### Scenario: Limite de histórico

- **WHEN** o limite de retenção é alcançado
- **THEN** a revisão ativa permanece disponível

#### Scenario: Referência vencida

- **WHEN** o documento foi removido ou substituído antes da leitura do trecho
- **THEN** o conteúdo antigo não é devolvido

### Requirement: REQ-CAT-06 Preservar classificação e identidade na substituição

O Miolo SHALL manter o identificador e os metadados do documento ao publicar uma substituição, atualizando as evidências nos canais autorizados.

#### Scenario: Dois manuais

- **WHEN** o usuário pergunta como redefinir a senha com o filtro de ano igual a 2026
- **THEN** somente o manual de 2026 aparece e a citação coincide no painel e no MCP

#### Scenario: Atualização publicada

- **WHEN** o manual de 2026 recebe um novo procedimento
- **THEN** a mesma pesquisa encontra o novo trecho, preserva categoria e ano e deixa de servir a referência anterior

### Requirement: REQ-CAT-07 Reindexar um documento sob a configuração vigente

O Miolo SHALL reaplicar a configuração vigente ao conteúdo armazenado de um documento somente após confirmação de escopo e custo.

#### Scenario: Reindexação paga

- **WHEN** o usuário solicita a reindexação de um documento
- **THEN** a interface informa escopo e custo estimado e só inicia o trabalho após confirmação explícita
- **AND** a revisão ativa permanece consultável até a publicação da nova
