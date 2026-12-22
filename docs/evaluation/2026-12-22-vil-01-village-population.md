# VIL-01 — Fundações de 100, 200 e 300 moradores

## Resultado

Os [três manifestos](<../../eval/village/population/README.md>) fecharam os números pedidos
e reabriram por igualdade integral. A leitura das fichas e da agenda preservou o hash de
cada abertura. Os 16 nomes sintéticos apareceram nas três vilas. Em 300, as identidades
0 e 6 têm a legenda Orin. Ambas compareceram à mesma reunião com as outras 298.

| Pessoas e participantes | Lares | Vínculos parentais | Trabalhadores | Sorteios de abertura e família | Fato seguinte | Bloco | Hash na abertura e após consultas |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 100 | 25 | 50 | 50 | 214 + 200 | 178 | `83a13e302b82857c` | `d04f42326343e932` |
| 200 | 50 | 100 | 100 | 427 + 400 | 355 | `15ae429c6a14c752` | `d9845e0cd4541176` |
| 300 | 75 | 150 | 150 | 639 + 600 | 532 | `41f51053ef5247c7` | `ff5fa8bf4bec0726` |

| Pessoas | Moeda | Grão | Alimento | Água |
| --- | --- | --- | --- | --- |
| 100 | 3.800 | 600 | 3.000 | 4.500 |
| 200 | 7.600 | 1.200 | 6.000 | 9.000 |
| 300 | 11.400 | 1.800 | 9.000 | 13.500 |

As quantidades coincidiram com as fórmulas do [contrato](<../engineering/village-population.md>).
Os testes de presença e atenção também aceitaram 25 pessoas numa oficina e 100 em um lar
de capacidade 100. Essa validação usa LAR-02. O elenco de fala de LAR-03 continua local.
Mudar somente a chave da fundação mudou as idades, postos e distribuições domésticas
de dinheiro, conservando o total. Com `low = 714` e `high = 70`, a segunda fundação de
300 abriu o bloco `5a08996113502c00`.

## Fronteira e descendente

No controle de [305](<../architecture/village.md#74-o-caso-305-e-as-recusas>), as seis
entradas por nascimento, dois óbitos e uma entrada residencial ocorrem em 43.200.
O censo usa recibos sintéticos dirigidos. O visitante ficou de 21.600 a 43.200.
O morador 2 partiu em 64.800 e permaneceu ausente no corte 86.401. O esperado era
`300 × 43.200 + 305 × 43.201`. A ordem inversa dos recibos preservou todos os campos.

| Grupo | Saldo | Pico | Pessoa-segundos | Dias completos | Segundos restantes |
| --- | --- | --- | --- | --- | --- |
| Residentes | 305 | 305 | 26.136.305 | 302 | 43.505 |
| Presentes | 304 | 305 | 26.114.704 | 302 | 21.904 |
| Em trânsito | 1 | 1 | 21.601 | 0 | 21.601 |
| Visitantes | 0 | 1 | 21.600 | 0 | 21.600 |

Em outro ramo, VID-05 emitiu o nascimento dirigido no segundo 20.736.000.
A nova identidade 300 recebeu ordinal 2 e ocupação `SETTLED`. Um segundo depois,
o total era 301 e a exposição tinha exatamente um segundo do recém-nascido.
Os dois ramos conservaram `41f51053ef5247c7`. O verificador recusou reservar o
descendente de um bloco usado no piloto. Pela função `hashState`, o censo teve
hash `3763927a8e325570`, o resumo do descendente `4880d55722402f92` e o relatório
completo `95cc3ea73dcff8c3`. Nenhum corte apresentou divergência.

## Controles de recusa

O perfil exige um lar disponível por menor e pais adultos à data de nascimento.
Em 100 com 25 lares, pedir 26 menores ou idade adulta máxima de 30 para menores até
17 resultou em `INFEASIBLE_KINSHIP`. Capacidade residencial de três por lar resultou em
`INSUFFICIENT_HOUSING`. Duas oficinas com 24 postos para 50 trabalhadores deram
`INSUFFICIENT_JOBS`. Cada recusa preservou a entrada. Houve recusa também ao apagar
um vínculo, um saldo ou um recibo do JSON. O censo recusou reutilizar um falecido,
repetir um fato ou contar um retorno sem viagem.

## Reprodução e custo

Base `59476725eb22aba678a2e22679c0cebcf681bedf`. Regras 0.12.0, presets 0.1.0.
Formato de abertura, perfil, calendário e documentos de vida, família, moradia,
livro, visitas e arquivo na versão 1. O [ensaio](<../../scripts/eval/village-population.ts>)
usa Node 24.22.3 sem rede ou modelo. As medições foram feitas em fila no Mac mini.

```bash
npx vitest run --project engine --project scripts src/village/population.test.ts src/village/foundation.test.ts src/village/family.test.ts src/index.test.ts scripts/eval/village-population.test.ts scripts/eval/village-demography.test.ts --maxWorkers=1
node scripts/eval/village-population.ts
```

O vermelho registrou os dois módulos ausentes e a divergência entre 596 e 601 símbolos
públicos. O verde final confirmou 99 testes em seis arquivos. A execução da suíte teve
pico observado de 585 MiB e mínimo recuperável de 6.328 MiB. ESLint e Prettier passaram.
A primeira leitura do relatório teve pico de 220 MiB. Após um aquecimento, as cinco
repetições de `observeVillagePopulation()` coincidiram com a referência por igualdade
integral. Medindo o intervalo da chamada por `process.hrtime.bigint()`, a média foi
555,57 ms e o máximo, também p95 empírico pela quinta posição, 616,20 ms. Pico de
353 MiB e mínimo recuperável de 6.477 MiB nesse lote. Fim normal em todas as repetições.

| Artefato | SHA-256 |
| --- | --- |
| Motor da tarefa, nomes e conteúdo dos arquivos `population*.ts` de produção em ordem lexical | `03155df5a2ad40cc17472aaf9a3aaef55fc1995c5d53ab6036d862ce07d23674` |
| Ensaio | `c479ecfdecde5c1ddb6416a2a77d070f07be6f86791ff36d1756ee7d535f1c36` |
| Fila de execução | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |
| Manifesto 100 | `5d55931256084fd0b0328d1a63c8887982c4ca9265917ed7bf09a2b38c06d715` |
| Manifesto 200 | `a317b23bf304c4021240467ddf905050206b31cab28907627300e66791bca400` |
| Manifesto 300 | `a55caa9d41d1e6f079acf35c832f958a83ab1dfb6de7b9b1e64aee9a2da0e125` |

## Revisão independente

O controle externo à implementação validou 325 configurações de desenvolvimento no mesmo
motor. As 65.235 identidades e as 25 reaberturas completas preservaram as referências,
quotas, saldos e conhecimento próprio. Para repetir os 205 primeiros casos, usar cada tamanho
de 100 até 300 com a chave de `high = 8070` registrada no protocolo. Adicionar quatro
configurações de 300. A primeira tem um lar de 300 adultos com o mesmo nome. A segunda
tem 300 lares individuais e 300 postos em oficinas individuais. A terceira tem 150 pares com
pai de 35 e menor de 17. A quarta usa um nome e variação de dinheiro zero. Foram 41.400
fundadores em 6,2 s, com pico de 331 MiB e 13 reaberturas.

Para os 120 casos seguintes, usar os parâmetros abaixo com resto inteiro, piso nas divisões
e teto somente nas capacidades mínimas. Foram 23.835 fundadores em 4,5 s, com pico de
299 MiB e 12 reaberturas.

```text
i = 0..119, low = 89000 + i, high = 8071
N = 100 + (17i mod 201), H = 1 + (43i mod N), P = 1 + (i mod 2)
M = min(H, (N−H) / P)
C = M se i mod 3 = 0, senão 31i mod (M+1)
trabalhadores = 1 + (61i mod (N−C))
oficinas = 1 + (37i mod trabalhadores)
nomes = 1 + (i mod 16)
dinheiro por lar = 1.000.000 se i par, senão 1
variação de dinheiro = dinheiro por lar − 1
```

O censo externo tomou um horizonte de 1.576.800.000 segundos. Uma saída e uma entrada
simultâneas no segundo 10, uma viagem de 20 a 29, um nascimento um segundo antes do corte
e um óbito no instante final produziram `N × horizonte + 1` pessoa-segundos e nove em trânsito.
O teste é contábil. A campanha completa de 50 anos, a plausibilidade da composição e
o orçamento do piloto dependem de outros ensaios. Nesta amostra, cada abertura e os
seus ramos permaneceram no desenvolvimento.
