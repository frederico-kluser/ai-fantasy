# EXE-02

Perfil gpu

O [pacote local](<../../engineering/local-package.md>) abriu a vila de 100 moradores e 25 lares da semente 98711. O [manual](<../../../crates/engine/examples/check_package/README.md>) descreve os comandos. O experimento cobre três dias, sete históricos por largura e duas instalações no mesmo Apple M1. A primeira viagem elegível foi uma compra com pagamento integral no primeiro dia, com encontro no local 42 às 4 h. O comprador foi escolhido pela agenda na GPU.

- T1 · A instalação A abriu a formação sem o gerador, a partir de outra pasta, só com utilitários de sistema no caminho de busca. `CAPS` autorizou o avanço inicial e passou a aguardar o jogo durante a viagem. O foco no mercado manteve o jogador em 0. Confirmar a chegada entregou a porção. O histórico integral do terceiro dia coincidiu com a execução interna, inclusive os recibos privados e os sorteios.
- T2 · A primeira diferença entre os resultados físicos ocorreu no fechamento da viagem do primeiro dia. As cotações, os pagamentos e a produção coincidiram. O bloqueio deixou uma porção em custódia. No segundo dia o mesmo comprador voltou ao mesmo vendedor, retirou a comida sem nova cobrança e encerrou a custódia. No terceiro dia já não havia retirada pendente. Reenviar o resultado preservou o registro. Trocar resultado, horário ou chave de ramo foi recusado. As tentativas de editar, gerar, recalibrar e exportar partes da vila preservaram o arquivo.
- T3 · Depois da transferência integral, a pasta A ficou indisponível. Outro processo na instalação B reabriu a pendência do ramo 1 e a bifurcação do ramo 2. Os dois históricos chegaram ao terceiro dia com os mesmos bytes dos respectivos controles diretos. Na sétima execução, B reabriu o bloqueio já gravado e aceitou o reenvio sem repetir o efeito.

O executor entregue inclui as 12 bibliotecas Metal da partida. O servidor não inclui bibliotecas Metal. O executor completo de 38 bibliotecas só participa da formação e dos controles internos. A instalação não distribui o consumidor do ensaio. O pacote usa entrada e saída padrão e conta com o responsável local para proteger as pastas privadas. Os testes não demonstram compatibilidade com outra máquina ou fabricante, nem a resistência a adulteração por quem controla o sistema.

## Arquivos verificados

As duas instalações e as três larguras produziram os mesmos cinco arquivos no modo comum. A cópia compactada usa USTAR e gzip com data zero. A verificação no Linux comparou cada nome, permissão, tamanho e SHA-256 com o inventário das instalações no M1. A tabela permite conferir uma cópia de origem confiável.

| Componente | Bytes | SHA-256 |
| --- | ---: | --- |
| `hc-game` | 1.105.312 | `17fe926edc6faa1b18d1a168c856224d1c81e2cf75349ea62a2eb49cf06082c3` |
| `hc-guard` | 843.536 | `167ebdaa47987b7d093dfbc056e2534cbe98e8a528325f121fbd601b4e177d88` |
| `world.hcu` | 4.929 | `4a2d5ef3b367fbd03e0551d5834d51410560b24a0040ddf152b5812f1c2ab36b` |
| `LICENSE` | 1.073 | `f8c389ac2dc44d907dc84bd798db5889c9f81eebca9cf4dbccc6501e1176cad4` |
| `README.md` | 3.815 | `4ec1d3de0332515fb9fe6a79823dc2033320a23bb799fa5cb89a1c814d8d9edf` |
| Pacote tar.gz | 814.235 | `8c05f68596569101d14dbcba523026e183ccda2f7632484802eb4989ad53a31c` |

## Ensaios de desenvolvimento

A primeira compilação dos testes de abertura e retomada acusou as interfaces de formação, sessão e registro ainda ausentes. Os testes de distribuição detectaram a ausência da conferência dos arquivos e a tentativa de criar a entrega dentro do projeto. A versão final passou nos 115 testes de scripts Metal e nos 25 controles de integridade do compilador no Linux. A bateria de abertura e transporte passou também no M1 com 939 testes da biblioteca, oito de transporte e três da formação. A cobertura local do núcleo atingiu 27.426 de 30.372 linhas e 3.211 de 4.122 ramos. Das linhas novas do host, 1.542 de 1.689 foram exercitadas.

## Tentativa interrompida

Em 2 de janeiro de 2027, a revisão `9540ab1168b81ea96705559de044500780f25735` iniciou a execução comum na largura 64. O consumidor encerrou com código 101 após 15.282.942 µs. Os primeiros 305 despachos coincidiram com o plano, 219 de sociedade e 86 de história. Depois da formação e dos quatro primeiros históricos, o cliente tentou ler `live.hcu` antes que a instalação B terminasse de reabrir `save.hcu`. A leitura falhou porque o arquivo ainda não existia. O SHA-256 do diagnóstico foi `49cc00da5828dd2fa5c45d41943971ae7714d019c873d09c9219e641b8491466`.

O [teste de regressão](<../../../crates/engine/tests/package_ready.rs>) reproduziu a leitura antecipada com um servidor que publica o corte na primeira consulta. A correção obriga o cliente a aguardar a resposta de `CAPS` antes da inspeção. O teste passou e a qualificação recomeçou em outra instalação com as mesmas regras, semente, plano de despachos e limites.

Na nova execução o transporte da estação de coleta encerrou com código 143 durante a medição. O supervisor e a trava exclusiva continuaram ativos no Mac. Os dois registros da qualificação coincidiram e terminaram com as sete etapas aprovadas e `complete=ok`. Com o dispositivo ocioso, o coletor conferiu os originais em leitura, inclusive o inventário, os selos de cada estágio e o código da revisão. Gerou o anexo em memória sem repetir a simulação. O SHA-256 do registro dessa extração é `580faf8cd38c45c61964c1026fd9bd0cd2176e9a3bd38ab7c028a8d10c6d4bba`. A contagem global de amostras do monitor externo ficou indisponível. As medições de cada despacho e das admissões estão completas.

A revisão sincronizada passou em 2.171 testes Rust no Linux local. O mínimo amostrado foi 12.787 MiB disponíveis. A limpeza retirou 1.825 arquivos com 3.242.190.542 bytes.

A [CI da revisão 5a1847ef](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53255201141/job/164921600267) passou nas 12 verificações. O Linux aprovou 2.171 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 39174/44263 linhas e 4821/6238 ramos.

## Perfil e coleta

A revisão `5a1847eff8e175aa88f89ee6f6c09ed08fa631fd`, árvore `c958c3f2e6ebac7ba4d1fefd267102a9e598a4b2`, inclui a base `feece27b9f900f5a4cb562b5b0b350b049719e8c`. O [consumidor](<../../../crates/engine/examples/check_package.rs>) seguiu o [plano](<../../../scripts/metal/plans/package.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T05:39:09Z` e `2027-01-02T05:51:33Z` (744 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 1581 despachos e 1581 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 73889307 |
| Validação de shaders | 93646253 |
| Balanço de recursos | 73333017 |
| Medição das margens | 76497406 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 381 | 833 / 3408 / 3547 | 28481 / 32356 / 447989 |
| História | 1 | 64 | 146 | 515,0 / 533 / 675 | 28127,0 / 29575 / 41424 |
| Sociedade | 1 | 128 | 381 | 839 / 3417 / 3570 | 28470 / 31449 / 95685 |
| História | 1 | 128 | 146 | 513,0 / 525 / 671 | 28055,5 / 28780 / 32650 |
| Sociedade | 1 | 256 | 381 | 836 / 3460 / 3550 | 27471 / 31274 / 104483 |
| História | 1 | 256 | 146 | 514,0 / 530 / 688 | 27163,0 / 28885 / 30977 |

O maior comando durou 3570 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 447989 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 36765696 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 38 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `7732640e8defbf0f4e06a3394e1c7f2880e994067c2c054910839c30b5b70ce2` |
| Supervisor | `53f54713390305f0f578db706db0386319983b70383453dc57c3a123e16578f0` |
| Consumidor | `d1671fb02fca738224cf70e90612442f5847b7739984a4086abb423eadf5fd1c` |
| Saída comum | `31950d1039d49b44c78b18ca0cccd635b60111e049ff22db01b6c50c12153e3c` |
| Registro bruto conferido | `c2d7f33e7ab62efecb8bbbf7e95eb057b8a93166c2d329f3c9556b6086616698` |
| agenda.rs | `f480523135221c21cd64dd061ca88471d66bba341ed180b2f2bfc98601bf4ccd` |
| agenda.metallib | `856d15d0f280ab93b8b041adb37c001f550e41c332d1baf782569a3294f75af7` |
| session.rs | `28c0c95faed06f6a327b6ef1ce634bdb8105a4bb1d5ab758286aaab6325733c5` |
| session.metallib | `e4de96c30aad809b22c671331feb59d7ba460597a1486bff6f3536f9a02723c1` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |
| shifts.rs | `597af4f554e360f4ceeda63d1998af430d7a211998cd50958ac439863aef8d7f` |
| shifts.metallib | `a6670d699e0e79a5c9d282d706f49b04a6bf834e7738c0d9c669ff37d613d8cb` |
| practice.rs | `4b75c8495954faa3af5742303450c4067ca6e2c66f85d788b943d922270247b1` |
| practice.metallib | `96330f766253e1ce87ccd2f04869e314ce8697aa94059ddee70d59a641a448d7` |
| households.rs | `01a0c64ec1dcb59c66318d4f43da88033f4af400b0aa21a623322a59c1e0e6dc` |
| households.metallib | `04873fbaa23814effc4b1c6c7833e03646cfb73ee0c76be36404a3526c032532` |
| repair.rs | `65710363b0ac56dbe887b3bed92316ea18b9a227f8404bc8bb9d65b7a98efe1e` |
| repair.metallib | `e9681996e6928c59a520a47e9b41bd5dbfe43166402a0e7c3521757c0b7c8c7a` |
| bulletins.rs | `5ad885b515669028994fccbfa370a4f157f64d2d34f729b9d8a07724333c8471` |
| bulletins.metallib | `0cacbcbad6dcf18c8b894a8a16efcf402922a2673e5d324360ba9a92e0fcae64` |
| quality.rs | `eb9e0e7b881861b31ff798f77514a7dafa90c6340ee2c286a6b7ed75c30f358d` |
| quality.metallib | `6820a3c94c9c87773bc893867f24bc3fd3a8eec8d80ffeb16a271a92df8ee0b7` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| production.rs | `7a0c907724185f9694404e8cadce834afcc1e921cf091030e096ae948b8a83b2` |
| production.metallib | `d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/264/head` e confira a árvore com `git rev-parse 5a1847eff8e175aa88f89ee6f6c09ed08fa631fd^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh package "$DESTINO" feece27b9f900f5a4cb562b5b0b350b049719e8c` e `python3 -B scripts/metal/record.py package "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
