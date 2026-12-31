# Publicação de revisão

Fluxo que torna uma revisão visível somente quando inteira. O orquestrador está em [mod.rs](mod.rs), o desenho em [flow.mmd](flow.mmd), as decisões puras em `back/crates/domain/src/indexing/decisions/publication.rs` e o adaptador LanceDB em `back/crates/infrastructure/src/indexing/publication_store.rs`.

## Requisitos

| Requisito | Comportamento no fluxo | Evidência |
|---|---|---|
| REQ-BASE-03 | Queda durante a preparação mantém a versão anterior após reinício | Teste de aplicação `req_base_03_queda_durante_preparacao_nao_publica_lote_parcial`; teste de armazenamento real `req_base_03_queda_durante_preparacao_mantem_versao_anterior_apos_reinicio` |
| REQ-BASE-03 | Queda após a troca reconhece a revisão sem publicar de novo nem duplicar evidências | `req_base_03_queda_apos_troca_reconhece_revisao_sem_publicar_de_novo` |
| REQ-BASE-03 | Escrita atrasada não substitui a versão atual (`revision_conflict`) | `req_base_03_escrita_atrasada_retorna_revision_conflict`; `req_base_03_escrita_atrasada_nao_substitui_a_versao_atual` (armazenamento real) |
| REQ-BASE-03 | Troca do ponteiro e leitura só da revisão nova após reinício | `req_base_03_troca_em_armazenamento_real_expoe_so_a_revisao_nova_apos_reinicio`; `req_base_03_repeticao_da_mesma_escrita_nao_duplica_evidencia` |
| REQ-BASE-03 | Decisão pura de publicação, reconciliação e conflito | Domínio: `req_base_03_publica_revisao_completa_com_versao_esperada`, `req_base_03_reinicio_reconhece_revisao_publicada_sem_nova_publicacao` |
| REQ-BASE-04 | Vetor incompatível mantém a revisão invisível | `req_base_04_vetor_incompativel_mantem_revisao_invisivel`; domínio `req_base_04_rejeita_dimensao_incorreta`, `req_base_04_rejeita_valor_nao_finito` |
| REQ-BASE-04 | Lote fora de ordem mantém a revisão invisível | `req_base_04_lote_fora_de_ordem_mantem_revisao_invisivel`; domínio `req_base_04_rejeita_lote_fora_de_ordem` |
| REQ-BASE-04 | Origem indisponível bloqueia a publicação sem inventar localizador | `req_base_04_origem_indisponivel_bloqueia_a_publicacao`; domínio `req_base_04_bloqueia_origem_indisponivel_sem_inventar_localizador` |
| REQ-BASE-04 | Origem e vetor preservados no armazenamento | `req_base_04_lote_lido_do_armazenamento_preserva_origem_e_vetor` |

Testes Rust com IDs literais: `req_base_03_*` e `req_base_04_*`.

## Como a falha é simulada

A queda é simulada fechando o armazenamento e reabrindo-o do disco, em diretório isolado por teste. Isso não mata um processo do sistema operacional: a prova cobre o estado observável no disco, não uma interrupção no meio de uma chamada LanceDB.

## Limites

- Os cenários de REQ-BASE-04 com PDF, DOCX, Markdown e TXT (“Dados ainda sem otimização”) não estão cobertos: não há extratores reais nem busca por ramo.
- Não há ainda aceitação Gherkin para publicação: a regra não tem superfície HTTP ou MCP nesta etapa.
- Vetores são validados pelo domínio; não há provedor de embeddings (Gemini simulado ou ONNX local).
