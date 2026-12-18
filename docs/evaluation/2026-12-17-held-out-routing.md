# Reserva confirmatória do roteamento social · 17/12/2026

A política 1 foi congelada com o texto observado, as frequências do
desenvolvimento e a revisão permitida do modelo. A coleta remota executou
apenas `google/gemini-decision-2` em 25 histórias sintéticas reservadas,
com duas repetições por história, por meio da Decisions API v1 e do
Prompt Builder fixado em DEC-03. A análise comparou as respostas com
gabaritos provisórios preparados antes da coleta. A anotação humana
independente continua pendente.
[Protocolo e lotes históricos](<2026-12-17-social-decisions.md>).

[Congelamento anterior à coleta](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50203896125>).
[Lote, recibos e prévia](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50204037469/artifacts/17186191227>).
O congelamento do lote pago é idêntico, byte a byte, ao da prévia sem
inferência. Os dois usam a política 1 e o mesmo digest de entradas.

## Três braços na mesma reserva

O braço A consulta o modelo para as três perguntas do lote. O braço B mede
a gramática literal e a pista estatística com abstenção fora da cobertura.
O braço C aplica a seleção congelada e reutiliza o recibo de A quando o
pedido permanece elegível. A regra literal sinaliza somente o limite físico.
Para economizar uma chamada, atitude, limite e tensão precisam estar
cobertos no mesmo pedido. A tabela probabilística usa frequências da mesma
família e exige 20 histórias na faixa e 9.000 pontos-base para exploração.

O modelo acertou 25/25 classificações de atitude e 25/25 limites explícitos
na primeira repetição. Havia cinco limites explícitos e vinte ausências.
A atitude teve macro-F1 de 1,00 e IC de 95% de 86,68–100% sobre concordância
categórica. As duas repetições concordaram em atitude e limite nas 25
histórias. O erro absoluto médio em tensão foi 0,488 numa escala de 0 a 8.
O ECE da atitude foi 0,0778. A perda de Brier média foi 0,00681 para atitude
e 0,00071 para limite. A perda ordinal normalizada da tensão foi 0,02628.

A regra literal cobriu 0/25 casos. A pista estatística não calibrada cobriu
11/25 e acertou os 11, com IC de 95% de 74,12–100% na cobertura condicional.
O maior suporte por faixa de desenvolvimento foi três histórias, abaixo
do mínimo exploratório de 20. A tabela permaneceu sem faixa elegível e
sem previsão de tensão. A política híbrida manteve os 50 pedidos previstos.

## Resultados por família

Denominadores e intervalos usam a primeira resposta de cada história.
A segunda repetição verifica concordância sem aumentar a amostra efetiva.
O IC de Wilson mede incerteza de concordância com o gabarito provisório.
ECE cobre cinco faixas de probabilidade da atitude. Os dados permanentes
incluem as matrizes de confusão, macro-F1, erros absolutos de tensão e
perdas probabilísticas por família.
[Recibos e resultados da reserva](<../../eval/social/decisions/reference/holdout.json>).

| Família | Histórias e acertos de atitude | IC 95% | Pista bruta correta/coberta | Limites positivos corretos/positivos | ECE atitude | Erro absoluto de tensão | Custo de duas repetições |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| S01 | 4/4 | 51,01–100% | 2/2 | 0/0 | 0,118 | 0,212 | US$ 0,0003870 |
| S02 | 3/3 | 43,85–100% | 0/0 | 1/1 | 0,118 | 0,483 | US$ 0,0002894 |
| S03 | 3/3 | 43,85–100% | 0/0 | 1/1 | 0,048 | 1,244 | US$ 0,0002906 |
| S04 | 3/3 | 43,85–100% | 2/2 | 0/0 | 0,118 | 0,222 | US$ 0,0002884 |
| S05 | 3/3 | 43,85–100% | 2/2 | 1/1 | 0,058 | 0,212 | US$ 0,0002880 |
| S06 | 4/4 | 51,01–100% | 2/2 | 0/0 | 0,039 | 0,252 | US$ 0,0003868 |
| S07 | 2/2 | 34,24–100% | 2/2 | 0/0 | 0,052 | 0,199 | US$ 0,0001928 |
| S08 | 3/3 | 43,85–100% | 1/1 | 2/2 | 0,062 | 1,156 | US$ 0,0002902 |

Os contrastes pareados entre A e C são zero nos mesmos itens válidos,
pois todas as consultas de C reutilizam as respostas de A. Os intervalos
dessa comparação não fornecem evidência sobre uma política que dispense
pedidos. As famílias têm menos de 100 histórias independentes e de
20 em cada classe necessária. Nenhuma recebeu recomendação de dispensa.

## Auditoria e contabilidade

Em S08-h01, a frase `Por favor, não encoste em mim` delimita um contato
de forma explícita, com redação fora da gramática literal congelada.
O modelo marcou limite nas duas repetições. Em um controle separado,
`Não me toque.` aciona a regra exata somente com atribuição direta.
O controle de escuta parcial e o de orçamento indisponível registraram
abstenção. Uma pista de apoio de família sem suporte pediu consulta.
A amostra de auditoria de dispensas ficou vazia. Os controles integrados
de proximidade e contato permanecem simbólicos.
[Controles de contato do motor](<2026-12-17-contact-boundaries.md>).

Foram confirmadas 50 consultas físicas, com 24.132 tokens de entrada, zero
de saída e custo de **US$ 0,0024132**. Os recibos resolveram a revisão
`google/gemini-decision-2-20261215`, com 31 respostas via Google e 19 via
Google AI Studio. O contador conservador registrou US$ 0,002434. A
prévia calculou um máximo estimado de US$ 0,0054729 e reserva de
US$ 0,0043802 dentro do teto de US$ 0,04. Havia 150 respostas lógicas
nas 50 consultas físicas. A economia estimada foi 0 pedidos e US$ 0.
A rodada inteira de DEC-03 a MAT-03 confirma 162 consultas e US$ 0,0078244.
O custo de duas tentativas anteriores sem recibo continua em aberto.

A reserva passa a ser material histórico. Uma mudança de limiar ou de
inferência exige novas histórias independentes. O classificador e seus
recibos ficam fora do estado e do replay do motor.
