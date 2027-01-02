# VIV-07

Perfil gpu

O [protocolo](<../../engineering/village-diagnosis.md>) fixou as sementes 7001, 7003 e 7013, o mapa, as entradas, a duração e os critérios antes da coleta. Cada vila de 100 moradores teve 30 dias com o preço aprendido de VIV-04. O [consumidor particular](<../../../crates/engine/examples/check_diagnosis.rs>) acompanhou o trabalho, as compras, as necessidades e os estoques. Os diários e o último estado de cada vila coincidiram nas três larguras.

- T1 · Os 90 fechamentos conciliaram o caixa total de 1.006.039 moedas e o uso dos 4.096 insumos iniciais. Das 3.000 observações individuais em cada vila, 2.880 registraram fome ao fim do dia e 60 registraram trabalho. A produção de 1.440 porções, junto com as 100 iniciais, correspondeu à soma de refeições, perdas e estoque. O maior caixa individual no fim do mês foi de 58.794 a 58.913 moedas de um total de 92.439 nos lares. A concentração de renda em um cenário de escassez é uma hipótese a investigar. Todas as dívidas tiveram direitos correspondentes.
- T2 · A primeira diferença apareceu no intervalo iniciado no segundo 1.296.000, dia 16, no pagamento de uma reserva entregue. A única edição acrescentou uma moeda ao desembolso do comprador em uma cópia. O bilhete do controle identifica o vendedor e o preço de referência. A conta do comprador após as parcelas menos a baixa autorizada correspondeu ao fechamento original. A reexecução a partir do último corte íntegro recuperou o diário e o estado completo de cada vila. O controle permaneceu igual, inclusive o índice dos 31 cortes. A comparação identificou as mesmas partes e valores em cada largura.
- T3 · O auditor aceitava numa cópia 10.001 pontos de fome e uma fração residual de desgaste no teto de 10.000. Os dois testes de regressão falharam antes da correção. Depois, o verificador recusou ambas as alterações, inclusive na vila de investigação e nas duas de verificação. Os controles íntegros passaram. O índice recusou truncamento, perfil incompatível e troca de vila. A tentativa de 31º dia foi recusada sem novo despacho.

## Indicadores de 30 dias

Cada semente expõe 100 moradores em 30 dias. As larguras repetem a mesma série. Fome e ocupação contam dias por morador. Fome é o déficit de pelo menos 1.000 pontos no fechamento. Os valores de caixa incluem só os moradores. Estoques, caixa e dívida são saldos ao fim do dia 30.

| Semente | Com fome | Ocupados | Turnos | Refeições | Perdas | Produção | Compras | Caixa | Maior caixa | Estoque | Insumos | Dívida | Vencido |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7001 | 2880 | 60 | 90 | 1110 | 430 | 1440 | 414 | 92439 | 58794 | 0 | 2656 | 241 | 241 |
| 7003 | 2880 | 60 | 90 | 1112 | 428 | 1440 | 416 | 92439 | 58825 | 0 | 2656 | 241 | 241 |
| 7013 | 2880 | 60 | 90 | 1139 | 401 | 1440 | 443 | 92439 | 58913 | 0 | 2656 | 240 | 240 |

### Alteração deliberada no dia 16

| Semente | Comprador | Vendedor | Caixa inicial | Caixa final | Pagamento | Cópia |
| --- | --- | --- | --- | --- | --- | --- |
| 7001 | 1 | 38 | 456 | 453 | 3 | 4 |
| 7003 | 3 | 45 | 450 | 447 | 3 | 4 |
| 7013 | 1 | 39 | 456 | 453 | 3 | 4 |

## Intervalos de dez dias

As quatro primeiras contagens depois do período e as perdas são somas no intervalo. Cada intervalo contém 1.000 observações individuais, uma por pessoa e dia. Caixa máximo, principal e parte em atraso são valores do último fechamento de cada intervalo.

| Semente | Dias | Fome | Ocupados | Refeições | Compras | Perdas | Caixa máximo | Dívida | Em atraso |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7001 | 1–10 | 960 | 20 | 490 | 194 | 90 | 19634 | 241 | 241 |
| 7001 | 11–20 | 960 | 20 | 310 | 110 | 170 | 39214 | 241 | 241 |
| 7001 | 21–30 | 960 | 20 | 310 | 110 | 170 | 58794 | 241 | 241 |
| 7003 | 1–10 | 960 | 20 | 492 | 196 | 88 | 19645 | 241 | 241 |
| 7003 | 11–20 | 960 | 20 | 310 | 110 | 170 | 39235 | 241 | 241 |
| 7003 | 21–30 | 960 | 20 | 310 | 110 | 170 | 58825 | 241 | 241 |
| 7013 | 1–10 | 960 | 20 | 499 | 203 | 81 | 19673 | 240 | 240 |
| 7013 | 11–20 | 960 | 20 | 320 | 120 | 160 | 39293 | 240 | 240 |
| 7013 | 21–30 | 960 | 20 | 320 | 120 | 160 | 58913 | 240 | 240 |

## Tentativas, controle e limites

O defeito estava na validação de cópias dos recibos. O leitor da GPU já limitava os valores recebidos. Os primeiros testes também confirmaram a ausência da investigação e do plano. Passaram a suíte local de 1.983 testes Rust sem falhas ou ignorados, o grafo, a formatação, o Clippy, 71 testes do coletor e 20 de integridade da ponte. Após acrescentar a segunda adulteração de necessidade ao consumidor, Clippy dirigido e Rustdoc passaram. A cobertura local atingiu 2.620 de 3.372 ramos do núcleo e 117 de 141 linhas novas. A suíte local teve mínimo amostrado de 17.323 MiB e a limpeza retirou 1.504 arquivos com 2.905.094.281 bytes.

A [CI da revisão e3b1058b](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53235838346/job/164859514039) passou nas 12 verificações. O Linux aprovou 1.983 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 34255/38745 linhas e 4228/5486 ramos.

Em nova admissão, o mesmo consumidor com a opção `--indicators` repetiu os 3.150 despachos da passagem comum em 153.613 ms. O nível mínimo foi 80 em 5.208 amostras. Conferimos resumo, traço, 270 linhas diárias e nove incidentes. A saída teve SHA-256 `9920fa1f19547240c2434dfd1cd13ddc2666f98c204b5e8acaaa25f4dbf45285`, o traço `3e8ede3d477400caa2bc71e963ea1e15d10d7979750c8809878fde3c96ae2e71`, os indicadores `d05f9fb7f728c46b1a7091e761dc15712a12d34184f1a4fe5ea7df94848774f2` e os incidentes `b409aa0b1ef9ce4547a79a12c3444090a4d18e4dfea3fb7c471c013b1050c871`.

As três formações usam a mesma planta e os mesmos fundadores. Os totais se referem ao mapa e à regra de preço fixados. O diagnóstico usa a cópia de referência confiável e os cortes em memória, sem reconstruir um diário perdido a partir do índice. O ensaio identifica a primeira divergência de registros e recupera um intervalo. Ele não mede frequência em outros mapas nem inclui as relações de serviço em desenvolvimento.

## Perfil e coleta

A revisão `e3b1058b4d2aa2cc52bfc7340965f49ed47d7863`, árvore `790b9884d99afcf50d87e0a2922d43362c9bd756`, inclui a base `fad274688feaaa050e05f742d91c716dac7d5e0a`. O [consumidor](<../../../crates/engine/examples/check_diagnosis.rs>) seguiu o [plano](<../../../scripts/metal/plans/diagnosis.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T02:28:55Z` e `2027-01-02T02:46:48Z` (1073 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 80 a 81 com pressão 1. Cada modo completou 3150 despachos e 3150 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 169224051 |
| Validação de shaders | 182163414 |
| Balanço de recursos | 155680779 |
| Medição das margens | 169144805 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 474 | 3216,5 / 3419 / 6480 | 31874,0 / 38936 / 378630 |
| História | 1 | 64 | 576 | 516,0 / 578 / 1161 | 29452,0 / 36451 / 77079 |
| Sociedade | 1 | 128 | 474 | 3236,5 / 3499 / 12309 | 34177,5 / 45188 / 76970 |
| História | 1 | 128 | 576 | 520,0 / 628 / 1368 | 32213,5 / 42533 / 68597 |
| Sociedade | 1 | 256 | 474 | 3231,0 / 3399 / 6308 | 31686,0 / 38324 / 65394 |
| História | 1 | 256 | 576 | 517,0 / 670 / 1161 | 29056,5 / 35798 / 88141 |

O maior comando durou 12309 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 378630 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 41746432 com teto de 4 GiB e a memória disponível mínima foi 13303661199 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 35 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `fa24077e429f5f0b0553b554caf036db509b95e45c3e73f2fed6dbf119dc143d` |
| Supervisor | `911f9226630a75016643cfcccac2c0ecee717c8c8dcc6ed97862dab94261dfac` |
| Consumidor | `b738117b505ef9c1e66642297c03d37606f048718eafd20acd95634634453682` |
| Saída comum | `057181e2112460cfd64553135cae73011b33aa2028b75ce63460f3ee83f90c16` |
| Registro bruto conferido | `93708082ace0e95ec4aef1fdd36ef71a68a96974d25ac370471eb4ab9c378b5e` |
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

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/259/head` e confira a árvore com `git rev-parse e3b1058b4d2aa2cc52bfc7340965f49ed47d7863^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh diagnosis "$DESTINO" fad274688feaaa050e05f742d91c716dac7d5e0a` e `python3 -B scripts/metal/record.py diagnosis "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
