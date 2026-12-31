# Spec Delta

## Purpose

Consultar múltiplos documentos, coleções e bibliotecas com filtros prévios, ordenação explicável e expansão de contexto controlada.

## ADDED Requirements

### Requirement: REQ-RET-01 Aplicar elegibilidade antes do limite de candidatos

O Miolo SHALL restringir cada ramo às revisões ativas elegíveis antes de selecionar os melhores candidatos, inclusive em pesquisas federadas.

#### Scenario: Filtro raro

- **WHEN** mais de K trechos inelegíveis teriam pontuação melhor que o trecho procurado
- **THEN** tanto a busca lexical como a vetorial recuperam o elegível

#### Scenario: Mesmo nome de campo

- **WHEN** duas bibliotecas têm campos locais homônimos com identidades distintas
- **THEN** a pesquisa não os considera automaticamente equivalentes e indica o alcance do filtro

#### Scenario: Apenas termos

- **WHEN** o usuário seleciona BM25 puro
- **THEN** nenhuma chamada de embedding ocorre

#### Scenario: Escopo vazio

- **WHEN** nenhum documento ativo satisfaz os filtros
- **THEN** a lista vem vazia sem chamadas de inferência

### Requirement: REQ-RET-04 Configurar recuperação, diversidade e expansão

O Miolo SHALL permitir reformulação, múltiplas consultas, tradução, RRF simples ou ponderado, reranking, deduplicação, limite por documento, MMR e expansão sob orçamento.

#### Scenario: Perfil padrão

- **WHEN** o usuário consulta sem ativar transformação por LLM
- **THEN** a pergunta original segue para a recuperação sem chamada de reformulação

#### Scenario: Pergunta multilíngue

- **WHEN** o perfil habilita consulta múltipla, reformulação e tradução autorizadas
- **THEN** o diagnóstico permite conferir os candidatos por variante e a fusão ponderada sem IDs duplicados

#### Scenario: Diversidade

- **WHEN** os primeiros candidatos são trechos idênticos ou muito próximos do mesmo documento
- **THEN** o perfil aplica remoção de duplicatas, máximo por documento e diversidade configurada com desempate estável

#### Scenario: Contexto expandido

- **WHEN** o perfil pede vizinhos, pai, seção ou expansão adaptativa
- **THEN** a resposta respeita a revisão, evita sobreposições e indica cortes necessários ao orçamento

#### Scenario: Trecho isolado

- **WHEN** a expansão está desligada
- **THEN** somente as evidências selecionadas são retornadas sem reindexação

### Requirement: REQ-RET-05 Fundir bibliotecas com políticas distintas

O Miolo SHALL executar cada recuperação nos limites da biblioteca, fundir localmente e aplicar às etapas compartilhadas as restrições de todas as evidências envolvidas.

#### Scenario: Busca mista

- **WHEN** uma busca cobre uma biblioteca local e outra que permite inferência externa
- **THEN** as chamadas autorizadas respeitam cada escopo e a fusão é local
- **AND** nenhum conteúdo restrito chega ao serviço remoto

#### Scenario: Reordenação incompatível

- **WHEN** a etapa compartilhada enviaria um trecho protegido para fora
- **THEN** o sistema utiliza uma alternativa local autorizada ou conserva a ordem anterior com aviso

### Requirement: REQ-RET-06 Tratar reordenação inválida

O Miolo SHALL validar a saída do reranker e preservar a ordem da fusão quando ela for inválida.

#### Scenario: Saída defeituosa

- **WHEN** o reranker devolve IDs repetidos, ausentes ou desconhecidos
- **THEN** a ordem da fusão é preservada com aviso
