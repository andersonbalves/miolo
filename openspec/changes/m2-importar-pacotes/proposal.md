# Proposal

## Why

Documentações divididas em vários arquivos precisam manter links e figuras. Para livros avulsos na mesma pasta, o usuário espera documentos independentes.

## What Changes

- Selecionar uma pasta local recursivamente (REQ-CAT-01).
- Resolver a origem dentro de um pacote (REQ-PACK-01).

Fora do escopo desta mudança ficam o monitoramento permanente, URLs Git e pastas montadas como origem no servidor.

## Capabilities

### New Capabilities

- `ingestion/composite-import`: Importar uma árvore local pelo navegador, distinguindo a unidade de conhecimento dos arquivos e dos recursos que a compõem.

### Modified Capabilities

Nenhuma.

## Impact

**M2** · Risco crítico de saída da raiz e expansão excessiva. Limitar tamanho expandido, entradas, profundidade, tempo e memória no servidor antes de publicar.

**Dependências** · [m1-importar-documentos](../m1-importar-documentos/proposal.md) e [m1-pesquisar-evidencias](../m1-pesquisar-evidencias/proposal.md).

**Áreas** · CAT, PACK. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

O navegador transmite lotes identificados por seleção e caminho relativo. Validar conteúdo e caminhos novamente no servidor, resolver recursos locais sob a raiz e guardar originais. Não seguir links externos automaticamente. Uma falha de pacote impede publicar aquele documento.
