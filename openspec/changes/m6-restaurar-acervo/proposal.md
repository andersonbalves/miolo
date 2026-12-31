# Proposal

## Why

Um acervo precisa sobreviver à troca de máquina. Recriar todos os índices pode custar caro e uma restauração incompleta pode apagar trabalho recente.

## What Changes

- Recuperar o acervo com segurança (REQ-OPS-03).
- Exportar uma origem selecionada (REQ-BACKUP-01).

Fora do escopo desta mudança ficam a sincronização contínua entre dispositivos e o armazenamento remoto gerenciado.

## Capabilities

### New Capabilities

- `operations/backup`: Permitir backup completo ou compacto, restauração validada em área isolada e exportação individual com a origem do documento.

### Modified Capabilities

Nenhuma.

## Impact

**M6** · Risco crítico de perda de dados ou de reativação de conteúdo excluído. Exigir reconciliação de divergências e manter o estado anterior até concluir a validação.

**Dependências** · [m2-gerenciar-revisoes](../m2-gerenciar-revisoes/proposal.md), [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md) e [m6-acompanhar-consumo](../m6-acompanhar-consumo/proposal.md).

**Áreas** · OPS, BACKUP. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

O escritor coordena a captura com a coleta de lixo. Extrair em destino isolado com limites de tamanho e validação de caminhos. Conferir dependências, configuração e políticas atuais. Serializar a ativação, comparar a versão do acervo com a inspecionada e bloquear a troca se houve escrita interveniente.
