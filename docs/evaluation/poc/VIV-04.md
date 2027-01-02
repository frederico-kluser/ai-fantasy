# VIV-04

Perfil gpu

O [mercado diário](<../../engineering/household-market.md>) usa uma vila de 100 moradores em 25 lares, com a semente `0x4f12780005ab0293`, uma oficina, três horários e materiais finitos. A partida abre com 100 porções, 4.096 insumos, 6.039 moedas nos lares e um milhão no empregador. O [consumidor](<../../../crates/engine/examples/check_households.rs>) conserva essa formação e muda uma única regra de preço.

- T1 · Houve compras pagas por moradores de mais de um lar em todos os 30 dias de cada variante. A oficina pagou 86.400 moedas em 90 jornadas de 16 ciclos e produziu 1.440 porções. Em cada horário do primeiro dia, 12 pessoas se candidataram e tiveram oportunidade de encontro. Depois, só uma se apresentou em cada horário, sem encontro na seleção. Dois trabalhadores receberam a produção diária, dividiram os lotes em seus lares e ofereceram a sobra. O anúncio de cinco moedas refletiu o custo de um insumo mais quatro. A outra política usou o limite do comprador e o piso do vendedor. Houve recusas e moradores com fome ao fechar.
- T2 · Todas as 750 combinações de lar e dia diferiram em pelo menos uma medida. O preço fixo resultou em 342 compras, 1.038 refeições e 502 porções perdidas. Com aprendizado houve 414 compras, 1.110 refeições e 430 porções perdidas. A tabela separa os lances, as ausências de refeição e os vencimentos por lar. O saldo devedor final foi de 24 moedas de principal, 24 delas vencidas no controle fixo e 241 moedas de principal, 241 delas vencidas com aprendizado.
- T3 · Todos os fechamentos reconciliaram caixa, reservas, folha, material, comida, custódia, principal e direitos. Restaram 2.656 insumos e 913.600 moedas na oficina, com 92.439 moedas nos lares. A parcela do segundo dia deixou saldo devedor. Na disputa do dia 15 a reserva foi liberada sem cobrança. O bloqueio após pagamento manteve a custódia e a repetição produziu o mesmo corte. A retirada do dia 16 não cobrou outra vez. O bilhete anterior foi recusado. Adulterações na reserva, no lote e no direito do credor foram detectadas.

## Limites

O mapa contém 24 lares de duas pessoas e um alojamento de 52. Cinco horários de refeição por dia somam 15.000 oportunidades no mês. As 1.540 porções disponíveis antes das perdas atendem no máximo 10,27% desse total. A fome limita o acesso ao trabalho. Quem produz recebe salário e o próprio lote, enquanto os demais podem comprar uma porção por dia. As medidas descrevem escassez, distribuição desigual e a resposta a dois regimes de preço nesta vila. O ensaio não estima mortalidade, sustentabilidade ou convergência de preços.

## Mercado por lar, em 30 dias

As três larguras deram os mesmos números. Cada política tem 750 observações de lar e dia. A tabela conta uma vez cada observação. A faixa usa o menor e o maior lance do período. Estoque e dívida vencida são saldos ao fim do dia 30. A falta de refeição e a fome contam dias por pessoa. Fome significa déficit de pelo menos 1.000 pontos no fechamento do dia.

| Lar | Regra | Lances | Faixa | Recusas | Compras | Refeições | Sem refeição | Fome | Estoque | Vencido |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Todos | fixo | 2532 | 4–5 | 2538 | 342 | 1038 | 2465 | 2880 | 0 | 24 |
| Todos | aprendido | 414 | 3–7 | 2466 | 414 | 1110 | 2402 | 2880 | 0 | 241 |
| 1 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 1 | aprendido | 2 | 4–5 | 58 | 2 | 4 | 58 | 60 | 0 | 4 |
| 2 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 2 | aprendido | 29 | 3–5 | 31 | 29 | 31 | 31 | 60 | 0 | 3 |
| 3 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 3 | aprendido | 2 | 4–5 | 58 | 2 | 4 | 58 | 60 | 0 | 4 |
| 4 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 4 | aprendido | 31 | 3–5 | 29 | 31 | 33 | 29 | 60 | 0 | 3 |
| 5 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 5 | aprendido | 2 | 4–5 | 58 | 2 | 4 | 58 | 60 | 0 | 4 |
| 6 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 6 | aprendido | 31 | 3–5 | 29 | 31 | 33 | 29 | 60 | 0 | 3 |
| 7 | fixo | 0 | — | 0 | 0 | 300 | 0 | 0 | 0 | 0 |
| 7 | aprendido | 0 | — | 0 | 0 | 300 | 0 | 0 | 0 | 0 |
| 8 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 8 | aprendido | 31 | 3–5 | 29 | 31 | 33 | 29 | 60 | 0 | 3 |
| 9 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 9 | aprendido | 2 | 4–5 | 58 | 2 | 4 | 58 | 60 | 0 | 5 |
| 10 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 10 | aprendido | 31 | 3–5 | 29 | 31 | 33 | 29 | 60 | 0 | 4 |
| 11 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 11 | aprendido | 2 | 4–5 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 12 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 12 | aprendido | 31 | 3–5 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 13 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 13 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 14 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 14 | aprendido | 31 | 4–7 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 15 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 15 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 16 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 16 | aprendido | 31 | 4–7 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 17 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 17 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 18 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 18 | aprendido | 31 | 4–7 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 19 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 19 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 20 | fixo | 0 | — | 0 | 0 | 300 | 0 | 0 | 0 | 0 |
| 20 | aprendido | 0 | — | 0 | 0 | 300 | 0 | 0 | 0 | 0 |
| 21 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 21 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 22 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 22 | aprendido | 31 | 4–7 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 23 | fixo | 31 | 4–5 | 59 | 1 | 3 | 58 | 60 | 0 | 2 |
| 23 | aprendido | 2 | 4–6 | 58 | 2 | 4 | 57 | 60 | 0 | 4 |
| 24 | fixo | 60 | 4–5 | 30 | 30 | 32 | 29 | 60 | 0 | 0 |
| 24 | aprendido | 31 | 4–7 | 29 | 31 | 33 | 28 | 60 | 0 | 3 |
| 25 | fixo | 1531 | 4–5 | 1559 | 1 | 53 | 1508 | 1560 | 0 | 2 |
| 25 | aprendido | 53 | 4–4 | 1507 | 53 | 105 | 1456 | 1560 | 0 | 162 |

O relatório suplementar usou o mesmo consumidor e supervisor em nova admissão, acrescentando `--periods` após o caminho do supervisor. A coleta adicional repetiu o resumo e os 2.052 despachos da passagem comum. As 4.500 linhas de dados coincidiram entre as larguras para cada combinação de política, dia e lar. Os fluxos de uma única largura conferem com os saldos diários. A saída completa tem SHA-256 `f4318850bbcb3503cca79a05a9e9e51cb6da0509842ab821f113514f1ab6b20a` e o traço de despachos `628d62dfc5ad2e9e81f44182919de17e5a3759adc57055c51346b358af10121e`. Para reproduzir as colunas, use a [leitura complementar](<../../engineering/household-market.md#leitura-complementar-por-período>).

A medição suplementar levou 103,146 s. O nível mínimo foi 81, com pressão normal, em 3.536 amostras. O extrator local esperava os campos do JSON em ordem fixa e falhou ao recolher os dados. A leitura por nome, testada com chaves reordenadas, recuperou as saídas originais sem repetir o ensaio. Conferimos os hashes da transferência e do CSV. O SHA-256 do CSV é `af2164202568d9578c36e0234b931eb5e4bace515059643bf1871cbb6e6ca661`.

As 72 refeições adicionais reduziram de 2.465 para 2.402 os dias por pessoa sem refeição. Em ambas as políticas houve fome ao final de 2.880 dos 3.000 dias por pessoa. A dívida vencida passou de 24 para 241 moedas. O aumento de compras coexistiu com fome persistente e mais dívida em atraso.

## Tentativas e revisão

Os primeiros testes acusaram a ausência da API, do programa 23, da jornada de vários ciclos e do plano. A primeira leitura de um quadro de teste de seis porções falhou porque a preparação usava um único ciclo na triagem. A correção conservou o intervalo comprovado, com o compromisso agregado na triagem e a receita por porção na liquidação. Os programas anteriores de jornada, relógio e produção conservaram as identidades.

Os testes de regressão protegem a alocação inicial, o desgaste, a origem do lote e a identificação da tentativa. O auditor público aceitava a troca do vendedor de um bilhete. Um lance adulterado no maior inteiro de 32 bits também provocava transbordamento. O leitor agora confere os limites antes da soma, identifica as partes e a data, verifica a concessão e confronta reservas, parcelas e direitos com os saldos. As respostas de outro corte são recusadas.

A revisão do programa 23 adicionou a recusa de principal acima de quatro moedas, custódia simultânea a uma dívida da mesma pessoa e venda sem produção suficiente. O quarto controle recebe um quadro truncado. A fonte final `01a0c64ec1dcb59c66318d4f43da88033f4af400b0aa21a623322a59c1e0e6dc` passou por duas construções independentes no M1. Os bytes de LLVM, AIR e biblioteca coincidiram, com 68 armadilhas terminais. A revisão preliminar de 61 armadilhas foi substituída.

No Linux, formatação, Clippy, 1.850 testes Rust sem falhas ou ignorados, grafo, 61 testes do coletor e 19 de integridade da ponte passaram. O mínimo amostrado na verificação completa foi de 17.907 MiB disponíveis. A limpeza retirou os 1.456 arquivos gerados, com 2.753.568.999 bytes. O último ajuste de organização do relatório passou também no Clippy dirigido. A suíte integral da ponte requer o M1. A tentativa no Linux encontrou ausência de xcrun e divergência de identidade nos módulos históricos compilados para outro ambiente. Os limites de validação foram preservados.

Na revisão local `8eacf446f8d19000083e684225e381c91e62d561`, Rustdoc passou sem avisos. Com todos os arquivos novos incluídos, a cobertura local chegou a 2.351 de 3.106 ramos do núcleo e 1.484 de 1.548 linhas novas. A integração com prática e retomada preservou 35 bibliotecas e 23 identificadores de programas sociais. A revisão sincronizada passou nos 69 testes do coletor e 20 controles de integridade da ponte. Os 1.968 testes Rust passaram no Linux, com formatação, Clippy, grafo e mínimo amostrado de 17.760 MiB disponíveis. A limpeza retirou 1.488 arquivos com 2.852.611.772 bytes.

A [CI da revisão 24f019c6](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53231552197/job/164845588664) passou nas 12 verificações. O Linux aprovou 1.968 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 34132/38599 linhas e 4200/5448 ramos.

## Perfil e coleta

A revisão `24f019c6a738462e948bd4619785a56b5b2d4a0e`, árvore `08d41c77e846c774d00a355d238f4a796ce249b1`, inclui a base `12bd714094e83511228cbac0ea802dc00296a482`. O [consumidor](<../../../crates/engine/examples/check_households.rs>) seguiu o [plano](<../../../scripts/metal/plans/households.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T01:48:21Z` e `2027-01-02T02:02:30Z` (849 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 82 com pressão 1. Cada modo completou 2052 despachos e 2061 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 107335524 |
| Validação de shaders | 118863781 |
| Balanço de recursos | 110003878 |
| Medição das margens | 111794170 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 311 | 3256 / 3417 / 4008 | 31700 / 60493 / 407976 |
| História | 1 | 64 | 372 | 518,0 / 673 / 1960 | 29169,5 / 60497 / 71262 |
| Sociedade | 4 | 64 | 1 | 1782 / 1782 / 1782 | 54385 / 54385 / 54385 |
| Sociedade | 1 | 128 | 311 | 3234 / 3418 / 3860 | 33541 / 42299 / 64510 |
| História | 1 | 128 | 372 | 520,0 / 591 / 1020 | 31001,5 / 39753 / 76050 |
| Sociedade | 4 | 128 | 1 | 1796 / 1796 / 1796 | 28859 / 28859 / 28859 |
| Sociedade | 1 | 256 | 311 | 3230 / 3404 / 3637 | 31508 / 36002 / 47968 |
| História | 1 | 256 | 372 | 517,0 / 652 / 1018 | 28977,0 / 34404 / 58939 |
| Sociedade | 4 | 256 | 1 | 1643 / 1643 / 1643 | 29852 / 29852 / 29852 |

O maior comando durou 4008 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 407976 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 30539776 com teto de 4 GiB e a memória disponível mínima foi 13303661199 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 35 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `fa24077e429f5f0b0553b554caf036db509b95e45c3e73f2fed6dbf119dc143d` |
| Supervisor | `911f9226630a75016643cfcccac2c0ecee717c8c8dcc6ed97862dab94261dfac` |
| Consumidor | `c5e53996700d3afd247dea445fe44a4887047b905fca52a3fad76ee7285ce75f` |
| Saída comum | `c21d9af460d8a4aeef4a0b491c0922e278846bc22110dae6abd0f35a14a0fca0` |
| Registro bruto conferido | `303f076cd112ecf9da688e52825dc4a0c0e427f578370058891f61a546f70b63` |
| households.rs | `01a0c64ec1dcb59c66318d4f43da88033f4af400b0aa21a623322a59c1e0e6dc` |
| households.metallib | `04873fbaa23814effc4b1c6c7833e03646cfb73ee0c76be36404a3526c032532` |
| shifts.rs | `597af4f554e360f4ceeda63d1998af430d7a211998cd50958ac439863aef8d7f` |
| shifts.metallib | `a6670d699e0e79a5c9d282d706f49b04a6bf834e7738c0d9c669ff37d613d8cb` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |
| production.rs | `7a0c907724185f9694404e8cadce834afcc1e921cf091030e096ae948b8a83b2` |
| production.metallib | `d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/258/head` e confira a árvore com `git rev-parse 24f019c6a738462e948bd4619785a56b5b2d4a0e^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh households "$DESTINO" 12bd714094e83511228cbac0ea802dc00296a482` e `python3 -B scripts/metal/record.py households "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
