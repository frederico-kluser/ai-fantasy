# Óbito durante o trabalho e pendências da casa

**VID-06 · 2026-12-22.** Motor na revisão `b07a89a` e medição externa. O [caso reproduzível](<../../eval/village/mortality/README.md>)
usa a fundação das duas famílias, a moradia doméstica, os livros de vida
e de contas e o [perfil v1](<../engineering/village-mortality.md>). A chave
do caso dirigido é 11 e 23. O corte final corresponde à data de pagamento,
86.400 segundos. Não houve IA, rede nem leitura de tempo no motor.

## Resultados

| Verificação | Resultado observado |
| --- | --- |
| Duas causas simultâneas | Os fatos 710 e 711 disputaram o segundo 36.000. O fato 710 venceu. Houve um óbito e 7.200 segundos expostos. |
| Agenda | O turno 700 terminou após 5.400 segundos. O turno 701 parou com 1.800. A oferta 702 teve zero segundos. O último início permitido foi 35.999. |
| Salário e dívida | O espólio de 0, fato 720, manteve a ordem 22 por 9, saldo de 27, 10 unidades de mercadoria, dívida de 7, título da casa e cuidado de 2 pendente. |
| Perspectiva | A testemunha 1 recebeu no segundo 36.000. A projeção de 3 tinha zero cópias em 36.119 e uma em 36.120, com a mesma raiz. Dez cópias anteriores de uma venda ficaram intactas no controle de regressão. |
| Reabertura | A abertura deu `4ac495a3d5c96811`. O estado deu `ecc3a0fd21512ef5` no original, na reabertura e após inverter as duas listas. |
| Referência numérica | As 1.024 chaves concordaram com o logaritmo independente, o primeiro segundo exposto e o saldo final. O digest dos relógios foi `109d1efd0316c24e`. Ocorreu morte em duas trajetórias livres. |

A leitura antes do recebimento vazava a ocorrência ao habilitar o novo
campo sem a restrição de perspectiva. Outros controles reproduziram a
reutilização da identidade de um empréstimo e a tentativa de uma testemunha
já falecida transmitir a notícia. Outro pedido misturava livros com datas de nascimento divergentes. Os quatro casos passaram após as correções.
O caso de idade avançada preservou a elegibilidade no segundo anterior à
passagem, inclusive quando o instante coincidiu com um choque.

## Procedimento e limites

Em uma fila de um worker no Mac mini, passaram 57 testes de mortalidade,
arquivo, episódios, superfície pública e ensaio. O grupo levou 7,7 s,
com pico de 436 MiB. A execução de `node scripts/eval/village-mortality.ts`
levou 1,7 s e atingiu 165 MiB no controle final. Esses tempos
incluem o processo e a abertura dos livros. Não estimam o custo de uma vila.

Em vinte repetições do caso dirigido, a média foi 9,25 ms e o p95
15,31 ms pelo posto 19. A medição inclui abertura, replay e permutação.
Os hashes de abertura e de fechamento coincidiram em todas. Não houve
divergência nos cortes conferidos. Após a integração de PSI-02, passaram
77 testes em sete arquivos, incluindo a conversa do primeiro mês e as
projeções de crença.

O controle mede primeira passagem e preservação do livro ao fechar um turno.
As duas mortes livres não estimam uma taxa histórica. O exercício não distribui
uma herança, recalcula um contrato por minuto ou escolhe o próximo responsável.
Essas operações precisam das pendências identificadas. Para voltar ao estado
de partida, conservar o diário e reabrir o último arquivo compatível, conforme
o [ADR 0061](<../architecture/adr/0061-village-mortality.md>).
