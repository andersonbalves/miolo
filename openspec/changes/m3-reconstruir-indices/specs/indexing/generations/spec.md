# Spec Delta

## Purpose

Reconstruir índices por biblioteca com uma geração ativa, preparação isolada, validação de cobertura e reversão segura.

## ADDED Requirements

### Requirement: REQ-IDX-04 Ativar apenas uma geração validada

O Miolo SHALL herdar um modelo de embedding global com substituição por biblioteca e manter somente um espaço vetorial de produção ativo por biblioteca.

#### Scenario: Mesma dimensão e outro modelo

- **WHEN** o administrador troca um modelo por outro de dimensão idêntica
- **THEN** o sistema exige reconstrução e não mistura vetores nem inicia gastos automaticamente

#### Scenario: Migração em andamento

- **WHEN** uma consulta começa antes da troca e o modelo anterior continua autorizado
- **THEN** ela usa uma única geração e a seguinte pode usar a nova após promoção

#### Scenario: Candidata inválida

- **WHEN** há erro de rede, vetores inválidos, cobertura incompleta ou cancelamento
- **THEN** a referência ativa não é alterada

#### Scenario: Configuração compatível

- **WHEN** muda apenas a credencial, o limite de resultados ou o reranker
- **THEN** nenhum embedding é recalculado

### Requirement: REQ-IDX-05 Reutilizar derivados compatíveis e respeitar exclusões

O Miolo SHALL reprocessar somente derivados afetados e impedir que a promoção ou reversão reative conteúdo excluído ou desatualizado.

#### Scenario: Capítulo corrigido

- **WHEN** um pacote é substituído com alteração isolada em uma seção
- **THEN** os demais trechos com conteúdo, referências e assinaturas compatíveis mantêm embeddings válidos

#### Scenario: Exclusão prioritária

- **WHEN** um documento é removido durante a reconstrução
- **THEN** a promoção respeita a remoção e a geração anterior só pode voltar se continuar íntegra e elegível

#### Scenario: Escrita concorrente

- **WHEN** uma substituição chega durante a reconstrução da biblioteca
- **THEN** o pedido fica pendente até a conclusão sem bloquear consultas às outras bibliotecas
