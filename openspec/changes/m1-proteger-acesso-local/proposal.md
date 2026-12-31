# Proposal

## Why

O servidor de aceitação só entrega o painel estático. A instalação pessoal precisa separar a sessão do administrador das credenciais usadas por agentes.

## What Changes

- Restringir o acesso à instalação (REQ-USE-01).
- Trocar o idioma sem interromper um fluxo (REQ-USE-04).
- Montar a configuração somente para leitura e separar secrets no container (capacidade modificada).

Fora do escopo desta mudança ficam acesso pela rede local, SSO e múltiplos usuários.

## Capabilities

### New Capabilities

- `access/local-session`: Restringir o acesso à máquina local e permitir administrar o acervo em dois idiomas sem perder o trabalho em curso.

### Modified Capabilities

- `runtime/local-configuration`: montagem somente leitura do arquivo e volume separado para secrets no container.

## Impact

**M1** · Risco crítico de acesso indevido. Verificar origem, host, credencial e validade a cada operação protegida e invalidar a sessão no encerramento.

**Dependências** · [m0-configurar-execucao-local](../archive/2026-12-31-m0-configurar-execucao-local/proposal.md).

**Áreas** · USE. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Compor autenticação configurável no Axum, publicar somente no loopback do host inclusive via Docker e validar origem e proteção CSRF para mutações de sessão. Não registrar tokens em diagnósticos.
