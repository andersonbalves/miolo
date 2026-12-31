# Design

## Context

M6 · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md), [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md) e [m6-acompanhar-consumo](../m6-acompanhar-consumo/proposal.md).

Um acervo precisa sobreviver à troca de máquina. Recriar todos os índices pode custar caro e uma restauração incompleta pode apagar trabalho recente.

## Goals / Non-Goals

Permitir backup completo ou compacto, restauração validada em área isolada e exportação individual com a origem do documento.

Limites desta entrega — a sincronização contínua entre dispositivos e o armazenamento remoto gerenciado.

## Decisions

Capturar o catálogo e fixar as revisões e gerações referenciadas no mesmo ponto de consistência. Um manifesto versionado relaciona caminhos relativos, tamanhos, integridade, compatibilidade e itens a regenerar. Copiar a pasta em uso sem fixar referências permitiria misturar versões.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler manifesto e destino"] --> B["P · Verificar integridade e diferenças"]
    B --> C{"D · Restauração válida e confirmada?"}
    C -->|Não| F["F · backup_invalid"]
    C -->|Sim| D["E · Ativar acervo preparado"]
    D -->|Falha| G["F · restore_conflict"]
    D -->|Sucesso| H["P · Informar itens a regenerar"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/operations/flows/backup/flow.mmd`.

**Servidor e integrações** · O escritor coordena a captura com a coleta de lixo. Extrair em destino isolado com limites de tamanho e validação de caminhos. Conferir dependências, configuração e políticas atuais. Serializar a ativação, comparar a versão do acervo com a inspecionada e bloquear a troca se houve escrita interveniente.

**Experiência e contrato** · Apresentar conteúdo, ausências, incompatibilidades, custos de reconstrução e exclusões divergentes antes de ativar. Requerer escolha explícita de reconciliação. Manter trabalhos restaurados suspensos até revalidação. Oferecer download de um documento autorizado com o pacote de origem.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `backup_invalid` | Rejeitar a cópia e identificar o item incompatível | `errors.backup_invalid` |
| `restore_conflict` | Preservar o acervo atual e solicitar nova conferência | `errors.restore_conflict` |

## Risks / Trade-offs

Risco crítico de perda de dados ou de reativação de conteúdo excluído. Exigir reconciliação de divergências e manter o estado anterior até concluir a validação.

## Evidência por requisito

Restaurar os dois tipos em diretórios temporários limpos e comparar IDs, fontes e revisões. Injetar falhas na troca, procurar credenciais fictícias na saída e verificar que o simulador de cobrança não recebeu chamadas.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-OPS-03 | Cópia completa em ambiente limpo | Cópia compacta, Manifesto corrompido, Credencial ausente, Exclusão posterior, Edição durante a conferência |
| REQ-BACKUP-01 | Documento composto | Documento isolado, Permissão retirada |
