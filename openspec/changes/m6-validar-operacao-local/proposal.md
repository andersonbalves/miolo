# Proposal

## Why

O usuário precisa comprovar que o acervo continua utilizável sem internet e que a instalação, a recuperação e as medições são reproduzíveis nas duas plataformas.

## What Changes

- Operar sem conexão externa (REQ-OPS-01).
- Proteger credenciais e destinos (REQ-OPS-04).
- Reproduzir instalação e medições locais (REQ-OPS-05).

Fora do escopo desta mudança ficam a distribuição de modelos, a hospedagem de serviços e a garantia de latência em hardware desconhecido.

## Capabilities

### New Capabilities

- `operations/local-readiness`: Verificar operação offline, proteção de segredos e reprodutibilidade de instalação, restauração e avaliação local em Windows e Linux.

### Modified Capabilities

Nenhuma.

## Impact

**M6** · Risco alto de saída involuntária de conteúdo ou de uma medição enganosa. Observar o tráfego e registrar a configuração de cada ensaio.

**Dependências** · [m5-responder-com-fontes](../m5-responder-com-fontes/proposal.md), [m5-comparar-estrategias](../m5-comparar-estrategias/proposal.md), [m6-acompanhar-consumo](../m6-acompanhar-consumo/proposal.md) e [m6-restaurar-acervo](../m6-restaurar-acervo/proposal.md).

**Áreas** · OPS. Consulte os critérios no [plano do produto](../../../docs/miolo-specification.md#12-critérios-de-aceite-por-marco).

A suíte externa prepara uma instalação isolada, observa conexões e injeta credenciais fictícias e entradas adversas. Cada execução tem seu diretório e dados sintéticos. Os serviços usam as mesmas políticas de produção. A repetição não modifica o acervo pessoal.
