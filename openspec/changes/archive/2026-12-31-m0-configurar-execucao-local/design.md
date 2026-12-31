# Design

## Context

M0 · Sem dependência de outra mudança.

A base atual já compila o painel e testa seu idioma. Falta iniciar o serviço com as mesmas entradas dentro e fora do container, sem abrir a base errada.

## Goals / Non-Goals

Permitir que o administrador inicie uma instalação pessoal reproduzível e confira as escolhas efetivas sem revelar segredos.

Limites desta entrega — a administração remota e a edição de conexões no navegador.

## Decisions

Separar `ConfigSources` de `EffectiveConfig`. A função pura de resolução aplica padrões, TOML e ambiente em ordem. Um único carregador evita que a CLI dependa do diretório do container. A rotação exige nova leitura ao iniciar.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler fontes"] --> B["P · Resolver precedência"]
    B --> C{"D · Configuração coerente?"}
    C -->|Não| F["F · invalid_config"]
    C -->|Sim| D["E · Verificar volumes e iniciar"]
    D -->|Falha| G["F · storage_unavailable"]
    D -->|Sucesso| H["P · Expor perfil sanitizado"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/runtime/flows/local_configuration/flow.mmd`.

**Servidor e integrações** · O bootstrap lê `RAG_CONFIG_FILE` e variáveis `RAG__`, resolve caminhos relativos à pasta do arquivo ou, sem arquivo, ao diretório de trabalho. Verifica permissões e só então entrega a configuração ao servidor Rust. Montagem do arquivo somente para leitura e separação de volume de secrets ficam para uma change posterior: hoje o container usa apenas variáveis `RAG__` e o volume de dados (ver limites no README do fluxo).

**Experiência e contrato** · Expor apenas campos públicos, origem e impacto pelo painel. Erros anteriores ao início usam diagnóstico local por campo. O painel inicial e o teste de idioma já existem, mas não comprovam a distribuição em Windows e Linux.

### Falhas observáveis

| Código | Resultado | Diagnóstico no início (linha de erro, sem valor) |
|---|---|---|
| `invalid_config` | Interromper e identificar campo e fonte | `invalid_config reason=<motivo> field=<campo> source=<fonte>` |
| `storage_unavailable` | Falhar sem criar uma base alternativa | `storage_unavailable field=<campo>` |

Exibição desses erros no painel fica fora desta change: hoje o diagnóstico sai apenas no início do processo.

## Risks / Trade-offs

Risco crítico de exposição de chaves ou inicialização em outra base. Validar tudo antes da abertura e testar contra diretórios descartáveis.

## Evidência por requisito

Comparar instalação nativa e container em ambiente isolado. Executar o cenário inicial bilíngue, compilar para Windows e Linux e provar a rejeição de uma importação de infraestrutura pelo domínio.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-BASE-01 | Preferência inicial | Reinício no Docker |
| REQ-BASE-02 | Precedência previsível | Configuração incompleta, Chave ambígua, Apenas ambiente |
