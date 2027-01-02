# EXE-01

Perfil gpu

A [continuação do mundo](<../../engineering/world-archive.md>) usa a semente 91, o perfil `0x4843553100000001` e 100 moradores. O [consumidor externo](<../../../crates/engine/examples/check_world.rs>) transmite o arquivo privado completo para dois processos independentes. Os testes confrontam os bytes do arquivo em memória.

- T1 · O corte anterior à chegada no dia 15 conservou os 1.500 registros diários, uma retirada paga em custódia, o relógio no segundo 1.296.407 e o cursor 3. No ramo 2 ficaram pendentes a revisão 15.400 e a ação 15.408. A consulta do comprador mostrou o valor de três moedas. A do vendedor ocultou o valor nesse canal. Ambos se lembraram do compromisso 15.030.
- T2 · A viagem nos ramos 3 e 4 começou com o mesmo livro, agenda, sorteio, destino e chegada prevista. O jogo devolveu a chegada ou uma porta fechada no segundo 1.296.408. O primeiro ramo consumiu a porção no segundo seguinte. O segundo guardou o direito, refez o plano e consumiu no segundo 1.296.411. Os saldos no dia 16 ficaram em 2 e 18 em ambos. As respostas com outro ramo, outra revisão ou outro ID foram rejeitadas. Uma resposta duplicada recuperou o aviso original. Uma contradição foi recusada. O arquivo de origem permaneceu idêntico.
- T3 · Um processo reabriu o corte e repetiu as duas respostas com o censo na ordem inversa. Os arquivos coincidiram com o respectivo avanço direto. Outro processo reabriu o ramo 4 encerrado e repetiu a resposta sem modificar um byte. Cada ramo teve uma cobrança e um consumo. Os 3.000 registros diários coincidiram, mas as histórias físicas diferiram. O relógio chegou ao dia 30 sem eventos pendentes, com cursores 5 e 7. As três larguras produziram os mesmos arquivos. A versão recusou um perfil incompatível e o corte truncado.

Este cenário dirigido fixa a compra, o comprador 7 e o vendedor 9. A memória particular completa cobre esses dois titulares e os diários cobrem os 100 moradores. O caso de porta fechada no destino exige um novo plano. Uma obstrução a meio caminho ainda não tem fechamento mensal neste perfil. A negociação autônoma e a distribuição do mundo executável dependem de outras provas.

## Tentativas e revisão

Antes da correção, a retomada recusava a observação de porta fechada. Novos testes reproduziram a mistura de ramos, semente incompatível, autorização duplicada, biografia ausente e falta de espaço para o encerramento. A verificação dirigida passou com 663 testes do motor. O Rustdoc sem avisos passou na revisão `ea61a8b61818ab826fff4abff0fd72cc78cefa4e`. A sincronização incorporou os turnos e a prática da oficina, com 67 testes do coletor e 19 da ponte aprovados.

Após sincronizar a base, duas execuções da suíte local recuaram por pressão no Linux. A primeira foi interrompida durante a geração dos quadros do teste de transporte. O identificador do alvo, a origem do executável de teste e as solicitações e respostas gravadas confirmaram o conteúdo, inclusive a última resposta de tamanho zero. A segunda parou durante a compilação. Após conferir dono, inventários, horários, vínculos e ausência de uso, a limpeza retirou respectivamente 1.439 arquivos com 5.261.726.453 bytes e 1.233 com 4.779.581.047 bytes.

Com os mesmos limites de admissão e supervisão, a nova execução retirou apenas os símbolos de depuração do perfil de testes local (`CARGO_PROFILE_TEST_DEBUG=0`). Formatação, Clippy, grafo e 1.881 testes Rust passaram, sem falhas ou casos ignorados. O mínimo de memória disponível amostrado foi 14.903 MiB. A limpeza automática retirou 1.458 arquivos com 2.801.732.675 bytes.

A [primeira CI](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53228794269/job/164836665626) bloqueou a revisão física com 2.345 de 3.144 ramos cobertos no núcleo (74,59% para um piso de 75%). A reprodução local confirmou a contagem. A revisão `cbbc9bc7575110ec0da50278a4a76ec279986cad` acrescentou 58 testes em oito arquivos exclusivos de testes do host. Os 758 testes da biblioteca e o Clippy passaram. A nova medição local cobriu 2.431 de 3.144 ramos do núcleo (77,32%), 20.897 de 23.153 linhas do núcleo e 1.153 de 1.302 linhas novas.

A coleta física pertence a `3eaff5c44c7662115774325dfb22c1db0e4c8074`, pai direto dessa correção de cobertura. Conferimos os binários do consumidor e do supervisor com o registro e extraímos suas entradas dos arquivos de dependências da compilação no M1. Os 512 arquivos de entrada, incluindo fontes, planos, configurações e manifestos, conservaram os mesmos SHA-256 entre as duas revisões. A lista de verificação teve SHA-256 `104570f0719bcd3ee6c17169d2b7b6e423f84323b2b1beb348192043aa585afb`. Os oito arquivos alterados ficaram fora dessas entradas.

A [CI da revisão cbbc9bc7](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53230208008/job/164841289142) passou nas 12 verificações. O Linux aprovou 1.939 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 32534/36933 linhas e 4039/5258 ramos.

## Perfil e coleta

A revisão `3eaff5c44c7662115774325dfb22c1db0e4c8074`, árvore `c113ecf52f2063bbb0bb10445b3d3951989ebbcd`, inclui a base `2b2716ef5764c0e0427e9635569e48fa82a9b61d`. O [consumidor](<../../../crates/engine/examples/check_world.rs>) seguiu o [plano](<../../../scripts/metal/plans/world.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T01:22:14Z` e `2027-01-02T01:34:39Z` (745 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 78 a 79 com pressão 1. Cada modo completou 1491 despachos e 4758 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 75934703 |
| Validação de shaders | 88442909 |
| Balanço de recursos | 81620521 |
| Medição das margens | 84078094 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| História | 1 | 64 | 57 | 556 / 983 / 1235 | 36814 / 74477 / 478331 |
| Sociedade | 100 | 64 | 11 | 700 / 902 / 902 | 41884 / 64386 / 64386 |
| Sociedade | 1 | 64 | 429 | 554 / 759 / 2123 | 37739 / 66058 / 109243 |
| História | 1 | 128 | 57 | 521 / 755 / 801 | 30351 / 49615 / 88305 |
| Sociedade | 100 | 128 | 11 | 681 / 886 / 886 | 31578 / 35043 / 35043 |
| Sociedade | 1 | 128 | 429 | 532 / 735 / 1360 | 30799 / 42934 / 90229 |
| História | 1 | 256 | 57 | 518 / 689 / 696 | 29985 / 39907 / 43850 |
| Sociedade | 100 | 256 | 11 | 703 / 855 / 855 | 31293 / 38222 / 38222 |
| Sociedade | 1 | 256 | 429 | 525 / 709 / 1105 | 29662 / 36459 / 108816 |

O maior comando durou 2123 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 478331 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 38191104 com teto de 4 GiB e a memória disponível mínima foi 12788265123 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 1622016 com teto de 5 GiB e a menor margem foi 12883279872 com piso de 2 GiB. O maior preço de reserva foi 1228800, o maior volume vivo foi 1228800 e a variação máxima foi 1228800. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 34 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `2728d50008b538ab2b4fb79942014ad7d235cc1a601479d9fd9ba976d4218288` |
| Supervisor | `4b96b447af99ded03d64ba2495fc54b10ae9f261770e02b821e10a75d2039fd7` |
| Consumidor | `0419772e6608a650d4002e3914a25ee0b418b4b40c2a62270db6ae4380bfb611` |
| Saída comum | `3061b397335ff12db7a1f1c816373e3c334aed6ea8c1199605be2b811fe55bfa` |
| Registro bruto conferido | `33775483602aad5fdb6393a54f5a5b378013652b8d6a67a51897eac5bf4a9785` |
| futures.rs | `534f09a12425ad8af3942266755c1add15bc032f126db17ba67ad506f511a257` |
| futures.metallib | `c0ea31300244619c208ca3f76cd0824e59817bd9a629410fc90f01212446b487` |
| session.rs | `28c0c95faed06f6a327b6ef1ce634bdb8105a4bb1d5ab758286aaab6325733c5` |
| session.metallib | `e4de96c30aad809b22c671331feb59d7ba460597a1486bff6f3536f9a02723c1` |
| delegation.rs | `e82b358481deb0b10e2cc2b3fcbd4724b47d153925e8142fc3f46da7127debf1` |
| delegation.metallib | `91214dcf2031bcea03dbd3384b82ea8c554e08b516e65926db42cf2e95d447e1` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| pickup.rs | `b07d8f0b5d692bb0bd5e588c75df63183145e6325d0072ff4bef4311a07a67f6` |
| pickup.metallib | `2e5664e024d319f80bfeaa9fdfab3767e558432ca9f8d75fd6d98f6c50a90991` |
| prices.rs | `65bdd204f36811bd93c4b4d8714cde34bec3459e1eae1ad3f7a75dbe077141f5` |
| prices.metallib | `adb27c9ccef32419e89605739446282f97ee48f4d88ee4c5ca9a5e3f1113bdaf` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/257/head` e confira a árvore com `git rev-parse 3eaff5c44c7662115774325dfb22c1db0e4c8074^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh world "$DESTINO" 2b2716ef5764c0e0427e9635569e48fa82a9b61d` e `python3 -B scripts/metal/record.py world "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
