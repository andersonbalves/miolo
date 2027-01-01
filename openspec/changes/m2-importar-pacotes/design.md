# Design

## Context

M2 · [m1-importar-documentos](../m1-importar-documentos/proposal.md) e [m1-pesquisar-evidencias](../m1-pesquisar-evidencias/proposal.md).

Documentações divididas em vários arquivos precisam manter links e figuras. Para livros avulsos na mesma pasta, o usuário espera documentos independentes.

## Goals / Non-Goals

Importar uma árvore local pelo navegador, distinguindo a unidade de conhecimento dos arquivos e dos recursos que a compõem.

Limites desta entrega — o monitoramento permanente, URLs Git e pastas montadas como origem no servidor.

## Decisions

Montar um `PackageManifest` de caminhos relativos normalizados. O mesmo resolvedor atende ZIP e pasta composta. Não inferir agrupamento pelo README. O tratamento de ZIP dentro de uma pasta composta ainda exige decisão antes de habilitar essa combinação.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Receber manifesto relativo"] --> B["P · Agrupar fontes e recursos"]
    B --> C{"D · Caminhos e limites válidos?"}
    C -->|Não| F["F · unsafe_package"]
    C -->|Sim| D["E · Transferir e resolver vínculos"]
    D -->|Falha| G["F · missing_asset"]
    D -->|Sucesso| H["P · Mostrar documentos resultantes"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/ingestion/flows/composite_import/flow.mmd`.

**Servidor e integrações** · O navegador transmite lotes identificados por seleção e caminho relativo. Validar conteúdo e caminhos novamente no servidor, resolver recursos locais sob a raiz e guardar originais. Não seguir links externos automaticamente. Uma falha de pacote impede publicar aquele documento.

**Experiência e contrato** · Mostrar contagens, ignorados e tamanho antes do envio. O seletor oferece arquivos independentes por padrão ou pasta como unidade. Diferenciar transferência de processamento e informar o que falta ao retomar.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `unsafe_package` | Recusar o pacote sem gravar fora do destino | `errors.unsafe_package` |
| `missing_asset` | Sinalizar o vínculo quebrado na inspeção | `errors.missing_asset` |

## Risks / Trade-offs

Risco crítico de saída da raiz e expansão excessiva. Limitar tamanho expandido, entradas, profundidade, tempo e memória no servidor antes de publicar.

## Evidência por requisito

Testar seleção real de pasta e ZIP com a mesma árvore. Gerar combinações de caminhos relativos, recursos repetidos e pacotes inválidos em diretório isolado.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-CAT-01 | Dois manuais e um pacote | Pasta como documento, Troca de seleção |
| REQ-PACK-01 | Imagem relativa | Recurso ausente, Arquivo perigoso |
