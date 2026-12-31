# Miolo — Especificação funcional e técnica v1.0

**Estado** · Refinamento concluído, documento em validação.

**Base** · Proposta v0.5 e decisões da entrevista de refinamento.

**Entrega** · M1 é a primeira versão utilizável. M6 conclui o MVP.

[Marcos](#2-marcos-e-dependências) · [Configuração e privacidade](#5-configuração-modelos-e-privacidade) · [Importação](#6-da-importação-à-prévia) · [Busca e respostas](#8-search-ask-e-playground) · [Aceite](#12-critérios-de-aceite-por-marco) · [Pendências](#o-que-falta-validar) · [Roadmap](#14-roadmap)

O Miolo ajuda você a reencontrar, nos seus documentos, o trecho que responde à sua pergunta. O nome vem do **miolo do livro**, o conjunto de páginas entre as capas onde o leitor encontra o texto, as ilustrações e as ideias da obra.

Preservar o nome em todos os idiomas e incluir essa origem no README e na introdução da documentação. Na versão em inglês, usar o texto acordado.

> **Why Miolo?** In Portuguese, *miolo* is the word for the pages between a book’s covers. That’s where the reader finds the text, illustrations, and ideas. Miolo helps you find the passage in your documents that answers your question.

## 1. O que o produto entrega

Uma pessoa administra seu acervo pelo navegador e o consulta pelo painel ou por clientes MCP locais. Pode conferir a fonte de cada evidência, experimentar estratégias de recuperação sem alterar a busca em produção e decidir quais conteúdos podem sair da máquina.

**Cenário de referência.** Importe dois manuais do mesmo produto, de 2023 e 2026. Pesquise “Como redefino a senha?” com o filtro de ano igual a 2026. Confira a página ou seção citada. Repita pelo MCP com o mesmo escopo e permissões. Substitua o manual de 2026 mantendo seus metadados. Se a substituição falhar, a versão anterior continua disponível. Em Ask, uma resposta fundamentada deve citar apenas evidências elegíveis. Se elas forem insuficientes, o usuário deve saber o que ficou sem resposta.

O cenário se completa ao longo dos marcos. M1 já permite importar, pesquisar e conferir a mesma evidência pelo painel e pelo MCP. Os filtros personalizados e a substituição entram em M2. Ask entra em M5.

### Como ler esta especificação

- **Decisões** descrevem o escopo acordado para o MVP. Os critérios `REQ-*` permitem acompanhar o aceite por marco.
- **Propostas** são pontos de partida para desenho ou medição. Incluem nomes de rotas, campos de configuração, parâmetros numéricos e bibliotecas candidatas.
- **Pendências** indicam o que precisa de evidência técnica ou decisão posterior. O [roadmap](#14-roadmap) preserva objetivos fora do MVP.

O [índice das propostas OpenSpec](openspec-mvp.md) reúne os requisitos, cenários, desenhos e tarefas por marco e capacidade. As especificações consolidadas em `openspec/specs/` serão a referência normativa das capacidades entregues.

## 2. Marcos e dependências

| Marco | Entrega verificável | Do que depende |
|---|---|---|
| M0 · Fundação | Monorepo, FCIS, Docker, automação, i18n e provas de extração, LanceDB, Gemini e ONNX. Medir memória e validar publicação sob falhas. | Amostras por formato, ambiente de testes e versões candidatas. |
| M1 · Primeiro uso | Criar biblioteca, importar PDF, DOCX, MD ou TXT, acompanhar trabalho, pesquisar com Gemini, BM25 e RRF e conferir a fonte no painel e via MCP HTTP ou STDIO. | M0, configuração externa, autenticação local e autorização de envio. |
| M2 · Acervo | Diretórios, ZIP, organização, filtros tipados, edições em lote, revisões, deduplicação e fila com recuperação. | Identidade, origem, trabalhos e publicação de M1. |
| M3 · Indexação avançada | Todas as estratégias de segmentação, relações pai-filho, processamento visual, Advisor, personalizações, atualização incremental e Blue/Green. | Document IR, revisões e metadados de M2. |
| M4 · Recuperação avançada | Busca federada, ONNX, APIs compatíveis com OpenAI, seleção dinâmica, políticas granulares, expansão de contexto e ordenação avançada. | Índices por biblioteca, relações entre blocos e contratos de provedores de M1 a M3. |
| M5 · Ask e Playground | Respostas com citações, modos de contexto, comparação de perfis e de segmentação, índices temporários e avaliação. | Recuperação autorizada e modelos de M4. |
| M6 · Operação e entrega | Custos, armazenamento, backups, restauração, operação offline, carga, resiliência, revisão de segurança, Windows, Linux e documentação. | Fluxos anteriores integrados e perfis locais instalados. |

Os marcos são cumulativos. Autorização, proteção de dados, acessibilidade, i18n, diagnóstico e testes acompanham cada fluxo desde sua introdução. A primeira integração remota já precisa informar o destino e exigir autorização. M4 amplia a granularidade das políticas e M6 consolida o acompanhamento de custos.

## 3. Arquitetura e operação local

```text
Browser --> React UI --> HTTP API -----------+
                                             |
MCP client --> Streamable HTTP --------------+--> Rust application flows
                                             |          |
MCP client --> STDIO bridge --> HTTP MCP ----+          +--> LanceDB
                                                        +--> Managed files
                                                        +--> Persistent jobs
                                                        +--> Local models
                                                        +--> Authorized APIs
```

- **Instalação pessoal.** Um administrador, vários clientes MCP. Painel, API e MCP acessíveis apenas em loopback. Docker com configuração montada e volume persistente. Publicar a porta somente no loopback do host. O acesso local admite chamadas de saída autorizadas.
- **Servidor Rust.** Hospeda a interface estática, API, MCP e fila. É o único processo que abre a base no MVP. O adaptador STDIO encaminha chamadas ao servidor em execução. Logs do adaptador vão para stderr.
- **Armazenamento.** LanceDB é o único banco. Catálogo, trabalhos, revisões, associações, preferências, registros de processamento e índices ficam sob gestão do servidor. Originais, recursos e representações intermediárias podem residir no volume gerenciado, referenciados por IDs. Caminhos da base e dos arquivos são configuráveis.
- **Monorepo.** Cargo Workspace por camadas, pnpm, React, TypeScript, Vite e Taskfile. O núcleo de domínio não depende de banco, rede, relógio, UI ou SDK de provedor. A aplicação orquestra fluxos. Adaptadores executam efeitos. Servidor e CLI compõem as dependências. O carregador de configuração é reutilizável fora do Docker.
- **FCIS no painel.** Transições e validações de UX são funções puras. React, HTTP, eventos, cancelamento e tradução ficam nas bordas. Uma resposta atrasada não pode substituir uma prévia mais recente. O servidor revalida autorização, impacto e versão antes de gravar.

## 4. Bibliotecas, coleções e documentos

A biblioteca delimita políticas, perfis, esquema disponível e espaço vetorial ativo. A coleção reúne documentos da mesma biblioteca sem duplicar arquivos ou vetores. A busca federada permite consultar várias bibliotecas preservando seu isolamento.

| Entidade | Regra |
|---|---|
| Biblioteca | Cada documento pertence a uma biblioteca. A biblioteca herda padrões globais e pode selecionar perfis autorizados. |
| Pasta | Organização hierárquica. Cada documento pode estar em uma pasta. Mover um documento preserva seu ID. |
| Coleção manual | Associação explícita de muitos documentos a muitas coleções. Excluir a coleção preserva os documentos. |
| Coleção inteligente | Filtro salvo sobre o catálogo. Uma mudança de metadados atualiza a participação sem recalcular embeddings. |
| Categoria e tags | Até uma categoria principal hierárquica e várias tags. Permitir filtros por descendentes e por qualquer ou todas as tags selecionadas. |
| Template | Até um por documento. Templates globais podem ser habilitados em várias bibliotecas. Templates locais pertencem a uma só. |
| Documento | Identidade lógica, título, classificação, metadados, perfil desejado, sobrescritas e revisão ativa. Pode reunir vários arquivos. |
| Revisão | Versão do conteúdo com originais, hashes, referências ao Document IR e histórico de processamento. |
| Geração | Versão do índice de uma biblioteca com assinatura, estado e cobertura de revisões. Uma geração ativa por biblioteca. |
| Evidência | Trecho ou recurso com biblioteca, documento, revisão, geração, localização verificável e procedência. |

### Experiência no painel

No primeiro uso, oferecer criação de biblioteca, indicação do perfil efetivo e importação. Mostrar contagens de documentos ativos, pesquisa por título, ordenação, paginação, filtros e seleção em lote. A listagem deve distinguir documentos em preparação, disponíveis, em atualização e com falha.

Nos detalhes, exibir origem, texto extraído, seções, páginas disponíveis, recursos, chunks, sobreposição, tokens, revisão vigente e última indexação bem-sucedida. Oferecer edição de metadados, substituição, reindexação, histórico e remoção. Mostrar avisos de extração e corte perto do conteúdo afetado. O fluxo de busca deve permitir abrir o trecho no contexto e copiar sua referência.

### Metadados e filtros

Separar campos de sistema, como identificadores, MIME, hash, tamanho, datas e contagens, dos campos comuns editáveis, como título, descrição, resumo, autores, idioma, publicação e URL. Templates acrescentam campos tipados com ID estável, rótulo, obrigatoriedade, valor padrão, validação e capacidade de filtro.

Tipos propostos incluem texto curto e longo, inteiro, decimal, booleano, data, enumeração, multisseleção, URL e lista de textos. Renomear um rótulo preserva referências. Antes de alterar tipos ou remover opções em uso, mostrar impacto e validar migração ou remapeamento. Edições em lote exigem prévia e nova validação se os dados mudarem.

Usar AND entre campos e OR entre valores por padrão. Oferecer igualdade, listas, intervalos inclusivos, operadores para conjuntos e teste de ausência conforme o tipo. Ausência não satisfaz comparações comuns. Sem filtros, não há restrição adicional. Uma lista vazia dentro de um operador de inclusão é inválida.

Na busca federada, usar a identidade dos campos compartilhados. Dois campos locais chamados “ano” não são automaticamente equivalentes. A interface deve indicar o alcance de cada filtro. A semântica de combinações ambíguas deve ser definida no contrato de busca antes de M4.

## 5. Configuração, modelos e privacidade

### Autoridade sobre cada escolha

| Origem | Responsabilidade |
|---|---|
| Arquivo, ambiente e secrets | Conexões, credenciais, endpoints, caminhos, modelos autorizados, perfis predefinidos, políticas, limites e parâmetros editáveis. |
| LanceDB | Associações, perfis personalizados, preferências, escolhas por documento e registro sanitizado do processamento realizado. |
| Operação atual | Escopo, filtros, modelo e opções autorizadas para a solicitação. Não altera padrões sem ação explícita. |

O painel exibe valores efetivos, origem de cada parâmetro público, disponibilidade e impacto de mudanças. Pode descobrir modelos quando suportado, testar capacidades com dados sintéticos e salvar preferências permitidas. Cadastro de provedores, credenciais e endpoints permanece externo. As mesmas restrições valem para HTTP e MCP.

**Proposta de carregamento.** TOML versionado opcional, indicado por `RAG_CONFIG_FILE`. Aplicar padrões internos, arquivo e variáveis `RAG__` nessa ordem. Aceitar ambiente e secrets sem arquivo. Ler a configuração administrativa na inicialização. Resolver caminhos relativos à pasta do arquivo ou ao diretório de trabalho quando não houver arquivo. Validar entradas, permissões e referências antes de abrir a base. Um erro no caminho configurado não pode criar outra base silenciosamente.

Se o arquivo declarado estiver ilegível, um perfil referenciado não existir ou uma chave reservada for desconhecida, interromper a inicialização e indicar campo e origem sem expor valores sensíveis. Um perfil salvo pelo usuário que perdeu autorização deve ficar indisponível até revisão, sem substituir o destino de inferência por conta própria.

Aceitar credenciais diretas no servidor ou por arquivo de secret. Preferir `api_key_file`. Rejeitar a combinação ambígua com `api_key` após resolver as fontes. Expor apenas campos públicos. Nunca registrar segredos em banco, respostas, snapshots de UI, logs, métricas, assinaturas ou backups.

### Perfis e capacidades

| Perfil | Finalidade | Quando resolver |
|---|---|---|
| Indexing | Extração, estrutura, segmentação, processamento visual, embedding e índices. | Importação, substituição e reindexação. |
| Retrieval | Ramos de busca, transformação, fusão, reranking, diversidade e contexto. | A cada consulta. |
| Generation | Modelo, parâmetros, fundamento documental e citações. | A cada resposta. |
| Advisor | Estratégia de análise, modelo e campos que podem receber sugestões. | Quando solicitado pelo usuário. |
| Privacy | Operações, provedores externos e exposição via MCP permitidos. | Antes de cada efeito e da entrega dos resultados. |

Resolver padrões globais, perfil e associação da biblioteca, depois a escolha permitida do documento ou da operação. Políticas e limites administrativos sempre se aplicam. Guardar separadamente as sobrescritas desejadas e a configuração efetivamente aplicada. Mostrar quais valores foram herdados, editados, sugeridos ou sugeridos e depois alterados.

**Provedores do MVP.** Gemini via Google AI Studio para o embedding padrão, geração, Advisor e visão. Gemini Embedding 2 é o candidato inicial. ONNX local para embeddings e reranking, OCR local e adaptador compatível com OpenAI para inferência conforme as capacidades verificadas. Identificar separadamente geração, visão, saída estruturada, embedding textual ou multimodal e reranking. Uma API de chat não implica suporte às demais operações.

Trocar entre modelos autorizados de geração, Advisor, visão e reranking sem reiniciar o servidor. Trocar o modelo de visão afeta novos processamentos. Regenerar conteúdo antigo exige ação explícita. A biblioteca pode substituir o embedding padrão global. Documentos não podem escolher outro espaço vetorial de produção. A seção 7 define a migração.

### Isolamento e busca federada

As políticas da biblioteca controlam individualmente o envio de dados para embedding, reranking, geração, Advisor, visão e OCR, além da lista de provedores e do acesso MCP. Há suporte a processamento híbrido, restrito e estritamente local. No modo estritamente local, bloquear inferência externa, download automático e telemetria. Permitir provisionar modelos fora do serviço.

Em uma consulta mista, resolver identidade, escopo e autorização **antes** de transformar a pergunta ou enviar conteúdo. Executar cada recuperação nos limites da biblioteca, fundir localmente e aplicar às etapas compartilhadas as restrições de todas as evidências envolvidas. Se um reranker remoto for proibido, usar alternativa local autorizada ou devolver a ordem da fusão com aviso. Se não houver gerador autorizado, manter as evidências acessíveis e explicar a limitação. Nunca migrar silenciosamente para um serviço externo.

O cliente MCP pode repassar conteúdo a terceiros. Tornar esse limite visível na configuração. Restringir descoberta e leitura por credencial, operação, biblioteca e coleção. Uma autorização de cliente nunca amplia a política da biblioteca.

## 6. Da importação à prévia

```text
Select --> Inspect --> Review selection --> Upload --> Extract --> Document IR
                                                                     |
                       Review suggestions <-- Optional Advisor <-----+
                                |                                    |
                                v                                    v
                   Confirm processing settings <---------------------+
                                |
                Enrich --> Chunk --> Preview --> Index --> Validate --> Publish
```

### Seleção e armazenamento

1. O usuário escolhe arquivos, arrasta itens ou seleciona uma pasta local pelo navegador. Ler recursivamente e preservar caminhos relativos. Isso independe de montar diretórios adicionais, alterar o TOML ou reiniciar o serviço.
2. Mostrar contagens, tamanho, formatos ignorados e seleção de destino. Por padrão, criar um documento por arquivo suportado. Cada ZIP é um documento composto. Uma pasta pode, por escolha explícita, virar um documento único. Imagens referenciadas são recursos do conteúdo.
3. Transferir em lotes com progresso, cancelamento e repetição de falhas. Distinguir transferência ainda dependente do navegador de processamento já aceito pelo servidor. Após o recebimento completo, o trabalho pode continuar com o painel fechado.
4. Validar no servidor o formato real, limites e caminhos. Manter cópias privadas gerenciadas. Nunca gravar fora do destino autorizado nem apagar a origem do usuário. Limitar expansão de ZIP e DOCX, quantidade de entradas, profundidade, páginas, tempo e memória. Recusar caminhos que escapem do pacote. Não executar macros, scripts ou instruções de documentos.
5. Detectar conteúdo idêntico por hash dentro da biblioteca. Oferecer abrir o documento ou editar metadados. Mesmo nome com conteúdo diferente exige escolher entre novo documento e substituição. A mesma fonte pode existir em bibliotecas independentes.

### Representação intermediária

O **Document IR** é uma representação persistente e versionada, independente do extrator e do renderizador. Preservar a ordem de leitura, hierarquia, formatação inline, listas, tabelas, código e linguagem, links internos, legendas e referências a recursos quando disponíveis. Blocos têm IDs estáveis dentro da revisão. Um chunk aponta para os blocos e intervalos dos quais foi derivado.

Em um pacote, resolver referências relativas sob sua raiz, sinalizar arquivos ausentes e preservar o caminho de origem. Usar seção e linhas quando conhecidas, página real em PDF ou seção e parágrafo em DOCX. Não fabricar paginação. A inspeção de trechos entra no MVP. O leitor universal fica no roadmap.

Separar texto original, texto extraído via OCR, descrições geradas e sugestões. Preservar a imagem original e cada ocorrência no documento. Indexar legenda, texto alternativo e contexto. Conforme perfil e capacidade, aplicar OCR, descrição visual e embeddings multimodais. Reutilizar derivados compatíveis de imagens repetidas. Permitir excluir elementos decorativos da recuperação. Uma imagem citada deve remeter ao recurso original. Um documento sem texto recuperável deve indicar necessidade de OCR ou falha de extração.

### Indexing Advisor

Na importação ou reindexação, o usuário pode solicitar análise integral, por amostragem ou adaptativa, com a última como padrão. Informar destino, conteúdo selecionado e estimativa de custo quando disponível antes do envio. O agente recebe apenas dados permitidos, estrutura, estatísticas, esquema, opções e limites relevantes.

Validar a resposta estruturada no backend. Mostrar valor atual, sugestão e justificativa para perfil compatível, extração, segmentação, imagens, template, metadados, categoria, tags e resumo. Exibir a evidência de metadados quando disponível. Permitir aceitar, editar ou recusar cada sugestão e aplicar decisões em lote. Mudanças de vocabulário ou esquema exigem confirmação própria.

Aplicar sugestões atualiza o rascunho. A confirmação de indexação é separada. Se houver mudança na extração, refazer as etapas afetadas antes de apresentar a nova prévia. O agente não tem acesso de escrita ao acervo. Uma falha da análise permite prosseguir manualmente.

### Segmentação e contexto

| Estratégia | Comportamento esperado |
|---|---|
| `fixed_size` | Janelas de tokens com tamanho e sobreposição validados. |
| `recursive` | Divisão progressiva por unidades menores até respeitar o limite. |
| `structure_aware` | Preservar seções, tabelas e código quando couberem. Usar divisão recursiva para blocos grandes. |
| `semantic` | Agrupar por mudança de assunto com limites de tamanho, limiar e custo de inferência explícitos. |
| Parent-Child Retrieval | Indexar unidades menores e guardar vínculos com seu contexto pai. Combinar com as estratégias compatíveis. |

A prévia exibe limites no texto, sobreposição, contagens e fragmentação. Reservar tokens para instruções e tokens especiais. Exigir `0 <= overlap_tokens < size_tokens`. Expor cortes ou limitações de entrada. Alterar a expansão no momento da busca aproveita relações existentes, sem recalcular vetores.

## 7. Consistência, revisões e Blue/Green

**Substituir** muda o conteúdo do mesmo documento e preserva seus metadados. **Reindexar** reaplica a configuração ao conteúdo armazenado. **Restaurar uma revisão** cria uma nova revisão ativa após validação, preservando o histórico. **Trocar a geração** substitui o índice de uma biblioteca.

### Publicação e falhas

1. Registrar trabalho persistente com operação, alvo, conteúdo, perfil, versão esperada, progresso, tentativas e erros sanitizados. Usar chaves idempotentes e IDs determinísticos para repetir etapas sem duplicar resultados válidos.
2. Preparar a revisão fora da visibilidade das consultas. Validar integridade, contagens, ordem, dimensões, valores finitos e visibilidade nos ramos lexical e vetorial aplicáveis. Conferir também dados ainda não incluídos em índices otimizados.
3. Com escritor único, conferir a versão esperada e trocar a referência ativa em uma operação cuja garantia será comprovada em M0. Não pressupor transações entre tabelas. Na reinicialização, reconciliar trabalhos e órfãos com as referências publicadas.
4. Exibir separadamente a revisão consultável e a atualização em curso. Oferecer cancelamento cooperativo e repetição por arquivo. Erro ou cancelamento antes da publicação preserva o estado anterior.
5. Remover exige confirmação e informa documentos, trechos e cópias atingidos. Invalidar imediatamente a visibilidade, inclusive em buscas em curso e leituras por ID. Retirar associações e impedir que trabalhos concorrentes reativem o documento. A limpeza física de versões, recursos e caches pode ser posterior e deve ter estado visível.

### Migração do índice

Guardar uma assinatura do espaço vetorial com modelo e revisão, dimensão, normalização, tokenizer, instruções de documento e consulta, identidade do espaço e versão relevante do adaptador. Registrar separadamente extrator e segmentação. Dimensões iguais não demonstram compatibilidade.

| Mudança | Impacto |
|---|---|
| Modelo, revisão incompatível, dimensão ou transformação vetorial | Construir nova geração. Uma troca de endpoint exige demonstrar equivalência ou reconstruir. |
| Extração, OCR, descrição ou segmentação | Reprocessar documentos e derivados afetados, reutilizando artefatos compatíveis. |
| Tokenização lexical, stemming, posições ou stopwords | Reconstruir o índice textual afetado. |
| Chave, lote, paralelismo ou timeout | Aplicar nas próximas operações, sem recalcular embeddings. |
| Filtros, classificação, top K, fusão, reranking ou geração de respostas | Atualizar catálogo ou consulta. Sem reindexação vetorial. |

Na migração Blue/Green, estimar espaço e custo antes de iniciar. Construir a candidata isoladamente. Manter buscas na geração ativa enquanto seu modelo estiver disponível e autorizado. Se estiver indisponível, permitir BM25 isolado somente quando habilitado e sinalizado. Proibir vetores de consulta de outro espaço.

Fixar a geração de cada biblioteca por consulta. Durante a reconstrução, enfileirar alterações concorrentes de conteúdo da biblioteca, permitir edições puramente cadastrais e dar prioridade a exclusões. Revalidar cobertura e exclusões antes de promover. Liberar dados antigos após leitores em andamento. Permitir rollback apenas para uma geração íntegra, autorizada e consistente com as revisões atuais.

Manter retenção configurável de revisões por quantidade e idade. A revisão ativa é protegida. Preservar o necessário para restauração sem exigir todos os embeddings históricos. Retenção de gerações antigas é independente do histórico documental.

## 8. Search, Ask e Playground

### Search

Pesquisar no conteúdo é uma operação distinta da busca por título no catálogo. A consulta pode selecionar um ou vários documentos, coleções, bibliotecas ou todo o acervo autorizado. Resolver coleções inteligentes e remover duplicidade de participação. Preservar as mesmas regras em HTTP e MCP.

1. Validar consulta, limites, perfil, filtros e escopo permitido. Resolver revisões ativas, políticas e geração por biblioteca. Conjunto elegível vazio encerra a busca.
2. Opcionalmente reformular, gerar múltiplas consultas ou traduzir. Transformações por LLM ficam desligadas por padrão e respeitam as permissões de envio.
3. Aplicar os filtros de elegibilidade **antes do top K** em cada ramo. Não aceitar SQL de clientes. Executar BM25, busca vetorial ou ambas. Em BM25 puro não chamar o embedder. Compartilhar o embedding da pergunta apenas entre espaços compatíveis quando as políticas permitirem.
4. Fundir por RRF ou Weighted RRF. Cada posição começa em 1 e contribui com `weight / (k + rank)`. Usar peso 1 no RRF simples e zero para ausência. Preservar a ordem de uma lista única e desempatar de forma determinística. Não comparar diretamente scores de espaços vetoriais distintos.
5. Deduplicar, reordenar candidatos e aplicar, conforme perfil, remoção por similaridade, limite por documento e diversidade por MMR. Validar IDs retornados pelo reranker. Em falha, preservar a ordem da fusão e exibir aviso.
6. Expandir por vizinhos, pai, seção ou estratégia adaptativa, ou entregar somente o trecho. Respeitar a revisão, eliminar sobreposição, aplicar orçamento de tokens e sinalizar cortes. Revalidar permissões e exclusões antes da resposta.

Cada evidência inclui texto ou referência de recurso, IDs, título, localizador disponível, avisos e identificação da geração. O diagnóstico exibe perfis, filtros efetivos, posições por etapa, tempos e quantidade de candidatos. Uma pontuação de ranking não é uma probabilidade.

### Ask

Permitir partir de uma busca ou de uma pergunta independente. O usuário escolhe contexto automático, manual ou híbrido. No último, as evidências fixadas são complementadas pela recuperação. Revalidar os itens manuais e respeitar limites de contexto e privacidade. Um trecho selecionado é dado de referência, nunca uma instrução ao sistema.

- **Grounded**, padrão. Responder somente com base nas evidências. Permitir resposta parcial indicando as lacunas. Sem fundamento suficiente, informar a insuficiência.
- **Augmented**, opcional por perfil ou consulta. Distinguir explicitamente o conteúdo fundamentado no acervo do conhecimento complementar do modelo. Não atribuir referências documentais ao complemento.

Validar IDs de citações contra as evidências entregues ao modelo. Referência inválida não pode aparecer como verificada. Permitir abrir a fonte e o contexto. Medir separadamente se a afirmação é sustentada pelo trecho. A existência do ID por si só não prova fidelidade.

### Playground

Comparar perfis na mesma geração, pergunta, filtros e escopo. Quando a segmentação exigir índices distintos, selecionar uma amostra comum de revisões e criar índices experimentais temporários, isolados da produção. Identificar as diferenças, estimar custos antes da execução, permitir descarte e aplicar expiração.

Exibir lado a lado os limites e a distribuição de tokens dos chunks, quebras de estruturas, resultados, posições por etapa, latência e consumo. Permitir marcar relevância e salvar parâmetros autorizados como perfil. Salvar um perfil não promove o índice experimental nem inicia uma reconstrução paga.

## 9. Contratos de acesso

O painel e os adaptadores MCP chamam os mesmos fluxos do servidor. A tabela propõe nomes de contratos a detalhar nas mudanças OpenSpec. O prefixo HTTP proposto é `/api/v1`.

| Intenção | Painel e HTTP | MCP no MVP |
|---|---|---|
| Descobrir escopo e filtros | Bibliotecas, coleções, templates e esquemas | `list_libraries`, `list_collections`, `describe_library`, `describe_collection` |
| Importar, substituir, editar, remover e restaurar | Documentos, revisões, upload e edição em lote | Sem escrita |
| Pesquisar evidências | `POST /search` | `search` com o mesmo contrato de domínio |
| Conferir conteúdo | Detalhes, trechos, seções e recursos | `read_chunk`, `read_section` e `read_asset` conforme permissões |
| Gerar resposta e experimentar | `POST /answer`, comparação e índices temporários | Recuperação de evidências para o cliente gerar a resposta |
| Administrar | Trabalhos, perfis, conexões, índices, consumo e backup | Sem operações administrativas |

Exemplo proposto de pesquisa em uma coleção com filtro por campo compartilhado. Os IDs são ilustrativos.

```json
{
  "scope": { "collection_ids": ["product-manuals"] },
  "query": "Como redefino a senha?",
  "filters": {
    "match": "all",
    "conditions": [
      { "field_id": "publication-year", "operator": "eq", "value": 2026 }
    ]
  },
  "retrieval_profile": "hybrid",
  "limit": 5
}
```

Usar IDs estáveis, paginação por cursor e erros com código, parâmetros seguros, campo opcional e indicação de repetição. Proposta HTTP para trabalhos assíncronos com `202` e ID, conflitos com `409`, validação com `422`, progresso por SSE e consulta periódica como alternativa.

O painel usa autenticação local configurável, sessão, expiração e logout. Validar Host e Origin, proteger alterações contra CSRF e evitar CORS irrestrito. Escapar conteúdo exibido. Não aceitar destinos de rede definidos por documentos ou parâmetros arbitrários de ferramentas.

O MCP usa credenciais próprias e pode começar com um único perfil de leitura. Restringir descoberta, pesquisa, leitura de trechos, documento integral e recursos separadamente. Não divulgar nomes ou contagens de conteúdo sem acesso, caminhos absolutos ou segredos. Limitar volume de retorno e marcar truncamento. Invalidar referências expiradas e impedir acesso a revisões históricas via IDs antigos de busca.

## 10. Operação e recuperação

### Custos e armazenamento

Registrar requisições e tokens por período, provedor, modelo, finalidade e, quando atribuíveis, biblioteca e documento. Separar uso informado pelo provedor de estimativas locais. Exibir reutilização de processamento, preços externos configuráveis e alertas de consumo. Identificar estimativas indisponíveis em vez de exibir custo zero. Uma operação federada compartilhada não deve ser cobrada duas vezes no relatório.

Antes de indexar, reindexar ou analisar com serviços pagos, apresentar o escopo, destino e estimativa disponível. Exigir ação explícita para iniciar o trabalho. Para erros transitórios, limitar tentativas e respeitar a espera indicada pelo provedor. Não repetir automaticamente erros de autenticação, entradas inválidas ou lotes já persistidos.

Exibir uso de disco por originais, recursos, Document IR, vetores, índices, gerações antigas e temporários. Verificar espaço antes de reconstruir. Um erro de capacidade não invalida a geração em uso.

### Backup e restauração

| Operação | Conteúdo e resultado |
|---|---|
| Backup completo | Captura consistente de catálogo, fontes, revisões retidas, IR, recursos, metadados, perfis personalizados, trabalhos, índices e embeddings. Permite reutilização quando compatível. |
| Backup compacto | Preserva fontes, identidade, histórico retido, organização e escolhas necessárias à reconstrução. Informa o que será regenerado e o possível custo. |
| Exportação individual | Permite recuperar o documento selecionado e sua origem, inclusive o pacote quando composto. |
| Restauração | Confere manifesto versionado, integridade, compatibilidade e dependências externas antes de substituir o estado ativo. Mantém o acervo atual em caso de falha. |

Credenciais, secrets e tokens de sessão ficam fora do backup. Revalidar escolhas restauradas contra a configuração e as políticas atuais. Não iniciar processamento pago automaticamente. Uma restauração de revisão ou rollback de índice deve respeitar exclusões posteriores. Para restaurar um backup completo anterior a exclusões, explicitar a diferença e definir a reconciliação antes de permitir a ativação.

## 11. Engenharia, idiomas e qualidade

### Idiomas e interface

Usar inglês em código, nomes de arquivos de código, comentários, testes, logs técnicos, esquemas, migrações, rotas, ferramentas, configuração e códigos de erro. Usar convenções idiomáticas em Rust e TypeScript, tabelas no plural e colunas em `snake_case`. HTTP e MCP usam campos em `snake_case`, timestamps UTC e datas ISO.

O painel nasce em `pt-BR` e `en`. Traduzir também validações, textos vazios, diálogos, progresso, falhas e nomes acessíveis. Preservar conteúdo livre, IDs, filtros e idioma dos documentos. Trocar o idioma não altera a tokenização nem perde rascunhos. Formatar números, datas, tamanhos e plurais pela localidade. Garantir navegação por teclado e atualização de `lang`.

### Desenvolvimento por fluxo

- Planejar mudanças pequenas por capacidade, com vínculo aos requisitos desta visão. Detalhar no OpenSpec os cenários de sucesso, falha, autorização, concorrência e repetição pertinentes a cada mudança.
- Descrever dados, decisões puras, efeitos, saídas de falha e fronteira de consistência no desenho do fluxo. Organizar por camada, domínio e fluxo. Manter `flow.mmd` e rastreabilidade entre requisito, Gherkin e testes junto da implementação.
- Escrever primeiro a evidência que falha, implementar, refatorar e conferir os limites entre camadas. Usar testes unitários, de propriedades, contratos de adaptadores, integração, aceitação externa e navegador.
- A verificação é local. O hook de pre-push executa `task check` para formato, lint, tipos, arquitetura, testes, contratos, i18n, OpenSpec e validação dos cenários. Para comportamento observável, executar também `task acceptance` antes de arquivar. Contratos com serviços reais, avaliação e benchmarks têm execução separada e autorizada.

Usar `cargo test`, Vitest, Playwright com playwright-bdd e verificações de dependência entre camadas. Avaliar proptest, fast-check e React Testing Library conforme os fluxos. Testar persistência em bases descartáveis, simular provedores nas verificações locais padrão e usar os mesmos casos de contrato nos ensaios reais autorizados.

### Avaliação de recuperação

Iniciar com um conjunto versionado de perguntas em português, com referências esperadas por documento e seção, termos exatos, paráfrases, consultas sobre conteúdo em inglês, filtros raros e casos sem resposta. A proposta inicial é de 30 perguntas. Usar dados sintéticos na suíte comum e manter acervos pessoais fora do repositório.

Comparar BM25, vetorial, RRF e RRF com reranking sobre o mesmo corpus. Medir Recall@K e Precision@K, MRR, nDCG, falsos positivos sem evidência, exatidão das citações e fidelidade da resposta. Medir tempos p50/p95 com modelos frios e aquecidos, pico de memória, espaço, ingestão, tokens e custo. Verificar primeiro se a evidência entrou nos candidatos e só então avaliar sua posição final.

## 12. Critérios de aceite por marco

Os cenários abaixo são condições de entrega, ainda sem resultados de execução. Os IDs servem de referência para as mudanças e os testes. Cada marco preserva os comportamentos dos anteriores.

### M0 — Fundação

| ID | Evidência exigida |
|---|---|
| REQ-BASE-01 | Compilar a prova Rust nos alvos Windows e Linux, executar a interface nos dois idiomas e detectar uma dependência de I/O indevida no núcleo em teste de arquitetura. |
| REQ-BASE-02 | Obter configuração efetiva equivalente no Docker e fora dele. Exercitar somente ambiente, precedência, segredo ausente, chave ambígua, caminho inválido e modelo local sem rede. |
| REQ-BASE-03 | Injetar falhas antes e depois da publicação no LanceDB. Após reiniciar, enxergar uma versão completa, sem mistura nem publicação parcial. |
| REQ-BASE-04 | Extrair amostras dos quatro formatos, validar origem, filtros anteriores ao top K, visibilidade de novos dados, consulta vetorial e contratos de Gemini e ONNX. Registrar versões e consumo. |

### M1 — Primeiro uso

| ID | Evidência exigida |
|---|---|
| REQ-USE-01 | Com a instalação padrão, acessar apenas por loopback. Com login habilitado, expirar a sessão e impedir operações administrativas até nova autenticação. |
| REQ-USE-02 | Criar biblioteca, importar PDF, DOCX, Markdown e TXT, acompanhar o trabalho e conferir trecho e origem. Repetir o mesmo arquivo sem duplicar chunks ou repetir embeddings válidos. |
| REQ-USE-03 | Com mesma consulta, escopo, perfil, geração e permissões, obter as mesmas evidências ordenadas no painel, MCP HTTP e ponte STDIO em cenário determinístico. Com geração desligada, pesquisar sem credencial de geração. |
| REQ-USE-04 | Concluir importação e pesquisa em ambos os idiomas. Trocar de idioma durante uma edição preserva o rascunho e não repete operações. Verificar paridade de chaves e parâmetros dos catálogos. |
| REQ-USE-05 | Antes do primeiro envio remoto, identificar provedor e dados envolvidos. Recusar a autorização e verificar que nenhum conteúdo foi enviado. |

### M2 — Acervo

| ID | Evidência exigida |
|---|---|
| REQ-CAT-01 | Selecionar uma pasta com dois PDFs e um ZIP e obter três documentos. Importar uma pasta de Markdown como documento único, resolver sua imagem relativa e citar o arquivo interno sem reconfigurar o servidor. |
| REQ-CAT-02 | Renomear uma opção sem quebrar filtros. Alterar categoria e verificar participação em coleção inteligente sem chamar o embedder. Excluir uma coleção manual preserva os documentos. |
| REQ-CAT-03 | Aplicar um template global em duas bibliotecas e um local em uma só. Rejeitar migração inválida e edição em lote baseada em prévia desatualizada, sem gravação parcial indevida. |
| REQ-CAT-04 | Interromper e retomar transferência ou processamento a partir dos dados disponíveis. Simular timeout numa substituição, manter a versão anterior e restaurar uma revisão retida como nova revisão. |
| REQ-CAT-05 | Remover durante processamento e reiniciar. A busca e a leitura por ID não devolvem conteúdo removido. A limpeza preserva a origem externa e a retenção não remove a revisão ativa. |
| REQ-CAT-06 | Importar manuais de 2023 e 2026, filtrar por 2026 e conferir a mesma citação autorizada na busca e no MCP. Substituir o manual novo e verificar que o ID e a classificação foram mantidos. |

### M3 — Indexação

| ID | Evidência exigida |
|---|---|
| REQ-IDX-01 | Exercitar as quatro estratégias de segmentação em texto, código e tabelas. Conferir limites, vínculos pai-filho e rastreabilidade dos intervalos até os blocos originais. |
| REQ-IDX-02 | Aceitar, editar e recusar sugestões na mesma análise. Rejeitar parâmetro bloqueado, aceitar correção manual e prosseguir sem Advisor após falha. Nenhuma sugestão inicia indexação sozinha. |
| REQ-IDX-03 | Recuperar uma captura por texto de OCR e um diagrama por evidência visual. Distinguir descrição gerada do original e abrir o recurso da revisão correta. |
| REQ-IDX-04 | Trocar modelos de mesma dimensão e exigir nova geração. Cancelar, simular dimensão errada ou falha de rede e comprovar preservação da ativa. Promover somente uma candidata completa. |
| REQ-IDX-05 | Alterar parte de um pacote e reutilizar derivados válidos. Remover um documento durante Blue/Green e comprovar que promoção e rollback não o reativam. |

### M4 — Recuperação avançada

| ID | Evidência exigida |
|---|---|
| REQ-RET-01 | Posicionar mais de K candidatos inelegíveis acima do trecho esperado. O filtro raro deve recuperar o elegível tanto em BM25 quanto no ramo vetorial. BM25 puro não chama embeddings. |
| REQ-RET-02 | Consultar bibliotecas local e remota juntas. Inspecionar as chamadas e comprovar que conteúdo restrito não saiu da máquina. Bloquear descoberta e leitura por credencial sem acesso. |
| REQ-RET-03 | Trocar modelos de inferência compatíveis em tempo de execução. Simular 429, timeout, lote incompleto e IDs inválidos do reranker. Não publicar lote inválido e preservar a ordem da fusão com aviso quando cabível. |
| REQ-RET-04 | Cobrir reformulação, múltiplas consultas, tradução, RRF ponderado, deduplicação, limite por documento, MMR e expansão. Verificar desempate determinístico, IDs únicos e orçamento final. |

### M5 — Ask e Playground

| ID | Evidência exigida |
|---|---|
| REQ-ASK-01 | Em grounded, perguntar sobre uma versão ausente do acervo e receber indicação de insuficiência. Em augmented, distinguir complemento do modelo. Rejeitar citações inexistentes. |
| REQ-ASK-02 | Exercitar contextos automático, manual e híbrido. Revogar acesso a um item fixado e impedir seu envio. Navegar de uma referência válida à evidência consultada. |
| REQ-EXP-01 | Comparar duas segmentações da mesma amostra e dois perfis de busca. Descartar ou expirar os experimentos e verificar que a geração de produção permaneceu intacta. |

### M6 — Operação

| ID | Evidência exigida |
|---|---|
| REQ-OPS-01 | Sem acesso externo, com modelos locais instalados e perfil compatível, importar, pesquisar e conferir evidências por UI e MCP. Validar Ask com gerador local configurado. |
| REQ-OPS-02 | Conferir estimativa, consumo reportado, alertas e espaço livre. Simular disco insuficiente antes da reconstrução e preservar a geração ativa. |
| REQ-OPS-03 | Restaurar backups completo e compacto em ambiente limpo. Detectar manifesto corrompido antes da troca. Não restaurar segredos nem iniciar chamadas pagas sem ação do usuário. Exportar um documento. |
| REQ-OPS-04 | Verificar rotação de chave sem reindexar e ausência de segredos em logs, erros, tráfego do painel e exportações. Testar arquivo malicioso e instruções embutidas sem mudança de destino ou política. |
| REQ-OPS-05 | Publicar procedimento reproduzível de instalação, recuperação e avaliação em Windows e Linux, incluindo limitações e medições de carga. |

## 13. Decisões revistas, riscos e pendências

### O que mudou desde a v0.5

| Ideia substituída ou descartada | Decisão e motivo |
|---|---|
| Coleção como unidade de isolamento | A biblioteca isola. Coleções lógicas reutilizam o mesmo conteúdo em vários contextos. |
| Toda escolha persistente no arquivo administrativo | O servidor controla conexões e limites. O usuário salva preferências e personalizações autorizadas sem reiniciar. |
| Montar a pasta de origem no servidor para cada importação | O navegador transfere a seleção local recursiva com caminhos relativos. O usuário escolhe o agrupamento. |
| Vários espaços de produção por documento | Um modelo ativo por biblioteca mantém consultas compatíveis. Blue/Green e experimentos oferecem isolamento para comparações. |
| M1 obrigatoriamente offline | Priorizar Google AI Studio em M1. O caminho local completo é validado em M6. |
| Geração apenas pelo cliente MCP | Ask integra o MVP em M5. O cliente MCP continua podendo gerar suas próprias respostas. |
| Exposição à rede local ou internet | Acesso de entrada exclusivamente local durante o MVP. |

### O que falta validar

| Prazo | Risco ou dúvida | Como resolver |
|---|---|---|
| M0 | Publicação consistente, filtros seletivos e grandes conjuntos de revisões no LanceDB | Medir pré-filtro e mesclagem por lotes, dados ainda sem índice otimizado, recuperação e troca de ponteiro com injeção de falhas. |
| M0 | Suporte real dos extratores, SDKs, modelos e plataformas | Testar amostras difíceis e contratos de capacidades. Fixar versões, licenças e limites após os testes. |
| M0–M1 | Hardware disponível, credenciais e clientes MCP prioritários | Registrar CPU, RAM, GPU e disco do ambiente de referência. Validar pelo menos um cliente de cada transporte. |
| M1–M2 | Tamanho dos arquivos e comportamento de pastas compostas | Medir upload, retomada, arquivos escaneados e tabelas. Definir limites e regra para ZIP aninhado dentro de pasta tratada como documento único. |
| M2 | Alcance de categorias e tags, retenção e exclusões | Confirmar escopos global e local para vocabulários, precedência entre idade e quantidade e reconciliação de exclusões em backups antigos. |
| M3–M4 | Custo de duplicar índices, qualidade dos modelos, filtros e fusão entre bibliotecas | Medir espaço adicional, dimensão, desempenho, equivalência de campos e ponderação. Definir semântica de seleções simultâneas de bibliotecas, coleções e documentos. |
| M5–M6 | Respostas sem base, custos inesperados e regressões de desempenho | Definir corpus real, critérios mínimos, limiares de alerta, duração dos experimentos e objetivos de latência com resultados medidos. |

**Dimensionamento de planejamento.** Considerar 1.000 a 10.000 documentos e 100 mil a 5 milhões de chunks, com crescimento contínuo. São faixas para ensaios, sem promessa de capacidade ou latência. Medir busca exata antes de escolher ANN.

**Parâmetros candidatos.** Começar os ensaios com segmentação estrutural e divisão recursiva, 384 ou 512 tokens, sobreposição de 64, 30 candidatos por ramo, RRF com `k = 60`, 15 candidatos para reranking e até 5 evidências finais. Comparar com outras configurações antes de fixar padrões. Os valores de retenção, dimensões vetoriais, preços e nomes exatos de opções permanecem configuráveis ou pendentes de medição.

## 14. Roadmap

| Objetivo posterior ao MVP | Base a preservar desde agora |
|---|---|
| Leitor universal com navegação, destaque, código, imagens, tabelas e exportação | Document IR versionado, vínculos com blocos e fontes originais. |
| Chat com histórico e continuidade a partir de Search e Ask | Evidências, filtros, perfis e seleções de contexto identificáveis. |
| Salvar respostas ou conversas revisadas como documentos | Indicar conteúdo gerado, modelo e referências para controlar realimentação. |
| Experimentos persistentes, comparação de LLMs e otimização automatizada | Amostras, configurações efetivas, métricas e avaliações reproduzíveis. |
| Query Decomposition, HyDE e Weighted Score | Transformações e estratégias de fusão substituíveis. |
| Escrita MCP com regras por operação e aprovação humana | Identidade de cliente e políticas `allow`, `approval_required` e `deny`. No MVP, somente leitura. |
| CLI standalone sem servidor e fontes monitoradas ou conectores | Núcleo compartilhado, carregamento independente do Docker e pipeline comum de ingestão. |
| Adaptadores nativos adicionais, incluindo OpenAI, Anthropic, Google Cloud e Ollama | Contratos por capacidade e testes de interoperabilidade. |
| OIDC, SSO e eventual reverse proxy | Separação de autenticação, autorização e transporte. Múltiplos usuários dependem de nova avaliação. |
| Orçamentos e bloqueios automáticos de consumo | Medição por finalidade, preços configuráveis e alertas. |
| Backup agendado, incremental ou externo e exportação seletiva de bibliotecas e coleções | Manifesto versionado e restauração verificável. |

## 15. Referências para as provas técnicas

Validar as versões escolhidas no ambiente do projeto antes de considerar um adaptador compatível.

- [LanceDB em Rust](https://docs.rs/lancedb/) e [extração estruturada com Kreuzberg](https://docs.rs/kreuzberg/latest/kreuzberg/types/extraction/struct.ExtractionResult.html).
- [Gemini Embeddings](https://ai.google.dev/gemini-api/docs/embeddings), [FastEmbed em Rust](https://docs.rs/fastembed/) e [SDK MCP em Rust](https://github.com/modelcontextprotocol/rust-sdk).
- [Seleção recursiva de pasta no navegador](https://developer.mozilla.org/en-US/docs/Web/API/HTMLInputElement/webkitdirectory), [reducers em React](https://react.dev/reference/react/useReducer) e [secrets no Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/).
