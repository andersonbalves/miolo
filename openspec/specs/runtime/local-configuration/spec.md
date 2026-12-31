# local-configuration Specification

## Purpose

Permitir que o administrador inicie uma instalação pessoal reproduzível e confira as escolhas efetivas sem revelar segredos.

## Requirements

### Requirement: REQ-BASE-01 Executar a instalação local nos dois idiomas

O Miolo SHALL permitir iniciar o painel em português brasileiro e inglês em Windows e Linux mantendo a mesma identidade do produto.

#### Scenario: Preferência inicial

- **WHEN** o usuário abre a instalação com preferência por português ou inglês
- **THEN** o painel se identifica como Miolo e declara o idioma correspondente

#### Scenario: Reinício no Docker

- **WHEN** o administrador recria o container preservando o volume
- **THEN** o mesmo acervo continua acessível no destino configurado

### Requirement: REQ-BASE-02 Resolver a configuração da instalação

O Miolo SHALL aceitar configuração por ambiente e secrets ou por arquivo com sobreposições de ambiente, sem persistir credenciais no acervo.

#### Scenario: Precedência previsível

- **WHEN** o limite de consulta vale cinco no arquivo e oito no ambiente
- **THEN** as duas modalidades de execução usam oito e identificam a origem

#### Scenario: Configuração incompleta

- **WHEN** o arquivo indicado inexiste, um caminho está inacessível, uma opção é desconhecida ou um perfil aponta para uma conexão inexistente
- **THEN** o início falha antes de abrir ou criar outra base

#### Scenario: Chave ambígua

- **WHEN** o mesmo provedor recebe chave direta e arquivo de chave ou uma credencial obrigatória vazia
- **THEN** o diagnóstico identifica a configuração inválida sem imprimir o valor

#### Scenario: Apenas ambiente

- **WHEN** caminhos e perfis completos vêm do ambiente e o modelo é local
- **THEN** a inicialização dispensa arquivo de configuração, chave remota e acesso externo
