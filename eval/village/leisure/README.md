# PSI-07 · Uma hora na praça

O [pedido de controle](<hour.json>) combina os valores de uma pessoa,
a [fundação](<../foundation/two-families.json>) e o [livro doméstico](<../ledgers/domestic.json>).
O [contrato de lazer](<../../../docs/engineering/village-leisure.md>)
descreve a escala de prazer e a autorização de despesa.

## Repetir

Execute `node scripts/eval/village-leisure.ts` na raiz com Node 24
e as dependências instaladas. A [abertura](<../../../scripts/eval/village-leisure-opening.ts>)
lê os documentos pelo esquema da versão 1. O
[ensaio](<../../../scripts/eval/village-leisure.ts>) usa apenas o motor.
Nenhuma chamada a modelo ou serviço externo.

O morador 0 ouviu um sinal direto de confiança em 1 no segundo 100.
A projeção de PSI-05 no segundo 2.000 identifica a pessoa pelo recibo
local de número 1 e causa 1.001. A confiança vale 10.000 pontos.
O apego e a raiva começam em zero. A família possui 20 unidades de
moeda na conta 0 e 10 unidades de bens. A contraparte dispõe de 130
unidades de moeda na conta 1. O controle sem renda retira apenas o
saldo monetário de abertura da conta 0.

A oportunidade vai de 37.800 a 41.400 segundos na praça 4, após
21.600 segundos iniciais de presença no domicílio. Tédio e solidão
valem 10.000. A privação inferior é zero. Cada controle começa da
mesma abertura, com a alteração indicada na linha. Em nenhum deles
o programa usa pesos aprendidos por um modelo.

| Controle | Oferta ou alteração | Decisão esperada |
| --- | --- | --- |
| Sem renda | Caminhada 23 e ingresso 20 com caixa vazio | Andar por 3.600 s e pagar zero |
| Distante | Caminhada 23 e convite 24 aceito, sem presença do amigo | Andar por 3.600 s, sem reunião |
| Juntos | Mesmo convite e amigo na praça durante toda a hora | Encontro 25 e duas atenções por 3.600 s |
| Ingresso | Uma atividade individual 20 com preço 3 e verba 10 | Pagar 3 à conta 1 na operação 11 |
| Verba preservada | Mesmo ingresso, com verba zero | Esperar e conservar as 20 unidades |

Cada controle troca a ordem de apresentação e compara o resultado
inteiro. Os [testes do motor](<../../../packages/engine/src/village/leisure.test.ts>)
também cobrem um segundo dia completamente livre, o aceite retirado,
a retirada da evidência de confiança, o local proibido e a hora ocupada.

## Repetição e confirmação

Um segundo ensaio oferece um único passatempo gratuito de assunto 5
e variação 1 em quatro horas consecutivas. As estadias recebem os IDs
40 a 43. A confirmação de cada hora registra os segundos de prática
observada no intervalo. A sequência 30, 30, 0 e 0 deve terminar com um
minuto completo de prática e um ponto de habilidade. O prazer passa de
5.000 a 2.500, 1.250 e 625. A última confirmação deve extinguir o
interesse pelo assunto, preservando a habilidade.

A execução contínua é comparada a uma que serializa e reabre o histórico
de confirmações ao final de cada sessão. A abertura seguinte recebe
`historyHash` da revisão anterior, separado dos dados reabertos. O motor
confere a referência e as atividades anteriores contra a agenda antes
da próxima escolha. O campo `divergence`
indica o primeiro intervalo com diferença ou fica `null`.
A [medição](<../../../docs/evaluation/2026-12-22-psi-07-village-leisure.md>)
registra o resultado observado, os hashes e os limites.
