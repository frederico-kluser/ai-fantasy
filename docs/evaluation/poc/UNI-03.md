# UNI-03

Perfil gpu

A [sessão de jogo](<../../engineering/local-session.md>) apresentou a caminhada paga e o serviço da vila em duas origens independentes. Os controles usaram a semente 91.

- T1 · O consumidor consultou as operações e os locais, informou a posição e mudou a área ativa. O morador 7 saiu do local 3 no segundo 111 pela rota 3. A caminhada durou oito segundos, com pausa no segundo 112 e chegada ao local 1 no 119. O estado final coincidiu com o avanço sem mudança de foco. A testemunha no destino observou só a chegada, sem causa nem trajeto. O relógio e o cursor do apresentador ficaram inacessíveis à testemunha.
- T2 · Na ação 400 do ramo 5, revisão 80, a reconexão pelo cursor preservou a tentativa no segundo 119. Reenviar o bloqueio recuperou o mesmo recibo, sem novo evento. A chegada contraditória e as respostas entre ramos foram recusadas. A reavaliação do acesso manteve uma porção em custódia e produziu um único seguimento no segundo 120. No ramo filho a chegada entregou a porção.
- T3 · A versão recusou o serviço 99 sem publicar uma entrega. A visita ao mercado saiu do local 3 no segundo 10 e retornou no 34. Só o caso visível mostrou o balcão 11 no segundo 20. Ambas as visitas terminaram com a mesma entrega privada, uma porção em transporte, três recibos e saldos de três e doze moedas. Um pedido duplicado foi recusado. Três entradas inválidas num lote de cinco foram rejeitadas em cada largura.

A reconexão usa o processo vivo e a perspectiva atribuída pelo coordenador. Cada sessão trata uma tentativa. O consumidor não recebe controles de criação, fórmulas, edição de memória ou seleção de regras pelo foco. Este ensaio não demonstra persistência após encerrar o processo, um servidor em outra instalação ou o funcionamento autônomo da vila.

## Tentativas e revisão

Os testes iniciais detectaram a falta da API, do registro Metal e do plano. Quatro casos de horário e posição passaram a rejeitar fatos incompatíveis. O coletor recusou a ausência ou troca de qualquer das oito entradas de programa do ensaio. Duas compilações independentes do programa 20 no M1 produziram os mesmos bytes, com 23 saídas terminais de falha. O [histórico de desenvolvimento](<../../engineering/local-session.md>) registra a interrupção por pressão no Linux e a repetição inicial com 1.732 testes.

A [CI inicial](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53220759689/job/164810569822) apontou três links sem destino em Rustdoc. A qualificação dos caminhos corrigiu os três erros. O limpador automático preservou o diretório da documentação ao encontrar o arquivo de identificação do Rustdoc e as licenças dos recursos estáticos. O inventário dos arquivos identificou as saídas geradas e permitiu descartar exclusivamente esse alvo. A [CI com a retirada](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53221509670/job/164813040234) aprovou 1.783 testes.

Após a integração das biografias, uma execução do host foi interrompida por pressão durante o Clippy. A conferência de propriedade, conteúdo e uso permitiu retirar o alvo interrompido de 545 arquivos e 55.706.384 bytes. A nova admissão manteve os limites. Passaram a formatação, o Clippy, os 1.808 testes Rust, o grafo, 57 testes do coletor e 17 da ponte. A memória disponível mínima amostrada foi 13.711 MiB. A limpeza automática removeu 1.373 arquivos e 4.856.529.981 bytes.

A [CI da revisão 9151d829](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53223535277/job/164819644394) passou nas 12 verificações. O Linux aprovou 1.808 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 30197/34252 linhas e 3749/4934 ramos.

No M1 passaram 47 testes de construção, 30 do coletor e quatro da sessão. O supervisor externo registrou 17.148 amostras, com nível de memória mínimo de 80 e pressão 1.

## Perfil e coleta

A revisão `9151d829b21dd6ea5abc12f4026a0e798b0a2403`, árvore `d9558fa00e248fea594733c4871c617a07546a41`, inclui a base `115eca74949c51efdbd0878764ed5aadba862a05`. O [consumidor](<../../../crates/engine/examples/check_session.rs>) seguiu o [plano](<../../../scripts/metal/plans/session.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T00:33:56Z` e `2027-01-02T00:41:39Z` (463 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 80 a 84 com pressão 1. Cada modo completou 396 despachos e 408 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 19070861 |
| Validação de shaders | 23508106 |
| Balanço de recursos | 22697069 |
| Medição das margens | 20832490 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 118 | 522,0 / 692 / 755 | 29315,5 / 35316 / 441905 |
| História | 1 | 64 | 13 | 536 / 1321 / 1321 | 28856 / 41622 / 41622 |
| Sociedade | 5 | 64 | 1 | 506 / 506 / 506 | 31219 / 31219 / 31219 |
| Sociedade | 1 | 128 | 118 | 525,0 / 697 / 998 | 29515,0 / 35697 / 73640 |
| História | 1 | 128 | 13 | 521 / 737 / 737 | 29249 / 35636 / 35636 |
| Sociedade | 5 | 128 | 1 | 728 / 728 / 728 | 36031 / 36031 / 36031 |
| Sociedade | 1 | 256 | 118 | 528,0 / 698 / 1001 | 28997,0 / 36542 / 41766 |
| História | 1 | 256 | 13 | 524 / 743 / 743 | 28646 / 36541 / 36541 |
| Sociedade | 5 | 256 | 1 | 523 / 523 / 523 | 33376 / 33376 / 33376 |

O maior comando durou 1321 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 441905 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 22970368 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 458752 com teto de 5 GiB e a menor margem foi 12884443136 com piso de 2 GiB. O maior preço de reserva foi 65536, o maior volume vivo foi 65536 e a variação máxima foi 65536. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 32 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `cae04a8fef64deeff4bbecebf2c8997627f6e905cb0a936ce474c334866d9544` |
| Supervisor | `39ffe6dd27e451230b377db16ca047b41d5da8b77a40bfba2be758a2b7e02782` |
| Consumidor | `b92a4b5a5809ab54b163360509bb6eb5104848213fe5f3d2d9d77b93dcf5a433` |
| Saída comum | `076193006dc96c41af3cc93343d52a45a88144c864406adb78ac033fc468c672` |
| Registro bruto conferido | `6e96d552be9b174ab60e99502fe3f6392e72a8c4f532e8e990833514fc65535c` |
| session.rs | `28c0c95faed06f6a327b6ef1ce634bdb8105a4bb1d5ab758286aaab6325733c5` |
| session.metallib | `e4de96c30aad809b22c671331feb59d7ba460597a1486bff6f3536f9a02723c1` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |
| services.rs | `fdbc2f1b69f671561c43d6c9701abf24535d10fbb7088265f87e1780d0a86b27` |
| services.metallib | `b9af32c114ac6ef2c1891b502c96c49d381dae6e0365bc7079e73a0a7e4c3212` |
| delegation.rs | `e82b358481deb0b10e2cc2b3fcbd4724b47d153925e8142fc3f46da7127debf1` |
| delegation.metallib | `91214dcf2031bcea03dbd3384b82ea8c554e08b516e65926db42cf2e95d447e1` |
| agenda.rs | `f480523135221c21cd64dd061ca88471d66bba341ed180b2f2bfc98601bf4ccd` |
| agenda.metallib | `856d15d0f280ab93b8b041adb37c001f550e41c332d1baf782569a3294f75af7` |
| appraisal.rs | `d8d46fe3cdd1be613625580a8600bcd67e74fa20e94fec17c0dce4032f17a0fc` |
| appraisal.metallib | `f70f4d3c1c118ba8ae71541399c8113cade059ac9f7adf4312f55f982e37e567` |
| goals.rs | `8e5c29012f298143f4ded724c0e8a718c249da4fd5da11936044a89107221373` |
| goals.metallib | `a35d2070d2859fdee4d0a364df9e2522505ba465815709f6131b3d100fde88aa` |
| pickup.rs | `b07d8f0b5d692bb0bd5e588c75df63183145e6325d0072ff4bef4311a07a67f6` |
| pickup.metallib | `2e5664e024d319f80bfeaa9fdfab3767e558432ca9f8d75fd6d98f6c50a90991` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/254/head` e confira a árvore com `git rev-parse 9151d829b21dd6ea5abc12f4026a0e798b0a2403^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh session "$DESTINO" 115eca74949c51efdbd0878764ed5aadba862a05` e `python3 -B scripts/metal/record.py session "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
