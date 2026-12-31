# Design

## Context

M1 · [m0-configurar-execucao-local](../archive/2026-12-31-m0-configurar-execucao-local/proposal.md).

O servidor de aceitação só entrega o painel estático. A instalação pessoal precisa separar a sessão do administrador das credenciais usadas por agentes.

## Goals / Non-Goals

Restringir o acesso à máquina local e permitir administrar o acervo em dois idiomas sem perder o trabalho em curso.

Limites desta entrega — acesso pela rede local, SSO e múltiplos usuários.

## Decisions

Separar `AdminSession` de `ClientIdentity`. A decisão recebe identidade, instante e política. Validar no servidor evita confiar em ocultação de controles no React. A preferência de idioma é independente do estado de edição.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Obter identidade e origem"] --> B["P · Calcular validade"]
    B --> C{"D · Acesso autorizado?"}
    C -->|Não| F["F · session_expired"]
    C -->|Sim| D["E · Abrir ou encerrar sessão"]
    D -->|Falha| G["F · access_denied"]
    D -->|Sucesso| H["P · Projetar estado localizado"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/access/flows/local_session/flow.mmd`.

**Servidor e integrações** · Compor autenticação configurável no Axum, publicar somente no loopback do host inclusive via Docker e validar origem e proteção CSRF para mutações de sessão. Não registrar tokens em diagnósticos.

**Experiência e contrato** · Login, expiração e logout usam mensagens locais por código. React preserva o rascunho ao mudar a localidade. Datas, plurais, tamanhos e nomes acessíveis seguem a seleção. Identificadores e textos livres permanecem intactos.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `session_expired` | Solicitar nova autenticação | `errors.session_expired` |
| `access_denied` | Recusar sem expor o recurso | `errors.access_denied` |

## Risks / Trade-offs

Risco crítico de acesso indevido. Verificar origem, host, credencial e validade a cada operação protegida e invalidar a sessão no encerramento.

## Evidência por requisito

Testar relógio controlado e invalidação pelo servidor, requisições com origem indevida e os fluxos de edição pelo teclado em pt-BR e en.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-USE-01 | Entrada remota | Sessão encerrada, Origem indevida, Credenciais independentes |
| REQ-USE-04 | Edição em curso | Troca de idioma sem perda de rascunho |
