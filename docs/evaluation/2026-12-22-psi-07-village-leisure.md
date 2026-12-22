# PSI-07 — O que muda ao retirar o dinheiro ou a companhia

Em 22 de dezembro de 2026, a branch partiu de `1144151`, com PSI-05
e LAR-06 integradas. A [especificação](<../engineering/village-leisure.md>)
e o [ADR 0069](<../architecture/adr/0069-village-leisure.md>) descrevem
o perfil 1. A abertura, as oportunidades, o arquivo, a agenda, o livro
e as confirmações seguem os esquemas v1. Os controles usam dados
sintéticos, desempate de LAR-06 e nenhum sorteio. Não há semente
aleatória, inferência ou chamada externa.

## Escolha de uma hora

O [caso](<../../eval/village/leisure/README.md>) usa o intervalo de
37.800 a 41.400 segundos, o morador 0 e a praça 4. A abertura de
referência tem hash `15b341098934ca77`. A despesa autorizada é de até
10 unidades monetárias. Cada variação termina ao fechar o intervalo
ou ao optar pela espera. O hash final inclui o rascunho de rotina.

| Variação | Previsão | Escolha observada | Pontos | Tempo em s | Gasto | Saldo final | Hash final |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| Sem renda ou saldo | Caminhar | 23 | 3.000 | 3.600 | 0 | 0 | `6e93ff7b3d1d6f88` |
| Amigo distante | Caminhar | 23 | 3.000 | 3.600 | 0 | 20 | `8edd0b1bbd42200b` |
| Amigo presente | Visitar | 24 | 5.000 | 3.600 | 0 | 20 | `1672b38ebd4e84ab` |
| Ingresso de 3 | Praticar o passatempo | 20 | 2.997 | 3.600 | 3 | 17 | `c729e2ae64a3ad96` |
| Verba zero, saldo 20 | Esperar | Nenhuma | 0 | 0 | 0 | 20 | `4d1b43ab5cbe58fc` |

O livro recebeu uma transferência na operação 11 pelo ingresso.
O alívio de tédio da pessoa 0 valeu 3.000 pontos antes do custo.
O ensaio não emitiu confirmação de prática pelo pagamento. Sem verba,
o ingresso saiu da disputa por `BUDGET_LIMIT`. Sem dinheiro, saiu
por `INSUFFICIENT_BALANCE`. Os [testes](<../../packages/engine/src/village/leisure.test.ts>)
mantiveram uma reserva anterior intacta quando o preço superou o saldo
livre. No dia seguinte sem compromissos, a caminhada deixou 82.800
segundos livres.

A confiança recebida pela pessoa 0 acrescentou 2.000 pontos de
companhia quando ambas podiam se encontrar. Retirar apenas essa
evidência devolveu a preferência à caminhada no desempate. Com a
pessoa distante, a recusa foi `COMPANION_ABSENT`. A retirada do
aceite deu `INVITATION_DECLINED`. No encontro 25 a agenda continha
duas estadias e duas atenções. O morador 0 usou a hora uma vez e
ainda dispunha de 61.200 segundos livres no primeiro dia.

## Aprendizagem e retomada

Quatro horas consecutivas repetiram o passatempo 5 na variação 1.
Cada hash cobre o contexto após confirmar a sessão.

| Intervalo em s | Prazer previsto e observado | Interesse após confirmar | Prática em s | Habilidade | Hash |
| --- | ---: | ---: | ---: | ---: | --- |
| 37.800 até 41.400 | 5.000 | 1.250 | 30 | 0 | `5e78e8fb4b60bc42` |
| 41.400 até 45.000 | 2.500 | 1.562 | 30 | 1 | `fa953d1c5c3c5a66` |
| 45.000 até 48.600 | 1.250 | 1.484 | 0 | 1 | `26cf953638ddb5c7` |
| 48.600 até 52.200 | 625 | 0 | 0 | 1 | `524c877930047583` |

Depois da primeira sessão, mudar apenas a variação deu prazer 5.625
e o passatempo venceu a caminhada. Repetir a mesma variação deu
2.500 e a caminhada venceu. O controle com 86.399 segundos de intervalo
manteve 2.500. Com 86.400 segundos, o prazer voltou a 5.625.

As duas execuções de `node scripts/eval/village-leisure.ts` inverteram
as ofertas e reabriram o histórico de confirmações a cada hora.
Toda comparação de decisão e dos cortes de aprendizado coincidiu.
O primeiro intervalo divergente permaneceu `null`. O coordenador
mantém a referência de estado da revisão separada do diário gravado.
A troca de caminhada por passatempo com 3.600 segundos de prática
no diário reaberto foi recusada com `INVALID_HISTORY`. O controle
com a atividade do convidado alterada de lazer para visita ordinária
manteve uma reunião válida em LAR-02, mas a presença deixou de ser
suficiente em PSI-07. A reabertura também deu `INVALID_HISTORY`.

## Verificação e custo

Com a interface mínima, 23 dos 33 testes iniciais falharam. Corrigimos
a expectativa de tempo livre do primeiro dia após conferir as seis
horas de presença inicial na fundação. A revisão de perda do interesse
reproduziu 1.270 pontos residuais antes de aplicar o limiar de 1.000
de prazer. Os três testes de alteração da escolha, alteração do recibo
e falta da referência de origem falharam antes da conferência adicional.

Após a revisão dos recibos, os 116 testes focados passaram no Mac mini
em 8,13 s com um worker e pico de 441 MiB. A troca da atividade do
convidado foi aceita no novo teste vermelho. A correção reutilizou
a verificação de LAR-06 e os 117 testes passaram em 11,37 s com pico
de 441 MiB. Os dois ensaios completos levaram 1,2 e 1,1 s. A média foi
1,15 s e o p95 pelo posto superior foi 1,2 s. O monitor amostrou até
146 MiB nesses comandos curtos. A medição inclui a abertura do processo
com Node 24. A amostra não estima a duração de um ano de rotina.

A confirmação exige o intervalo completo. Os pesos, o limiar e o
minuto de prática por ponto são hipóteses do perfil. O controle não
estabelece preferências da população. Se uma opção inviável vencer,
restaure a abertura da hora, confira a oferta conhecida, a verba, a
presença e o aceite e repita a comparação. Preserve o diário anterior
e sua referência antes de reverter a revisão.
