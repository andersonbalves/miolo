# Trabalhar no Miolo

Comece pela [visão do produto](docs/miolo-specification.md), pelas specs vigentes e pelos testes do trecho afetado. Leia também as instruções de [backend](back/AGENTS.md), [frontend](front/AGENTS.md) ou [aceitação](acceptance/AGENTS.md) quando entrar nessas áreas.

## Mudanças

- Mudanças de comportamento começam em uma change na raiz. Ajustes de texto e manutenção sem alteração de comportamento podem seguir em branch própria sem change.
- Use as skills locais `openspec-*` para a mecânica do fluxo, `fcis-openspec` para os artefatos, `flow-first-fcis` e a variante da linguagem para desenho e código, e `fcis-review` para revisão.
- [openspec/config.yaml](openspec/config.yaml) rege os artefatos, a revisão humana, o ciclo de branch, a verificação e o arquivamento. A convenção de IDs do projeto prevalece sobre os exemplos das skills.
- Preserve alterações de terceiros. Nunca descarte mudanças, use stash por conta própria, use `--no-verify` ou enfraqueça uma verificação para obter sucesso. Push e PR exigem autorização explícita.

## Roadmap temporário do MVP

Atualize o [roadmap](docs/roadmap.mmd) na branch da mudança a cada transição, inclusive na aprovação da proposta. Altere juntos o estado escrito no nó e a classe Mermaid após `:::`. Preserve a numeração, as dependências e os destaques dos nós `C05` e `C18`.

| Estado | Classe | Quando usar |
|---|---|---|
| Aguarda dependências | `waiting` | Pelo menos um pré-requisito da proposta ainda não foi concluído. |
| Aguarda aprovação | `review` | Todos os pré-requisitos foram concluídos ou a proposta não tem dependências. Falta a aprovação humana. |
| Pronta para implementar | `ready` | Todos os pré-requisitos estão satisfeitos e há aprovação humana da proposta. |
| Em andamento | `active` | A implementação começou ou voltou a exigir trabalho. |
| Bloqueada | `blocked` | Um impedimento concreto interrompeu o trabalho. Registre o motivo na change. |
| Em verificação | `verifying` | A implementação terminou e faltam verificações finais, sincronização ou arquivamento. |
| Concluída | `done` | As verificações passaram, as specs foram sincronizadas e a change foi arquivada. |

Ao concluir uma mudança ou alterar suas dependências, reavalie as propostas afetadas. Confira todos os pré-requisitos declarados em cada `proposal.md`, inclusive os transitivos omitidos no diagrama. Somente uma mudança pronta para implementar pode iniciar a execução. A numeração indica uma ordem sugerida.

Mantenha os fundos em tons pastéis e o estado por escrito. Ao ajustar a paleta, confira o contraste em temas claro e escuro. Use pelo menos 4,5:1 para texto sobre o preenchimento e 3:1 para bordas e setas sobre os fundos adjacentes.

Após arquivar a última change, confirme que todas as mudanças do roadmap foram arquivadas. Na mesma branch, exclua `docs/roadmap.mmd`, remova as referências ao diagrama, inclusive o parágrafo em `docs/openspec-mvp.md`, e apague esta seção inteira do `AGENTS.md`. Preserve o índice das mudanças e o roadmap futuro da visão do produto.

## Fluxos e evidência

Organize por camada, depois domínio. Modele a sequência de entrada, decisão, efeito e saída. O núcleo recebe dados e devolve valores, inclusive falhas esperadas. Relógio, aleatoriedade, rede, banco, arquivos, logs e estado reativo ficam nas bordas. Evite abstrações de repasse.

Para cada fluxo de aplicação, mantenha o orquestrador, `flow.mmd` e um README com referências aos requisitos e suas evidências. Não duplique a spec. Avalie concorrência e autorização antes de efeitos. Não use dados pessoais nem credenciais reais em testes ou exemplos.

Os 32 critérios iniciais da visão orientam a decomposição. Preserve o vínculo ao dividir um critério em requisitos menores. Testes de comportamento usam IDs estáveis. Testes exclusivamente de ferramentas podem ter nomes descritivos sem inventar requisitos de produto.

Documentos, commits e Gherkin usam pt-BR com acentuação. Escreva código, identificadores, comentários técnicos, logs e nomes dos testes automatizados em inglês. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) para os comandos.
