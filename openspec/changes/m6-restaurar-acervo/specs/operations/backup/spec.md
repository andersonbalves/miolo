# Spec Delta

## Purpose

Permitir backup completo ou compacto, restauração validada em área isolada e exportação individual com a origem do documento.

## ADDED Requirements

### Requirement: REQ-OPS-03 Recuperar o acervo com segurança

O Miolo SHALL validar o manifesto, a integridade e as dependências antes da troca, excluir segredos e impedir processamento pago automático ao restaurar.

#### Scenario: Cópia completa em ambiente limpo

- **WHEN** o destino compatível recebe uma cópia completa
- **THEN** catálogo, fontes, histórico retido, IR, recursos, metadados, perfis, trabalhos, índices e embeddings são recuperados
- **AND** os índices compatíveis permitem busca sem nova vetorização

#### Scenario: Cópia compacta

- **WHEN** o usuário restaura uma cópia compacta em instalação nova
- **THEN** identidade, fontes, histórico retido, organização e escolhas são preservados
- **AND** a interface discrimina o que precisa ser regenerado e seu custo possível

#### Scenario: Manifesto corrompido

- **WHEN** uma entrada diverge do manifesto ou sua versão é incompatível
- **THEN** a ativação é recusada e a busca no acervo atual permanece disponível

#### Scenario: Credencial ausente

- **WHEN** a cópia referencia provedor pago sem credencial válida no destino
- **THEN** a cópia não contém credenciais nem tokens de sessão
- **AND** o sistema mostra a pendência e não inicia chamadas pagas

#### Scenario: Exclusão posterior

- **WHEN** o backup contém conteúdo excluído depois da captura
- **THEN** o usuário vê a divergência e a ativação fica bloqueada até a reconciliação

#### Scenario: Edição durante a conferência

- **WHEN** o acervo atual muda depois da prévia de restauração
- **THEN** o sistema conserva a edição e exige nova conferência antes da troca

### Requirement: REQ-BACKUP-01 Exportar uma origem selecionada

O Miolo SHALL permitir recuperar o documento autorizado com sua origem, incluindo os componentes de um pacote.

#### Scenario: Documento composto

- **WHEN** o usuário exporta uma documentação importada como pacote
- **THEN** a exportação contém os componentes da origem selecionada com suas referências relativas

#### Scenario: Documento isolado

- **WHEN** o usuário exporta um arquivo simples
- **THEN** o original fica disponível sem dados de outros documentos nem caminhos absolutos

#### Scenario: Permissão retirada

- **WHEN** o acesso ao documento é revogado antes do download
- **THEN** o servidor recusa a entrega sem divulgar o conteúdo
