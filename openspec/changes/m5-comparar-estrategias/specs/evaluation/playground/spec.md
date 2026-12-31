# Spec Delta

## Purpose

Comparar perfis de recuperação e estratégias de segmentação com a mesma amostra autorizada, sem afetar o acervo ativo.

## ADDED Requirements

### Requirement: REQ-EXP-01 Comparar perfis e segmentações sem promover índices

O Miolo SHALL permitir comparar lado a lado dois perfis de busca e criar índices temporários para estratégias incompatíveis preservando a geração ativa.

#### Scenario: Mesma geração

- **WHEN** a comparação altera apenas o perfil de recuperação
- **THEN** ambos usam os mesmos documentos, revisão, pergunta e filtros sem recalcular os vetores dos documentos

#### Scenario: Dois cortes

- **WHEN** o usuário compara segmentação semântica e estrutural
- **THEN** a amostra coincide e a comparação identifica os dois índices, limites, fragmentação, candidatos, custo e tempos

#### Scenario: Encerramento

- **WHEN** o ensaio expira, falha ou é descartado
- **THEN** os dados temporários são destinados à limpeza e a geração de produção é preservada

#### Scenario: Amostra modificada

- **WHEN** um documento é excluído durante o ensaio
- **THEN** o conteúdo não reaparece no laboratório e a perda de comparabilidade é informada

### Requirement: REQ-EVAL-01 Interpretar os resultados da comparação

O Miolo SHALL distinguir cobertura dos candidatos e posição final com base em referências ou marcações de relevância disponíveis.

#### Scenario: Evidência perdida na recuperação

- **WHEN** o trecho esperado não aparece em nenhum ramo
- **THEN** o diagnóstico permite identificar a perda antes do reranking

#### Scenario: Sem referência esperada

- **WHEN** o ensaio não tem julgamentos para a pergunta
- **THEN** o painel não inventa uma medida de relevância e permite marcar os resultados

#### Scenario: Perfil salvo

- **WHEN** o usuário escolhe uma configuração experimental para reutilização
- **THEN** os parâmetros autorizados ficam disponíveis sem promover índice ou iniciar reindexação paga
