# Design

## Context

M4 · [m3-assistir-indexacao](../m3-assistir-indexacao/proposal.md) e [m3-reconstruir-indices](../m3-reconstruir-indices/proposal.md).

Uma interface compatível com chat pode não oferecer visão ou embeddings. Uma biblioteca local também pode proibir destinos disponíveis para outras bibliotecas.

## Goals / Non-Goals

Resolver modelos intercambiáveis por capacidade, perfil e operação, respeitando os limites administrativos, a privacidade da biblioteca e as permissões do cliente.

Limites desta entrega — cadastro de endpoints e chaves no painel, escrita MCP e troca dinâmica do espaço vetorial de produção.

## Decisions

O registro descreve capacidades por modelo, versão, finalidade e limites. Combinar padrões, associação da biblioteca e escolha autorizada do usuário. A interseção de permissões prevalece sobre a preferência. Separar configuração administrativa de perfis pessoais permite mudar modelo sem reinício.

### Fluxo e responsabilidade das camadas

```mermaid
flowchart TD
    A["E · Ler modelos e identidade"] --> B["P · Interseccionar limites e permissões"]
    B --> C{"D · Operação elegível?"}
    C -->|Não| F["F · capability_denied"]
    C -->|Sim| D["E · Executar adaptador autorizado"]
    D -->|Falha| G["F · invalid_provider_response"]
    D -->|Resposta| H["P · Validar e sanitizar resposta"]
    H --> I{"D · Saída válida para a operação?"}
    I -->|Sim| J["P · Entregar resultado"]
    I -->|Não| G
    G --> K{"D · Apenas reordenação opcional?"}
    K -->|Sim| L["P · Preservar fusão com aviso"]
    K -->|Não| M["F · Impedir uso da saída"]
```

Destino previsto do fluxo em Rust — `back/crates/application/src/inference/flows/model_access/flow.mmd`.

**Servidor e integrações** · Implementar adaptadores Gemini, ONNX para embedding e reranking e protocolo compatível com OpenAI. Testar texto, saída estruturada, visão, vetorização e reordenação separadamente. Limitar repetições transitórias com espera informada pelo provedor. Não repetir lotes confirmados.

**Experiência e contrato** · Painel permite descoberta quando suportada, amostra sintética explicitamente autorizada, seleção por operação e perfis personalizados. O MCP aceita credenciais independentes com descoberta, busca e leituras de trecho, documento e recurso separáveis. Avisar que o cliente pode repassar o resultado.

### Falhas observáveis

| Código | Resultado | Mensagem no painel, se aplicável |
|---|---|---|
| `capability_denied` | Ocultar o recurso ou bloquear destino sem ampliar o escopo | `errors.capability_denied` |
| `invalid_provider_response` | Recusar a saída e avisar sobre recuperação autorizada | `errors.invalid_provider_response` |

## Risks / Trade-offs

Risco crítico de envio indevido por fallback. Revalidar destino, operação e identidade antes de cada efeito e na entrega. Não confiar em capacidades inferidas a partir do nome comercial.

## Evidência por requisito

Usar servidores falsos com registro de payloads por capacidade e identidades MCP disjuntas. Verificar matriz de permissões, timeouts, cotas, falhas de autenticação e reordenação inválida.

| Requisito | Primeiro caso que deve falhar | Evidência adicional |
|---|---|---|
| REQ-RET-02 | Busca mista | Reordenação incompatível, Descoberta restrita, Acesso revogado |
| REQ-RET-03 | Outra finalidade | Falha transitória, Saída defeituosa, Lote parcial de vetores, Troca em tempo de execução, Erro permanente |
| REQ-MODEL-01 | Novo perfil | Permissão retirada, Teste de capacidade |
