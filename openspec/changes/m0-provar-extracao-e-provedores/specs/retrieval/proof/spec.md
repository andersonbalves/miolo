# Spec Delta

## Purpose

Demonstrar extração, origem, elegibilidade e contratos de provedores em amostras controladas antes da importação real.

## ADDED Requirements

### Requirement: REQ-BASE-04 Validar evidências antes da importação

O Miolo SHALL exigir que cada ramo habilitado consiga recuperar o conteúdo elegível de amostras dos quatro formatos com origem verificável e representação compatível, e que os contratos de Gemini e ONNX sejam exercitados.

#### Scenario: Dados ainda sem otimização

- **WHEN** um PDF, um DOCX, um Markdown e um TXT válidos contêm termos conhecidos e o filtro seleciona apenas um deles
- **THEN** cada ramo recupera o trecho correto mesmo antes da otimização do índice

#### Scenario: Origem indisponível

- **WHEN** a extração não consegue associar os trechos à fonte
- **THEN** a publicação é bloqueada sem inventar página ou seção

#### Scenario: Contrato de provedor incompleto

- **WHEN** o provedor de embedding retorna menos vetores que as entradas enviadas
- **THEN** o lote é rejeitado antes de qualquer gravação e a falha identifica a capacidade sem expor credenciais

#### Scenario: Registro de versões

- **WHEN** a prova termina
- **THEN** o relatório registra versão do extrator, modelo, dimensão, memória e latência
