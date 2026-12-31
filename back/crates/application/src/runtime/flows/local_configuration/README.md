# Configuração e execução local

Fluxo de início da instalação pessoal: lê as fontes, resolve a precedência, valida credenciais e diretórios e só então libera o servidor. O orquestrador está em [mod.rs](mod.rs), o desenho em [flow.mmd](flow.mmd), e as decisões puras em `back/crates/domain/src/runtime/decisions/local_configuration.rs`.

## Requisitos

| Requisito | Comportamento no fluxo | Evidência |
|---|---|---|
| REQ-BASE-01 | Preferência inicial (pt-BR e en) | Aceitação de painel `Abrir o Miolo em português` e `Abrir o Miolo em inglês` (equivale ao cenário «Preferência inicial» da spec) |
| REQ-BASE-01 | Reinício preserva o destino e o acervo (nativo) | Aceitação `Reiniciar com o mesmo destino preserva o acervo` |
| REQ-BASE-01 | Reinício no Docker (container recriado com o mesmo volume) | Aceitação `Reinício no Docker`, com imagem construída pelo [Dockerfile](../../../../../../../Dockerfile) |
| REQ-BASE-02 | Precedência padrão → arquivo → `RAG__`, com origem informada | Aceitação `Precedência previsível entre arquivo e ambiente` e `Iniciar apenas com caminhos e perfil do ambiente` |
| REQ-BASE-02 | Recusa antes de criar base em arquivo inexistente, caminho inacessível, opção desconhecida, perfil sem conexão, chave ambígua e credencial vazia | Esquema `Recusar o início com <problema>` (seis exemplos) |
| REQ-BASE-02 | Diagnóstico com campo e origem, sem valor | Aceitação `o valor sensível não aparece no diagnóstico` e testes do domínio |

Testes Rust com IDs literais: `req_base_02_*` em `local_configuration` (domínio e aplicação).

## Matriz local de plataformas e idiomas

Resultados obtidos em 2026-12-31 com `task acceptance:api`, `task acceptance:ui`, `cargo check --locked --offline --target x86_64-pc-windows-gnu -p miolo-server`.

| Plataforma | Modo | Idioma | Evidência | Resultado |
|---|---|---|---|---|
| Linux (WSL2) | Nativo | pt-BR | Aceitação de painel `Abrir o Miolo em português` | Passou |
| Linux (WSL2) | Nativo | en | Aceitação de painel `Abrir o Miolo em inglês` | Passou |
| Linux (WSL2) | Nativo | Configuração (API) | `task acceptance:api`, 10 cenários | Passou |
| Windows | Compilação cruzada | — | `cargo check` de `miolo-server` no alvo `x86_64-pc-windows-gnu` | Compilou (sem linkagem nem execução) |
| Windows | Nativo | pt-BR e en | Não executado: sem linkador MinGW neste sistema | Pendente |
| Container Linux | Docker | Painel por HTTP | `GET /` com `text/html` e bundle com `text/javascript`, 200 em ambos | Passou |
| Container Linux | Docker | Reinício com volume | Aceitação `Reinício no Docker` | Passou |
| Container Linux | Docker | pt-BR e en no navegador | Não executado dentro do container: a aceitação de idioma usa o servidor de teste | Pendente |

## Limites

- O container escuta apenas em `127.0.0.1`, como exige o domínio. Por isso não há porta publicada: o acesso pelo host depende de uma decisão futura sobre proxy ou rede.
- A execução nativa do Windows (REQ-BASE-01) não foi feita: só a compilação cruzada.
- Montagem somente leitura do arquivo de configuração e separação de secrets ainda não estão no comando de execução. Hoje o container usa apenas variáveis `RAG__` e o volume de dados.
- A exposição do perfil no painel e no HTTP fica para uma change posterior. Hoje o resumo sai apenas no início do processo.
