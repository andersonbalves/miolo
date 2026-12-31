# language: pt

Funcionalidade: Idioma do painel

  @REQ-BASE-01
  Esquema do Cenário: Abrir o Miolo em <idioma>
    Dado que meu idioma preferido é <idioma>
    Quando abro o Miolo
    Então o painel se identifica em <idioma>

    Exemplos:
      | idioma    |
      | português |
      | inglês    |
