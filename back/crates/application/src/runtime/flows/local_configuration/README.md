# Configuração e execução local

Fluxo de início da instalação pessoal: lê as fontes, resolve a precedência, valida credenciais e diretórios e só então libera o servidor. O orquestrador está em [mod.rs](mod.rs), o desenho em [flow.mmd](flow.mmd), e as decisões puras em `back/crates/domain/src/runtime/decisions/local_configuration.rs`.

## Requisitos

| Requisito | Comportamento no fluxo | Evidência |
|---|---|---|
| REQ-BASE-01 | Início do servidor e preservação do destino ao reiniciar | Aceitação `Reiniciar com o mesmo destino preserva o acervo`; teste de idioma `Abrir o Miolo em português/inglês` |
| REQ-BASE-02 | Precedência padrão → arquivo → `RAG__`, com origem informada | Aceitação `Precedência previsível entre arquivo e ambiente` e `Iniciar apenas com caminhos e perfil do ambiente` |
| REQ-BASE-02 | Recusa antes de criar base em arquivo inexistente, caminho inacessível, opção desconhecida, perfil sem conexão, chave ambígua e credencial vazia | Esquema `Recusar o início com <problema>` (seis exemplos) |
| REQ-BASE-02 | Diagnóstico com campo e origem, sem valor | Aceitação `o valor sensível não aparece no diagnóstico` e testes do domínio |

Testes Rust com IDs literais: `req_base_02_*` em `local_configuration` (domínio e aplicação).

## Limites

- A equivalência entre execução nativa e container (REQ-BASE-02) ainda não foi comprovada: não há Dockerfile nem Docker neste ambiente.
- A exposição do perfil no painel e no HTTP fica para uma change posterior. Hoje o resumo sai apenas no início do processo.
- A verificação de `REQ-BASE-01` para Windows é `cargo check` no alvo `x86_64-pc-windows-gnu`. Não há linkagem nem execução nesse sistema operacional.
