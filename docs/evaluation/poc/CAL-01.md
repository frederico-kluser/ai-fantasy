# CAL-01

Perfil gpu

O [perfil de parâmetros](<../../engineering/village-parameters.md>) cumpriu os três critérios de [CAL-01](<../../engineering/society-dag.md#cal-01>). O consumidor usou a chave `0x5a1700000000005b` e a oficina 9.

- T1 · A escolha assistida e os oito campos explícitos produziram a mesma previsão. Com quatro vagas e 48 insumos o teto foi de 24 porções, mesmo ao dobrar a velocidade. Com 96 insumos passou a 48. Reduzir o caixa para 900 limitou a produção potencial a três porções. Sete configurações incompatíveis foram recusadas, inclusive uma estação no local zero.
- T2 · Seis horas decorridas, com uma hora de uso da ferramenta, produziram 1.500 pontos de fome e 2.000 de desgaste. Com 59 segundos a pessoa esperou. Com 60 escolheu comer e com 300 preferiu reparar. Procura, pagamento e retirada frustrada preservaram os déficits. Em hipóteses separadas, a refeição reduziu a fome a 300 pontos e o reparo zerou o desgaste.
- T3 · A vila preservou os dois moradores de origem, completou 60 vagas nas casas e ocupou 38 no lote. Recebeu 20 ferramentas e abriu quatro períodos, sem contratar. A repetição com a mesma chave e a configuração explícita recuperaram a formação. Alterar a parte alta da chave mudou o sorteio e manteve a ocupação. A crise intencional preservou o déficit de 40 porções. Faltando uma cama, a formação foi recusada.

## Tentativas e alcance

A [bateria do leitor](<../../../crates/engine/src/parameters/tests.rs>) reproduziu trocas de proprietário, uma vaga de um segundo, adulterações da folha e do potencial e durações indevidas de refeição e reparo. O coletor recusou a função trocada do programa de ocupação. A inspeção do LLVM no Linux apontou anotações de intervalo. A ponte preservou as operações de mínimo após remover as duas formas da anotação. Duas construções independentes do programa 18 no M1 deram a mesma biblioteca com quatro saídas terminais de falha. As previsões de produção pressupõem a presença de trabalhadores. A contratação, o uso real da estação e a calibração mensal têm provas próprias.

A [CI da revisão `9778b2029b516a8c2ffa8538af811c0b5301464c`](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53214977173/job/164792225220) passou nas 12 verificações. No Linux o job nativo aprovou 1.712 testes Rust com zero falhas e zero ignorados. O host cobriu 28144/31717 linhas e 3530/4614 ramos. A auditoria do PR e do DAG passou também no Linux local. Essa revisão técnica antecedeu a integração de UNI-02. Na preparação do ensaio após a integração, no M1, passaram 46 testes da compilação, 16 do coletor e 2 do plano.

## Primeira tentativa no Apple M1

Plano `parameters`, revisão `9778b2029b516a8c2ffa8538af811c0b5301464c`, base `5dd06920c9faec3cfb939d41b6b632e961cc8883` e árvore `98068bde83c65be0a7a4f914c86f84fa13545abd`.
Execução de `scripts/metal/qualify.sh` iniciada em 2027-01-01 23:19:03 UTC. O registro local fechou em 2027-01-01 23:19:50 UTC.
A admissão inicial registrou nível 69, pressão 1 e 51,87 GiB livres no volume interno.
O monitor encerrou a tentativa ao detectar `memory unavailable 65 1`. A conferência posterior encontrou a trava de execução livre e nenhum arquivo aberto pelo processo.

| Verificação no host | Testes | Saída | Tempo (ms) |
| --- | ---: | ---: | ---: |
| `python3 -B kernels/metal/test_build.py` | 45 | 0 | 56169 |
| `python3 -B scripts/metal/test_suite.py` | 16 | 0 | 162 |
| `python3 -B -m unittest discover -s scripts/metal -p test_parameters.py` | 2 | 0 | 116 |

A coleta parou durante a compilação em modo de lançamento do consumidor.
Nenhum despacho da prova física foi iniciado ou concluído. As medidas de desempenho e equivalência permanecem pendentes.
Manifesto privado da interrupção com SHA-256 `d898bf19d20085466a45657751f180155025d573078f3dd074fccb259aa6ec93`. Registro parcial de qualificação com SHA-256 `e4c927c4afa7d413c9e4458b7dece8c734d58d44d9d3f2a4c36e5ed7b11e1564`.

## Conferência antes e depois de UNI-02

A primeira execução completa na revisão `9778b2029b516a8c2ffa8538af811c0b5301464c`, já com nova admissão, terminou entre 23h31min44s e 23h38min21s UTC. Cada passagem completou 138 despachos e 147 linhas. Em µs os tempos foram 7.763.824 no modo comum, 8.299.263 com validação, 7.756.012 no balanço e 8.108.791 na medição das margens. O maior comando levou 1.843 µs. A menor disponibilidade foi de 13.475.459.891 bytes. O registro bruto validado teve SHA-256 `faec19a21d36c371828f015162ef09727dc576347321aa3b1797a272755e0d05`.

A sincronização acrescentou a biblioteca de viagens ao driver. A [CI do conjunto](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53217583066/job/164800453329) aprovou 1.730 testes Rust sem falhas ou ignorados, cobrindo 28734/32466 linhas e 3594/4716 ramos no host. Uma nova coleta completa, descrita abaixo, confirmou a mesma saída e os mesmos hashes das 30 bibliotecas anteriores. A biblioteca de viagens coincide com a da [prova de UNI-02](<UNI-02.md>).

A primeira suíte local do conjunto parou por pressão de memória durante um teste da auditoria de provas. O alvo de 1.308 arquivos foi identificado, conferido e descartado. Com nova admissão, a formatação, o Clippy, os 1.730 testes e o grafo passaram. O mínimo amostrado foi de 18.056 MiB disponíveis no Linux. A limpeza da segunda rodada removeu os 1.311 arquivos do novo alvo.

## Perfil e coleta

A revisão `54ae58fe494550dcb3983d1f173b899e1c91e0ce`, árvore `5dee41451c9826a2f0e6e51a937308c36e0ef794`, inclui a base `da28b2e78fe890daaea0c2ad75c1294c68b6fee8`. O [consumidor](<../../../crates/engine/examples/check_parameters.rs>) seguiu o [plano](<../../../scripts/metal/plans/parameters.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-01T23:41:27Z` e `2027-01-01T23:48:18Z` (411 s). As sete etapas terminaram com código zero. As sete admissões registraram o nível 84 com pressão 1. Ao longo de 411,972 s, o monitor externo registrou 16.607 amostras, com nível mínimo 83 e pressão 1. Cada modo completou 138 despachos e 147 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 7611176 |
| Validação de shaders | 6915432 |
| Balanço de recursos | 7357758 |
| Medição das margens | 7525191 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 45 | 576 / 1449 / 1516 | 28818 / 36282 / 419216 |
| Sociedade | 4 | 64 | 1 | 579 / 579 / 579 | 29858 / 29858 / 29858 |
| Sociedade | 1 | 128 | 45 | 571 / 1495 / 1531 | 28854 / 32158 / 37202 |
| Sociedade | 4 | 128 | 1 | 576 / 576 / 576 | 29980 / 29980 / 29980 |
| Sociedade | 1 | 256 | 45 | 567 / 1538 / 1647 | 29155 / 31691 / 32472 |
| Sociedade | 4 | 256 | 1 | 577 / 577 / 577 | 31574 / 31574 / 31574 |

O maior comando durou 1647 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 419216 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 22446080 com teto de 4 GiB e a memória disponível mínima foi 13990855966 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 31 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `2b9efbfafe990a731439122d66e1973676f33a2b1ec702414e0c2129ced9c89d` |
| Supervisor | `158dc28bb60515654903d79d2ba7f48d68e8d05cf546bc8c811687e17b80864b` |
| Consumidor | `cb1bd2568c74874627e41292ea2ff8ffb7383e5a80374092898bdfc1cbacfeaa` |
| Saída comum | `845f6c2c3b3ea179877c2f3db91bddbd3bee6df842109f696851c54658b90058` |
| Registro bruto conferido | `719ff2b530ad095c4c3470285ac019f012eb1bc54bce19504aaf4d487673a31a` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/252/head` e confira a árvore com `git rev-parse 54ae58fe494550dcb3983d1f173b899e1c91e0ce^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh parameters "$DESTINO" da28b2e78fe890daaea0c2ad75c1294c68b6fee8` e `python3 -B scripts/metal/record.py parameters "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
