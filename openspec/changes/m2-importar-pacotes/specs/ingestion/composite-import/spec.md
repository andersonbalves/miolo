# Spec Delta

## Purpose

Importar uma árvore local pelo navegador, distinguindo a unidade de conhecimento dos arquivos e dos recursos que a compõem.

## ADDED Requirements

### Requirement: REQ-CAT-01 Selecionar uma pasta local recursivamente

O Miolo SHALL importar pelo navegador um documento por arquivo suportado por padrão, tratando cada ZIP como uma unidade e permitindo agrupar a pasta inteira por escolha explícita.

#### Scenario: Dois manuais e um pacote

- **WHEN** o usuário seleciona uma pasta com dois PDFs em subpastas e um ZIP com vários capítulos
- **THEN** a prévia apresenta três documentos sem montagem ou reinicialização

#### Scenario: Pasta como documento

- **WHEN** o usuário agrupa um guia Markdown com capítulos e imagens referenciadas
- **THEN** o acervo recebe um documento e as figuras são recursos vinculados

#### Scenario: Troca de seleção

- **WHEN** o usuário altera o agrupamento depois da prévia
- **THEN** a confirmação corresponde à nova seleção

### Requirement: REQ-PACK-01 Resolver a origem dentro de um pacote

O Miolo SHALL preservar referências internas e restringir a leitura de recursos ao pacote recebido.

#### Scenario: Imagem relativa

- **WHEN** um capítulo remete a uma figura em outra subpasta interna
- **THEN** a consulta cita o caminho do capítulo e permite conferir a figura da mesma revisão

#### Scenario: Recurso ausente

- **WHEN** um link aponta para uma figura não incluída
- **THEN** a inspeção informa a ausência sem baixar a figura

#### Scenario: Arquivo perigoso

- **WHEN** a expansão ultrapassa o limite ou uma entrada escaparia da raiz
- **THEN** o pacote é recusado sem alteração do acervo ativo
