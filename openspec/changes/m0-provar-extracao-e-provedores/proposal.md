# Proposal

## Why

REQ-BASE-04 exige provar, antes da importação real, que os quatro formatos são extraídos com origem verificável, que a busca lexical e a vetorial respeitam filtros antes do limite de candidatos e que os contratos de Gemini e ONNX funcionam. Essas capacidades não existiam em nenhuma change anterior à importação, o que tornava a C02 impossível de fechar.

## What Changes

- Extrair PDF, DOCX, Markdown e TXT em amostras controladas e validar a origem de cada trecho (REQ-BASE-04).
- Provar a elegibilidade antes do top K nos ramos lexical e vetorial, com dados ainda sem otimização (REQ-BASE-04).
- Exercitar contratos de embedding com Gemini simulado e com ONNX local, registrando versões, dimensão, memória e latência.

Fora do escopo desta mudança ficam o painel, a importação de usuário, a fila de trabalhos, reranking e a geração de respostas.

## Capabilities

### New Capabilities

- `retrieval/proof`: Demonstrar extração, origem, elegibilidade e contratos de provedores em amostras controladas, sem expor tela nem API de produto.

### Modified Capabilities

Nenhuma.

## Impact

**M0** · Risco crítico de decidir a arquitetura de busca sem evidência. Bloquear a progressão para a importação se algum formato ou contrato não puder ser demonstrado.

**Dependências** · [m0-validar-publicacao-e-recuperacao](../archive/2026-12-31-m0-validar-publicacao-e-recuperacao/proposal.md).

**Áreas** · RET, BASE. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

Usar amostras sintéticas em português e inglês, LanceDB descartável e servidores falsos para Gemini. A prova real com Gemini segue separada e autorizada. Registrar versões de extrator, modelo, dimensão, memória e latência para a decisão de M1.
