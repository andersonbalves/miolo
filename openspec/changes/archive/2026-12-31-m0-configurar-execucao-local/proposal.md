# Proposal

## Why

A base atual já compila o painel e testa seu idioma. Falta iniciar o serviço com as mesmas entradas dentro e fora do container, sem abrir a base errada.

## What Changes

- Executar a instalação local nos dois idiomas (REQ-BASE-01).
- Resolver a configuração da instalação (REQ-BASE-02).

Fora do escopo desta mudança ficam a administração remota e a edição de conexões no navegador.

## Capabilities

### New Capabilities

- `runtime/local-configuration`: Permitir que o administrador inicie uma instalação pessoal reproduzível e confira as escolhas efetivas sem revelar segredos.

### Modified Capabilities

Nenhuma.

## Impact

**M0** · Risco crítico de exposição de chaves ou inicialização em outra base. Validar tudo antes da abertura e testar contra diretórios descartáveis.

**Dependências** · Sem dependência de outra mudança.

**Áreas** · BASE. Consulte os critérios no [plano do produto](../../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

O bootstrap lê `RAG_CONFIG_FILE` e variáveis `RAG__`, resolve caminhos relativos à pasta do arquivo ou, sem arquivo, ao diretório de trabalho. Verifica permissões e só então entrega a configuração ao servidor Rust. Montar o arquivo somente para leitura e separar volumes de dados e secrets.
