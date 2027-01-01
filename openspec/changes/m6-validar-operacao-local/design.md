# Design

## Context

M6 · [m5-responder-com-fontes](../m5-responder-com-fontes/proposal.md), [m5-comparar-estrategias](../m5-comparar-estrategias/proposal.md), [m6-acompanhar-consumo](../m6-acompanhar-consumo/proposal.md) e [m6-restaurar-acervo](../m6-restaurar-acervo/proposal.md).

O usuário precisa comprovar que o acervo continua utilizável sem internet e que a instalação, a recuperação e as medições são reproduzíveis nas duas plataformas.

## Goals / Non-Goals

Verificar operação offline, proteção de segredos e reprodutibilidade de instalação, restauração e avaliação local em Windows e Linux.

Limites desta entrega — a distribuição de modelos, a hospedagem de serviços e a garantia de latência em hardware desconhecido.

## Decisions

Executar os fluxos existentes com rede externa bloqueada e serviços locais permitidos. Comparar a recuperação antes e depois da ordenação com corpus fixo. Planejar ensaios de 1.000 a 10.000 documentos e 100 mil a 5 milhões de chunks, registrando o volume atingido e as limitações sem prometer capacidade. Medir busca exata antes de adotar ANN. Usar 30 perguntas em português como amostra inicial, incluindo paráfrases, termos exatos, conteúdo em inglês, filtros raros e casos sem evidência.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Preparar ambiente local"] --> B["P · Conferir dependências"]
    B --> C{"D · Perfil local disponível?"}
    C -->|Não| F["F · local_model_missing"]
    C -->|Sim| D["E · Exercitar importação e consulta"]
    D -->|Falha| G["F · local_check_failed"]
    D -->|Sucesso| H["P · Comparar evidências e medidas"]
```

O diagrama representa um ensaio externo dos fluxos existentes. Documentá-lo no guia de avaliação. A suíte não cria um fluxo de aplicação próprio nem exige um novo `flow.mmd` em Rust.

**Servidor e integrações** · A suíte externa prepara uma instalação isolada, observa conexões e injeta credenciais fictícias e entradas adversas. Cada execução tem seu diretório e dados sintéticos. Os serviços usam as mesmas políticas de produção. A repetição não modifica o acervo pessoal.

**Experiência e contrato** · Exercitar painel nos dois idiomas e clientes MCP. Documentar pré-requisitos, modelos já instalados, comandos locais, resultados, limites medidos e passos de recuperação. A execução padrão usa simuladores. Separar ensaios de carga e contratos reais autorizados.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `local_model_missing` | Indicar o modelo ausente sem acessar serviços externos | `errors.local_model_missing` |
| `local_check_failed` | Registrar etapa e diagnóstico sem dados sensíveis | Diagnóstico do ensaio local |

## Risks / Trade-offs

Risco alto de saída involuntária de conteúdo ou de uma medição enganosa. Observar o tráfego e registrar a configuração de cada ensaio.

## Evidência por requisito

Repetir em Windows e Linux com rede externa bloqueada. Conferir destinos, relatórios, citações e credenciais sintéticas. Registrar hardware, versões, tamanho do corpus e configuração das séries frias e aquecidas.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-OPS-01 | Acervo offline | Geração local, Modelo indisponível |
| REQ-OPS-04 | Rotação de chave | Diagnóstico de falha, Arquivo malicioso, Instrução embutida |
| REQ-OPS-05 | Máquina limpa | Avaliação comparável, Carga documentada, Painel nativo e no container |
