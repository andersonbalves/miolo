# Design

## Context

M1 · [m0-validar-publicacao-e-recuperacao](../archive/2026-12-31-m0-validar-publicacao-e-recuperacao/proposal.md) e [m1-proteger-acesso-local](../m1-proteger-acesso-local/proposal.md).

O primeiro uso deve levar de uma biblioteca vazia a um trecho pesquisável, explicando o que sairá da máquina antes da primeira chamada paga.

## Goals / Non-Goals

Receber documentos individuais, preservar sua origem e acompanhar a indexação sem publicar conteúdo incompleto.

Limites desta entrega — a seleção recursiva de pastas, o Advisor e perfis experimentais.

## Decisions

Converter cada formato em `DocumentIR` versionado com blocos ordenados, IDs estáveis por revisão, formatação inline, seções, código, tabelas e intervalos. Assim a segmentação pode mudar sem exigir nova extração. Usar limites estruturais e subdivisão recursiva, preservando tokens especiais.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Receber seleção e perfil"] --> B["P · Normalizar blocos e calcular lotes"]
    B --> C{"D · Destino aprovado para estes dados?"}
    C -->|Não| F["F · external_use_denied"]
    C -->|Sim| D["E · Indexar e publicar"]
    D -->|Falha| G["F · extraction_failed"]
    D -->|Sucesso| H["P · Mostrar progresso e referências"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/ingestion/flows/document_import/flow.mmd`.

**Servidor e integrações** · Receber multipart, atribuir ID de trabalho, gravar cópia privada e hash por biblioteca. Persistir progresso e IDs determinísticos, usar Gemini via Google AI Studio por padrão autorizado, validar lotes e entregar a revisão ao fluxo de publicação. Guardar a assinatura do espaço vetorial.

**Experiência e contrato** · O painel cria a biblioteca e mostra perfil, destino, arquivos e custo disponível. Propor 202 com ID, acompanhamento por eventos e leitura periódica, inspeção de extração, avisos e trechos. Um erro por arquivo não invalida os demais.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `external_use_denied` | Permitir revisar o destino sem envio | `errors.external_use_denied` |
| `extraction_failed` | Identificar o arquivo afetado e manter a busca anterior | `errors.extraction_failed` |

## Risks / Trade-offs

Risco crítico de saída indevida e duplicação de custo. Vincular a autorização ao destino e ao conteúdo e conferir novamente antes de enviar.

## Evidência por requisito

Usar arquivos sintéticos em português e inglês, contador de chamadas por lote e modelo simulado. Conferir no painel os quatro formatos e a correspondência entre trechos e fonte.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-USE-02 | Primeiro documento | Documento sem texto, Repetição, Homônimo |
| REQ-USE-05 | Recusa inicial | Perfil alterado, Execução autorizada |
| REQ-ING-01 | Trecho entre blocos | Sem página confiável |
| REQ-USE-06 | Importação em andamento | Troca de idioma sem reiniciar |
