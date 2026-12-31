# Trabalhar no Miolo

Comece pela [visão do produto](docs/miolo-specification.md), pelas specs vigentes e pelos testes do trecho afetado. Leia também as instruções de [backend](back/AGENTS.md), [frontend](front/AGENTS.md) ou [aceitação](acceptance/AGENTS.md) quando entrar nessas áreas.

## Mudanças

- Mudanças de comportamento começam em uma change na raiz. Ajustes de texto e manutenção sem alteração de comportamento podem seguir em branch própria sem change.
- Use as skills locais `openspec-*` para a mecânica do fluxo, `fcis-openspec` para os artefatos, `flow-first-fcis` e a variante da linguagem para desenho e código, e `fcis-review` para revisão.
- [openspec/config.yaml](openspec/config.yaml) rege os artefatos, a revisão humana, o ciclo de branch, a verificação e o arquivamento. A convenção de IDs do projeto prevalece sobre os exemplos das skills.
- Preserve alterações de terceiros. Nunca descarte mudanças, use stash por conta própria, use `--no-verify` ou enfraqueça uma verificação para obter sucesso. Push e PR exigem autorização explícita.

## Fluxos e evidência

Organize por camada, depois domínio. Modele a sequência de entrada, decisão, efeito e saída. O núcleo recebe dados e devolve valores, inclusive falhas esperadas. Relógio, aleatoriedade, rede, banco, arquivos, logs e estado reativo ficam nas bordas. Evite abstrações de repasse.

Para cada fluxo de aplicação, mantenha o orquestrador, `flow.mmd` e um README com referências aos requisitos e suas evidências. Não duplique a spec. Avalie concorrência e autorização antes de efeitos. Não use dados pessoais nem credenciais reais em testes ou exemplos.

Os 32 critérios iniciais da visão orientam a decomposição. Preserve o vínculo ao dividir um critério em requisitos menores. Testes de comportamento usam IDs estáveis. Testes exclusivamente de ferramentas podem ter nomes descritivos sem inventar requisitos de produto.

Documentos, commits e Gherkin usam pt-BR com acentuação. Escreva código, identificadores, comentários técnicos, logs e nomes dos testes automatizados em inglês. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) para os comandos.
