# OFC-02

Perfil gpu

O [mercado de reparos](<../../engineering/local-repair.md>) usa a mesma semente e a formação de VIV-04. Um [consumidor externo](<../../../crates/engine/examples/check_repair.rs>) abriu a vila de 100 pessoas, registrou a aula do dia 1 e conservou o mesmo corte antes de comparar uso da ferramenta e concorrência. O mapa determina os deslocamentos e a GPU escolhe quem ensina, pratica, solicita, oferece e recebe o serviço.

- T1 · O primeiro dia teve uma demonstração, dois exercícios e nenhuma entrega comercial. Com um ciclo por turno no dia 2 houve um pedido, 300 segundos de serviço e renda de seis moedas. Com 16 ciclos, as duas ferramentas acumularam 1.920 e 3.840 segundos de uso. Houve dois pedidos de lares distintos, 600 segundos de trabalho e 14 moedas líquidas somadas. A oficina forneceu os insumos. Com alternativa de 20 moedas, os dois prestadores recusaram os serviços. O fechamento alimentar permaneceu idêntico e não houve gasto de material em reparos nesse controle.
- T2 · Um prestador público atendeu os dois pedidos por dez moedas cada. O segundo cliente esperou 600 segundos. A oferta adicional que permaneceu privada deixou as entregas e a primeira oferta inalteradas, com 600 segundos ociosos no outro posto. Ao publicar os dois anúncios, o preço caiu a sete moedas por cliente e a espera do segundo caiu a 300 segundos. Cada prestador teve um cliente e 300 segundos ociosos.
- T3 · Entre os dias 1 e 2, o mínimo de uma entrega classificou os dois aprendizes como praticantes. O mínimo de duas classificou zero. A continuação com e sem as leituras foi idêntica. Em quatro dias o caminho de referência registrou zero, duas, uma e duas entregas. Cada reparo consumiu um insumo, restaurou a ferramenta, conciliou débito e crédito e manteve o saldo da oficina. As quatro entradas inválidas foram rejeitadas em cada largura.

## Limites e tentativas

Só há dois aprendizes e uma oficina. O material sai do estoque da estação, sem cobrança ao prestador. A renda pessoal considera o pagamento recebido. Cada serviço usa 300 segundos e admite uma ferramenta. O ensaio demonstra que a atividade muda com uso e concorrência nesses quatro dias. A avaliação da qualidade e a reputação dos prestadores dependem de OFC-03.

O primeiro teste Rust acusou a ausência da API e do programa 24. O coletor precisou vincular o plano e as bibliotecas. O leitor aceitava uma espera alterada junto com os horários correspondentes. Os testes falharam antes da validação da primeira espera, do intervalo para atendimento repetido e da comparação com a alternativa. A dupla compilação no M1 conservou LLVM, AIR e biblioteca e confirmou 112 armadilhas terminais.

Na preparação da revisão local, formatação, Clippy, grafo e 1.995 testes Rust passaram sem falhas ou casos ignorados. A amostragem mínima foi de 14.305 MiB e a limpeza retirou 1.518 arquivos com 2.908.841.221 bytes. A cobertura local foi de 773 em 979 linhas novas e 2.683 em 3.444 ramos do núcleo. Rustdoc passou na revisão `2ad7548e4dd58cb681d1d65ea6f7ca421c4b1413`. Após combinar o diagnóstico e os reparos, passaram 74 testes do coletor e 21 da ponte.

A revisão sincronizada passou em 2.010 testes Rust no Linux local. O mínimo amostrado foi 16.768 MiB disponíveis. A limpeza retirou 1.534 arquivos com 2.953.524.708 bytes.

A [CI da revisão eccb8a1e](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53239055962/job/164869811399) passou nas 12 verificações. O Linux aprovou 2.010 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 35071/39732 linhas e 4319/5596 ramos.

## Perfil e coleta

A revisão `eccb8a1e53b09cfa6a729d619c4afff8f61d0449`, árvore `635dd368aa66314ca62a36ffc869c29cb735b3bc`, inclui a base `741b1a485c7018ffdc5f166ba9aa397007db6806`. O [consumidor](<../../../crates/engine/examples/check_repair.rs>) seguiu o [plano](<../../../scripts/metal/plans/repair.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T03:00:35Z` e `2027-01-02T03:08:27Z` (472 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 342 despachos e 357 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 16679991 |
| Validação de shaders | 20511671 |
| Balanço de recursos | 18617911 |
| Medição das margens | 18259728 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 67 | 1297 / 3376 / 3502 | 29951 / 38108 / 391739 |
| História | 1 | 64 | 44 | 512,0 / 557 / 668 | 28524,0 / 34366 / 45721 |
| Sociedade | 2 | 64 | 2 | 519,5 / 522 / 522 | 31697,5 / 33838 / 33838 |
| Sociedade | 4 | 64 | 1 | 504 / 504 / 504 | 27790 / 27790 / 27790 |
| Sociedade | 1 | 128 | 67 | 1298 / 3396 / 3518 | 29767 / 35468 / 36212 |
| História | 1 | 128 | 44 | 518,0 / 676 / 679 | 28962,0 / 33170 / 34219 |
| Sociedade | 2 | 128 | 2 | 508,5 / 512 / 512 | 26997,0 / 28875 / 28875 |
| Sociedade | 4 | 128 | 1 | 545 / 545 / 545 | 27740 / 27740 / 27740 |
| Sociedade | 1 | 256 | 67 | 1239 / 3393 / 3554 | 31665 / 42796 / 87543 |
| História | 1 | 256 | 44 | 519,5 / 670 / 676 | 29480,0 / 41517 / 43559 |
| Sociedade | 2 | 256 | 2 | 508,0 / 509 / 509 | 27438,5 / 27485 / 27485 |
| Sociedade | 4 | 256 | 1 | 527 / 527 / 527 | 30359 / 30359 / 30359 |

O maior comando durou 3554 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 391739 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 24674304 com teto de 4 GiB e a memória disponível mínima foi 13303661199 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 36 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `d244f35380e952b0ddabf768abf78e198cdb55f6b78e6aea47cb278d992b9da3` |
| Supervisor | `037fe56771babb1b94a68f33f931a6c0ed48f1106bae3e697ba216b4c1705fe3` |
| Consumidor | `c59d3963ff2aa68e8ca9d2e947c7a79ace7d7ca5bf84116c93ce53ac6e5cc4fd` |
| Saída comum | `9108b13d81398988007fe0a24c3ea10f2c4d5c6f04448948cece87f3da261165` |
| Registro bruto conferido | `9055866dc5f9a29fe28e03b7e2e5afc6f04817a9deb6f9c41d6d6ff99cc800e7` |
| repair.rs | `65710363b0ac56dbe887b3bed92316ea18b9a227f8404bc8bb9d65b7a98efe1e` |
| repair.metallib | `e9681996e6928c59a520a47e9b41bd5dbfe43166402a0e7c3521757c0b7c8c7a` |
| practice.rs | `4b75c8495954faa3af5742303450c4067ca6e2c66f85d788b943d922270247b1` |
| practice.metallib | `96330f766253e1ce87ccd2f04869e314ce8697aa94059ddee70d59a641a448d7` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |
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

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/260/head` e confira a árvore com `git rev-parse eccb8a1e53b09cfa6a729d619c4afff8f61d0449^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh repair "$DESTINO" 741b1a485c7018ffdc5f166ba9aa397007db6806` e `python3 -B scripts/metal/record.py repair "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
