# Escrever aceitação do Miolo

Um cenário conta o que uma pessoa consegue fazer com o acervo. Use `# language: pt`, vocabulário de leitura e pesquisa e uma intenção por frase. Escreva “Quando pesquiso no acervo”. Deixe cliques, seletores, URLs e protocolos fora do Gherkin.

## Organização

- Crie `features/<ui|api>/<assunto>.feature` com os steps em `steps/<ui|api>/`. Use a interface para experiências visuais e a API pública para regras observáveis sem navegar. Detalhes das telas, dados e configuração ficam em `support/`. Use `http/` para verificações técnicas do transporte.
- Cada cenário ou esquema herda ou declara uma tag de requisito, como `@REQ-BASE-01`. O teste de idioma é a evidência parcial de fundação anterior à primeira change. Novos comportamentos devem ter requisito em spec vigente ou delta ativo.
- Reutilize frases e parametrize o que varia. Converta valores com `defineParameterType`. Se só os dados mudarem, use `Esquema do Cenário`, variáveis no título e `Exemplos`.
- Mantenha a suíte externa ao código do produto. Não importe módulos de `back/` ou `front/` nem acesse o banco para verificar resultados.

## Isolamento

Cada cenário deve funcionar sozinho e em qualquer ordem. Use apenas dados sintéticos, porta e diretórios de teste. Limpe o que criar mesmo em falha. Simule provedores antes de testar inferência. Não reutilize credenciais, instalações ou acervos de desenvolvimento.

Espere estados observáveis. Não use pausas fixas, novas tentativas, cenários exclusivos, ignorados ou marcados para falhar. Inspecione os rastros e capturas em caso de falha.
