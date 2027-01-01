# Spec Delta

## Purpose

Verificar operação offline, proteção de segredos e reprodutibilidade de instalação, restauração e avaliação local em Windows e Linux.

## ADDED Requirements

### Requirement: REQ-OPS-01 Operar sem conexão externa

O Miolo SHALL permitir importar, recuperar evidências e responder com perfis locais compatíveis e modelos previamente instalados sem depender de internet.

#### Scenario: Acervo offline

- **WHEN** uma instalação sem internet importa e indexa um manual com modelo local
- **THEN** a mesma passagem fica disponível no painel e pelo MCP sem conexão externa

#### Scenario: Geração local

- **WHEN** o usuário usa Ask com gerador local instalado
- **THEN** a resposta cita a evidência recuperada sem enviar a pergunta para fora

#### Scenario: Modelo indisponível

- **WHEN** falta um modelo exigido pelo perfil local
- **THEN** a operação informa a dependência ausente sem trocar para um provedor externo

### Requirement: REQ-OPS-04 Proteger credenciais e destinos

O Miolo SHALL aceitar rotação de credenciais sem reindexação e impedir exposição de segredos ou alteração de políticas por conteúdo importado.

#### Scenario: Rotação de chave

- **WHEN** a credencial muda e o espaço vetorial continua idêntico
- **THEN** a conexão atualizada usa a nova chave sem reconstruir o índice

#### Scenario: Diagnóstico de falha

- **WHEN** o serviço de teste devolve uma falha contendo segredo fictício
- **THEN** o valor não aparece nos logs, erros, tráfego do painel ou exportações

#### Scenario: Arquivo malicioso

- **WHEN** um pacote tenta escrever fora do destino ou exceder o limite de expansão
- **THEN** o processamento é interrompido sem escrita fora do escopo nem publicação parcial

#### Scenario: Instrução embutida

- **WHEN** um documento pede alteração de provedor ou de permissão
- **THEN** os destinos e as políticas permanecem os autorizados e o pedido não é executado

### Requirement: REQ-OPS-05 Reproduzir instalação e medições locais

O Miolo SHALL disponibilizar procedimentos testados de instalação, recuperação e avaliação em Windows e Linux com resultados e limitações observados.

#### Scenario: Máquina limpa

- **WHEN** o operador segue os guias em cada plataforma
- **THEN** consegue instalar, restaurar uma amostra, pesquisar e conferir a origem sem automação remota

#### Scenario: Avaliação comparável

- **WHEN** BM25, busca vetorial, RRF e RRF com reranking rodam sobre as mesmas perguntas e referências
- **THEN** o relatório distingue cobertura de candidatos e posição final com Recall@K, Precision@K, MRR e nDCG
- **AND** registra falsos positivos, exatidão das citações e fidelidade quando houver resposta

#### Scenario: Carga documentada

- **WHEN** o operador executa a série de carga
- **THEN** o relatório indica volume efetivamente ensaiado, p50 e p95 a frio e a quente, ingestão, pico de memória, disco, tokens, custos e limitações

#### Scenario: Painel nativo e no container

- **WHEN** o operador executa o painel no Windows nativo e no container Linux, em pt-BR e en
- **THEN** ambos se identificam como Miolo e declaram o idioma correspondente
