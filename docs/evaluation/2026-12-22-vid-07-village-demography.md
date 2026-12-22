# VID-07 — Dez anos de identidades, saídas e cuidado

## Resultado e reprodução

O painel fechou os 140 anos observados em 14 trajetórias de dez anos.
Nenhum ano divergiu. A região de R09 fechou com 13 habitantes nas duas
resoluções. Os controles dirigidos exercitam situações conhecidas e ficam
fora das contagens naturais. O inventário é o ponto de entrega para sucessão.
A avaliação de memória e obrigações da família ainda depende de DIL-03 e ECO-09.

Revisão `1bffc8969def5b0a05fd77feb00fa65780b78bed`, base `8f09b58`.
Abertura, calendário, perfis de corpo, família, gestação, mortalidade e
documento de saída usam a versão 1. As chaves, as hipóteses e a amostra
piloto constam no [protocolo](<../../eval/village/demography/README.md>).
A [especificação](<../engineering/village-demography.md>) define os
intervalos e as fontes dos parâmetros. No Mac mini com Node 24.22.3, usei
uma execução por vez, com a chave de inferência ausente.

```bash
npx vitest run scripts/eval/village-demography.test.ts scripts/eval/village-births.test.ts packages/engine/src/village/births.test.ts packages/engine/src/village/mortality.test.ts packages/engine/src/village/health.test.ts packages/engine/src/village/family.test.ts --maxWorkers=1
node scripts/eval/village-demography-report.ts
```

O segundo comando emite os livros completos em JSON. O hash conjunto das
trajetórias e da região ficou em `466c8346119b026c`. A referência externa
de ponto flutuante é comparada separadamente. Vinte repetições após
aquecimento em um processo coincidiram com a referência, com média de
703,66 ms e p95 de 774,94 ms, a décima nona duração ordenada. O pico foi
339 MiB e o mínimo recuperável foi 6.736 MiB. O limite de observação
foi 315.360.000 segundos ou a saída individual anterior. A primeira
divergência de cada ensaio integral foi `null`.

## Controles dirigidos

| Caso | Resultado esperado | Observado |
| --- | --- | --- |
| Oito adultos sem filhos | Dez saldos de oito, zero ordinais, zero demanda pendente | Oito em cada ano, 2.522.880.000 pessoa-segundos e demanda zero |
| Linhagem 3 → 0 → 8 | Preservar o novo registro e encerrar uma vida | Primeiro ano abriu com oito e recebeu uma criança. A perda um segundo depois manteve oito pessoas. Os nove anos restantes também fecharam com oito |
| Perda de 1 | Preservar 8 no inventário e permitir nova atribuição | Pendência da criança em minutos de 0 para 80 e depois 0. O fechamento dos demais dependentes ainda contém 40 minutos sem responsável por ano observado no instante do corte |
| Capacidade temporária de 0 | Elegível antes e após a restrição | Trabalhar era possível em 28.800, impossível em 28.801 e possível em 28.802 |
| Agenda de 1 | Recusar atos na morte e depois | A atividade anterior concluiu. As duas seguintes foram canceladas com zero segundos |
| Região 8 + 5 | Oito e seis no meio, oito e cinco ao final | União ativa de 1 para 0 entre os cortes. Um nascimento, uma partida, uma chegada, um óbito, inventário no destino. A segunda chegada foi rejeitada |

O caso dirigido soma 2.522.880.001 pessoa-segundos. A diferença de um segundo
corresponde à sobreposição entre a vida do bebê e a de 1. O censo e os
registros de cuidado têm finalidades distintas.

| Corte | Hash |
| --- | --- |
| Abertura sem filhos | `07218ec56a0e8818` |
| Fechamento sem filhos | `24496a0cc5049260` |
| Abertura dirigida | `3df2c71e9d951a57` |
| Segundo anterior ao parto | `1b28b24b6d6565e2` |
| Nascimento | `67ff3f1f6be7c638` |
| Cuidador perdido | `1a591be560b4fdb2` |
| Novo responsável | `dd7ec77a0c985ed3` |
| Fechamento dirigido | `b45cb37ece5b8d4c` |
| Região em duas ou doze partes | `66f75d5a9ac77eea` |

## Trajetórias com oportunidades naturais

A palavra alta da chave de mortalidade é 23. Os doze cenários repetem
o mesmo sorteio de gestação. Assim, o único nascimento comum surge em
cada réplica. As doze linhas juntas registram cinco mortes e 33.156.504.330
pessoa-segundos. A chave 4 teve uma morte no ano 8, a chave 9 no ano 3,
a chave 10 nos anos 5, 6 e 10. Todas as demais terminaram por censura
sem óbito. Não há independência de população entre linhas.

| Palavra baixa | Nascimentos | Óbitos | Vivos ao fim | Pessoa-segundos | Abertura familiar | Fechamento familiar |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 1 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 2 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 3 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 4 | 1 | 1 | 8 | 2741460970 | `484fe73069aa3a48` | `7a04bf5174fafb90` |
| 5 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 6 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 7 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 8 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |
| 9 | 1 | 1 | 8 | 2577423264 | `484fe73069aa3a48` | `56c336bdddd84c98` |
| 10 | 1 | 3 | 6 | 2480084096 | `484fe73069aa3a48` | `102db2ff4ea82a5e` |
| 11 | 1 | 0 | 9 | 2817504000 | `484fe73069aa3a48` | `263c1d71b25191ce` |

## Erro numérico, falhas encontradas e retomada

As partições de 1, 2, 12 e 365 trechos deram erro contínuo máximo de
3,22 × 10⁻¹⁵. A massa inteira de 37.843.200.000.000 unidades deu saída
0,11307954788208008, erro de 1,54 × 10⁻⁸, abaixo de 1,30 × 10⁻⁷.
O relógio com a mudança funcional encerrou em 26.870.407 segundos com
saldo de 502.645.251.160.000. As quatro divisões preservaram ambos os
inteiros e detectaram o prolongamento indevido do último segmento.

A primeira execução não encontrou o módulo. Os controles adicionais
falharam na duplicação de chegada, agenda terminal e contagem de IDs.
Ao ampliar o piloto, apareceu `FACT_CONFLICT` ao abrir o relógio de uma
criança. Reservar saídas futuras deslocava a próxima chave disponível.
A correção separou as saídas por trecho e passou a usar o registro vigente.
A primeira abertura sem genealogia ainda tinha dois ordinais e 120 minutos
de demanda no ano 1. A abertura só com adultos eliminou a inconsistência.
As duas rodadas finais repetiram os mesmos livros. Os 122 testes em seis
arquivos passaram, com pico de 497 MiB e 6.913 MiB recuperáveis na última.

Caso uma conta divirja, preservar o último recibo válido e confrontar os
IDs antes de agregar. Verificar a chave, o instante e o segmento no qual
o erro aparece. Repetir todas as partições e o controle negativo. Suspender
o uso do novo relatório até a confirmação e reverter a mudança por PR.

## Revisão dos controles independentes

Depois do piloto em `25d8311`, a revisão identificou que dois livros
calculados sobre a mesma abertura poderiam concordar com a mesma troca
de pessoa e que o prolongamento de um segmento poderia ser mascarado
pela alteração da duração e do saldo. Fixei o vetor dos vivos e a
pendência em todos os dez cortes anuais de cada controle. Fixei também
as duas fronteiras da incapacidade e o choque. O saldo esperado usa o
limiar observado de 16.157.790 vezes o ano, menos os produtos das taxas
de VID-06 por suas durações. A exposição de idade tem taxa 40.000 e a
temporária acrescenta 500.000 na escala de dez milhões.

Os três testes novos falharam antes dos verificadores. Os 125 testes
focados passaram após a alteração, com pico de 485 MiB e mínimo recuperável
de 6.472 MiB. Os controles recusaram a troca de 8 por 1, a remoção de
40 minutos de responsabilidade e o prolongamento de um segundo com
40.000 unidades adicionais já descontadas. O último exemplo fecha nas
quatro partições e falha contra o relógio externo, como previsto.

Após a revisão, as vinte repetições preservaram o conjunto `466c8346119b026c`
e os 140 balanços. A média foi de 771,52 ms e o p95 de 860,00 ms. O pico
foi de 342 MiB e o mínimo recuperável foi de 6.717 MiB.
