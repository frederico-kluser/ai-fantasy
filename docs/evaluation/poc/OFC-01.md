# OFC-01

Perfil gpu

A [oficina de reparo](<../../engineering/repair-practice.md>) acompanha um aprendiz em uma formação de 100 pessoas. O procedimento exige os gestos 4 e 9 nessa ordem. O morador precisa lembrar uma demonstração direta, acertar o exercício e dispor das condições materiais antes de atender um cliente.

- T1 · Conhecer uma sequência incorreta e praticá-la não habilitou o aprendiz. A correção seguida de treino permitiu o serviço. Faltando um segundo, com a pessoa ocupada, sem ferramenta ou sem material, o atendimento ficou indisponível. Lembranças alheias, indiretas ou esquecidas não deram acesso ao procedimento.
- T2 · A destreza inicial de 2.000 passou a 2.600 no treino errado e a 3.140 no correto. Os dois treinos ocuparam 40 segundos e consumiram duas das 48 unidades da oficina. O serviço ocupou mais 300 segundos, elevou a destreza a 3.626 e deixou 45 unidades. A revisão da oficina passou de zero a três. Repetir a entrega foi recusado.
- T3 · A partir do segundo treino, a prática imediata levou a destreza de 3.140 a 3.626. Após um dia de pausa a retomada levou de 3.116 a 3.604. Após 30 dias, de 2.420 a 2.978. A perda de precisão potencial antes do exercício foi de 18 e 540 pontos nas duas pausas. O procedimento continuou conhecido. Cinco consultas antes da retomada longa preservaram o resultado.

As larguras de 64, 128 e 256 aceitaram os limites de 65 e 68 episódios, recusaram o excesso de capacidade e confirmaram as cinco recusas do lote de dez entradas. Esta prova usa uma oficina em série e retornos de exercício definidos no ensaio. Ela não estima demanda, preço, duração do reparo em uso ou reputação.

## Tentativas e revisão

Os testes iniciais detectaram a falta do programa, da API e do plano. O [registro do desenvolvimento](<../../engineering/repair-practice.md>) descreve os controles do leitor, a interrupção por pressão de memória e a nova admissão com os mesmos limites. Duas compilações independentes do programa 22 no M1 coincidiram, com 23 saídas terminais de falha.

Uma execução independente na revisão `b9b208343cc6325356647a719f4b307c1a38174c` confirmou o código de saída zero do supervisor, a formatação, o Clippy com avisos tratados como erros, o grafo e os 1.752 testes Rust sem falhas ou ignorados. A memória disponível mínima amostrada foi 15.250 MiB. A limpeza removeu os 1.327 arquivos gerados com 4.576.211.595 bytes. A repetição esclareceu o erro do comando que mostrava o resumo da verificação anterior.

A [primeira execução no GitHub](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53223043346/job/164818053025) registrou dois destinos redundantes em Rustdoc antes do cancelamento do fluxo. O teste com avisos tratados como erros passou após a correção. A [verificação do roteiro](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53223613370/job/164820052675) recusou a comparação com uma base já alterada. A sincronização incorporou a sessão, a biografia e os turnos da vila.

Em `2032064eb39961278835db041ce4114c37382e28`, cinco testes de consulta reproduziram uma indicação de disponibilidade incompatível com os requisitos. A nova conferência compartilhada pela consulta e pela execução passou nos 27 testes dirigidos. O invólucro de limpeza rejeitou a primeira forma de passar os argumentos do Clippy. A conferência com os mesmos avisos tratados como erros por variável de ambiente passou.

Na revisão sincronizada, passaram formatação, Clippy, grafo, 1.849 testes Rust sem falhas ou casos ignorados, 63 testes do coletor e 19 testes da ponte. O menor valor de memória disponível amostrado no Linux foi 16.005 MiB. A limpeza automática retirou 1.419 arquivos gerados, com 5.134.960.581 bytes.

A [CI da revisão 4f07ea93](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53227148495/job/164831351526) passou nas 12 verificações. O Linux aprovou 1.849 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 31332/35630 linhas e 3842/5086 ramos.

## Perfil e coleta

A revisão `4f07ea933295530b354c43bc82741281631157d3`, árvore `662ea2fb705ca305f2b5699521ec901a6300da44`, inclui a base `4e412cf7d92f94f346caece61a1a943b4b3bb53d`. O [consumidor](<../../../crates/engine/examples/check_practice.rs>) seguiu o [plano](<../../../scripts/metal/plans/practice.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T01:07:21Z` e `2027-01-02T01:14:44Z` (443 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 79 a 80 com pressão 1. Cada modo completou 192 despachos e 219 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 10462269 |
| Validação de shaders | 12261296 |
| Balanço de recursos | 10155552 |
| Medição das margens | 10202086 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 58 | 533,5 / 699 / 1506 | 31670,5 / 44692 / 386027 |
| História | 1 | 64 | 5 | 612 / 689 / 689 | 31311 / 32103 / 32103 |
| Sociedade | 10 | 64 | 1 | 518 / 518 / 518 | 34676 / 34676 / 34676 |
| Sociedade | 1 | 128 | 58 | 521,0 / 714 / 1503 | 28802,5 / 36041 / 39425 |
| História | 1 | 128 | 5 | 514 / 551 / 551 | 28033 / 31982 / 31982 |
| Sociedade | 10 | 128 | 1 | 516 / 516 / 516 | 27314 / 27314 / 27314 |
| Sociedade | 1 | 256 | 58 | 524,5 / 737 / 1643 | 28657,5 / 35226 / 76622 |
| História | 1 | 256 | 5 | 524 / 857 / 857 | 29792 / 32806 / 32806 |
| Sociedade | 10 | 256 | 1 | 507 / 507 / 507 | 27390 / 27390 / 27390 |

O maior comando durou 1643 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 386027 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 23199744 com teto de 4 GiB e a memória disponível mínima foi 13303661199 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 524288 com teto de 5 GiB e a menor margem foi 12884377600 com piso de 2 GiB. O maior preço de reserva foi 131072, o maior volume vivo foi 131072 e a variação máxima foi 131072. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 34 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `2728d50008b538ab2b4fb79942014ad7d235cc1a601479d9fd9ba976d4218288` |
| Supervisor | `4b96b447af99ded03d64ba2495fc54b10ae9f261770e02b821e10a75d2039fd7` |
| Consumidor | `0fa2c960e5bc8cfa7364e42b70d5ac607f2766125c19f2353a5cbb6e51497445` |
| Saída comum | `aef5ba2b8bf2fb6e869611e50de538da455d2a58044d2a3f6fa8dedb4812df14` |
| Registro bruto conferido | `855ec5977d1d4b354abd39a63d70b18093b7f0828177cef630341ae6d6137e8d` |
| practice.rs | `4b75c8495954faa3af5742303450c4067ca6e2c66f85d788b943d922270247b1` |
| practice.metallib | `96330f766253e1ce87ccd2f04869e314ce8697aa94059ddee70d59a641a448d7` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/256/head` e confira a árvore com `git rev-parse 4f07ea933295530b354c43bc82741281631157d3^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh practice "$DESTINO" 4e412cf7d92f94f346caece61a1a943b4b3bb53d` e `python3 -B scripts/metal/record.py practice "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
