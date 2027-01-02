# VIV-03

Perfil gpu

A [agenda da vila](<../../engineering/resident-shifts.md>) acompanhou a jornada de 100 moradores em uma oficina. A escolha, o deslocamento, os encontros e a liquidação ficaram a cargo da GPU.

- T1 · Na primeira chamada apareceram 46 candidatos, oito moradores priorizaram a fome e um trabalhador completou 600 segundos. Duas unidades de insumos viraram uma porção e o caixa transferiu 600 ao trabalhador. Com a porta bloqueada houve a mesma seleção e nenhuma produção ou remuneração. A falta de caixa também impediu o pagamento.
- T2 · Encerrar o vínculo e manter a vaga aberta reuniu 46 candidatos. O mesmo morador foi contratado e seu saldo passou de 600 para 1.200. Com a vaga fechada, as 100 decisões registraram a indisponibilidade. O ex-empregado conservou 600 e ficou sem vínculo. A dívida permaneceu em três nos dois casos. A reserva do vínculo anterior reduziu a disputa a uma candidatura.
- T3 · Os dois primeiros períodos coincidiram. Mudar a terceira chamada do segundo 7.290 para 7.800 mudou o contratado e alternou os 46 candidatos de cada endereço. Mudaram os trajetos e encontros de 92 pessoas. Oito continuaram ausentes por fome. A permutação das tabelas preservou todos os registros, o relógio e os saldos de cada cenário.

Após três ciclos acabaram os insumos. No dia seguinte os 100 moradores já tinham fome suficiente para recusar trabalho no controle sem alimentação. O ensaio trata de um ciclo por vaga e um encontro por participante na entrevista. Não mede a sustentação da vila durante um mês. O lote de recusas cobriu entrada ausente, identidade duplicada, horário incorreto e censo incompleto.

## Tentativas e revisão

Os testes iniciais detectaram a falta da API, do leitor, da retomada, do plano e das verificações de dependências. Quatro regressões passaram a rejeitar candidaturas incompatíveis com a vaga ou o vínculo. Duas compilações independentes no M1 produziram os mesmos bytes para o programa 21, com 39 armadilhas terminais.

A [primeira CI](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53222946294) apontou um destino de link redundante em Rustdoc. O teste de documentação passou após a correção. A [CI seguinte](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53223607941) recusou a comparação do roteiro com uma base já alterada. A sincronização incorporou as biografias e a sessão local, mantendo a mudança neste PR restrita a VIV-03.

Na revisão sincronizada passaram a formatação, o Clippy, os 1.821 testes Rust, o grafo, 59 testes do coletor e 18 da ponte. Não houve falhas nem testes ignorados no Rust. O menor valor amostrado de memória disponível foi 13.131 MiB. A limpeza automática retirou 1.403 arquivos gerados, com 5.035.544.721 bytes.

A [CI da revisão 65af19fc](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53225347768/job/164825544164) passou nas 12 verificações. O Linux aprovou 1.821 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 30709/34956 linhas e 3798/5030 ramos.

## Perfil e coleta

A revisão `65af19fcdf254eda0368a1af6d25d3df044c0fcc`, árvore `64eb350a0d2ec51473614bebaa2cead1687441b5`, inclui a base `7c3ffa2290c81f43f09eabda5625d921f8ba7a86`. O [consumidor](<../../../crates/engine/examples/check_shifts.rs>) seguiu o [plano](<../../../scripts/metal/plans/shifts.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T00:52:41Z` e `2027-01-02T00:59:49Z` (428 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 83 com pressão 1. Cada modo completou 186 despachos e 195 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 10305171 |
| Validação de shaders | 12532219 |
| Balanço de recursos | 10285117 |
| Medição das margens | 10120905 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 26 | 3238,0 / 3519 / 3524 | 32289,5 / 38828 / 499870 |
| História | 1 | 64 | 35 | 572 / 584 / 585 | 28219 / 32503 / 64116 |
| Sociedade | 4 | 64 | 1 | 580 / 580 / 580 | 32378 / 32378 / 32378 |
| Sociedade | 1 | 128 | 26 | 3275,0 / 3481 / 3523 | 30688,0 / 34636 / 35206 |
| História | 1 | 128 | 35 | 565 / 610 / 611 | 28279 / 32791 / 34667 |
| Sociedade | 4 | 128 | 1 | 577 / 577 / 577 | 31109 / 31109 / 31109 |
| Sociedade | 1 | 256 | 26 | 3243,0 / 3524 / 3532 | 30673,0 / 33885 / 35397 |
| História | 1 | 256 | 35 | 577 / 590 / 597 | 28274 / 32841 / 32904 |
| Sociedade | 4 | 256 | 1 | 584 / 584 / 584 | 28510 / 28510 / 28510 |

O maior comando durou 3532 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 499870 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 23707648 com teto de 4 GiB e a memória disponível mínima foi 13819057274 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 33 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `f425af76eb74755983ec8fd157fc177ffbc35fcf6a4e527d2ebe1bcaf9b59241` |
| Supervisor | `76a2814591ccff7b0ff8a36c905b538c66e50aa5742ec087307a47d7050a2804` |
| Consumidor | `16542ef1a479b99df0a1926fbb415dd2166dd93b435f2d92f7de8615dea07288` |
| Saída comum | `b3a3009c72e52e4fa006c826d4b2d197578af2a6695c2b44787b7e7c0c0bffe8` |
| Registro bruto conferido | `ad026747f77d903dbcee1d9f887fe7d365f21fab50c3f5398bb70ca873a0bc54` |
| shifts.rs | `597af4f554e360f4ceeda63d1998af430d7a211998cd50958ac439863aef8d7f` |
| shifts.metallib | `a6670d699e0e79a5c9d282d706f49b04a6bf834e7738c0d9c669ff37d613d8cb` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| production.rs | `7a0c907724185f9694404e8cadce834afcc1e921cf091030e096ae948b8a83b2` |
| production.metallib | `d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/255/head` e confira a árvore com `git rev-parse 65af19fcdf254eda0368a1af6d25d3df044c0fcc^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh shifts "$DESTINO" 7c3ffa2290c81f43f09eabda5625d921f8ba7a86` e `python3 -B scripts/metal/record.py shifts "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
