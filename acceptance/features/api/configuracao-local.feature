# language: pt

Funcionalidade: Configuração da instalação local

  @REQ-BASE-02
  Cenário: Precedência previsível entre arquivo e ambiente
    Dado um arquivo de configuração com limite de consulta 5
    E que o ambiente define o limite de consulta como 8
    Quando inicio o Miolo com o arquivo de configuração
    Então a configuração efetiva usa limite de consulta 8 com origem ambiente
    Quando inicio o Miolo somente com o ambiente
    Então a configuração efetiva usa limite de consulta 8 com origem ambiente

  @REQ-BASE-02
  Esquema do Cenário: Recusar o início com <problema>
    Dado que a configuração tem <problema>
    Quando inicio o Miolo
    Então o início é recusado no campo <campo>
    E nenhuma base é criada
    E o valor sensível não aparece no diagnóstico

    Exemplos:
      | problema                                  | campo                      |
      | arquivo de configuração inexistente       | RAG_CONFIG_FILE            |
      | caminho do acervo inacessível             | storage.database_path      |
      | opção desconhecida                        | search.resultado           |
      | perfil apontando para conexão inexistente | profiles.padrao.connection |
      | chave direta e arquivo de chave juntos    | connections.gemini         |
      | credencial obrigatória vazia              | connections.gemini.api_key |

  @REQ-BASE-02
  Cenário: Iniciar apenas com caminhos e perfil do ambiente
    Dado que caminhos e perfil local vêm do ambiente
    Quando inicio o Miolo sem arquivo de configuração
    Então o Miolo inicia
    E a configuração efetiva declara o perfil padrao com conexão local
    E nenhuma credencial é exigida

  @REQ-BASE-01
  Cenário: Reiniciar com o mesmo destino preserva o acervo
    Dado que o Miolo foi iniciado com os caminhos do acervo
    E que o diretório do acervo contém um documento de teste
    Quando reinicio o Miolo com os mesmos caminhos
    Então o Miolo inicia no destino configurado
    E o documento de teste continua no diretório do acervo

  @REQ-BASE-01
  Cenário: Reinício no Docker
    Dado que o Miolo roda em container com volume de dados
    E que o volume contém um documento de teste
    Quando recrio o container com o mesmo volume
    Então o Miolo inicia no destino configurado do container
    E o documento de teste continua no volume
