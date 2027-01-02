# VIV-05

Perfil gpu

O [circuito de notícias](<../../engineering/local-bulletins.md>) usa o primeiro dia da formação de VIV-04 com 100 moradores. O [consumidor](<../../../crates/engine/examples/check_bulletins.rs>) repetiu a conversa a partir da mesma venda e do mesmo registro de presença.

- T1 · A GPU selecionou uma compra de cinco moedas com uma paga na entrada e quatro a prazo. Somente a testemunha começou com a experiência direta. A primeira fala alcançou seis ouvintes com uma versão incompleta. Outros seis perceberam fragmentos. O alcance de um metro deixou um ouvinte e um fragmento. A porta fechada, a janela de um segundo e a exigência de interesse acima da motivação registrada impediram a fala. Cada silêncio preservou as leituras anteriores.
- T2 · A versão inicial omitiu o parcelamento. O retorno do relato preservou a origem única e a memória da testemunha. A correção alcançou dois dos seis ouvintes e os outros quatro mantiveram a versão anterior. Um limite de oferta de cinco moedas caiu para uma e voltou a cinco após a correção. A proposta de quem ficou de fora não recebeu informação privada da venda.
- T3 · A conversa avançou três vezes com o jogo ausente. A repetição intercalou 300 leituras individuais por largura. Os registros, as lembranças, as relações de causa e as próximas ofertas coincidiram. As três larguras incluíram os quatro quadros negativos do dispositivo.

## Controles e limites

A entrada de mercado aponta para o pagamento e a obrigação do diário. Os testes de transporte falharam quando duas entregas de cinco moedas foram substituídas por quatro e seis. Conferir apenas o total deixava passar essa troca. O vínculo individual passou a recusar também omissão e inversão. Os testes reproduziram a troca de uma janela aberta por uma fechada e uma alteração de um segundo na ida do bilhete. A leitura confronta os dados com a janela e o trajeto autorizados.

A prova física acompanha a notícia de uma venda. O efeito da reputação na escolha de prestador depende de OFC-03. Os limites de oferta medem uma intenção de contratar. Uma conversa só mede os canais e participantes daquele acontecimento e daquele local.

## Tentativas e revisão

Os primeiros testes identificaram a ausência da API, do programa 25, da ponte e do plano. Duas compilações independentes no M1 conservaram os mesmos bytes de LLVM, AIR e biblioteca. A revisão confirmou 67 entradas e 45 armadilhas terminais.

Na revisão local, formatação, Clippy, grafo, 1.993 testes Rust sem falhas ou ignorados, 71 testes do coletor e 21 controles da ponte passaram. A cobertura chegou a 918 em 945 linhas novas e 2.733 em 3.486 ramos do núcleo. Rustdoc recusou um alvo explícito redundante na primeira revisão `674eea948bca49dde7918a3ef044bac3dbab1719`. A revisão `0f7dcc0da7d9c1bcbc2b141ef9bdd3c1e6a104ee` removeu a redundância e passou sem avisos.

A revisão sincronizada passou em 2.035 testes Rust no Linux local. O mínimo amostrado foi 11.301 MiB disponíveis. A limpeza retirou 1.564 arquivos com 3.011.773.027 bytes.

A [CI da revisão fe6d9b6b](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53240731521/job/164875147904) passou nas 12 verificações. O Linux aprovou 2.035 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 36021/40711 linhas e 4460/5748 ramos.

## Perfil e coleta

A revisão `fe6d9b6b7ff1b3f056fb523b8b75fe536700c559`, árvore `850a57310e657c01794865ae5fdf064d34b88e8b`, inclui a base `11ddd4d92c2c2ef882815b74eaf5219ffacc7443`. O [consumidor](<../../../crates/engine/examples/check_bulletins.rs>) seguiu o [plano](<../../../scripts/metal/plans/bulletins.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T03:16:28Z` e `2027-01-02T03:23:23Z` (415 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 96 despachos e 105 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 5673884 |
| Validação de shaders | 6523600 |
| Balanço de recursos | 4933811 |
| Medição das margens | 5820464 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 19 | 985 / 3453 / 3453 | 30987 / 420894 / 420894 |
| História | 1 | 64 | 12 | 521,5 / 665 / 665 | 28878,5 / 33740 / 33740 |
| Sociedade | 4 | 64 | 1 | 708 / 708 / 708 | 33546 / 33546 / 33546 |
| Sociedade | 1 | 128 | 19 | 999 / 3397 / 3397 | 30566 / 36399 / 36399 |
| História | 1 | 128 | 12 | 520,0 / 673 / 673 | 28996,0 / 33382 / 33382 |
| Sociedade | 4 | 128 | 1 | 679 / 679 / 679 | 29613 / 29613 / 29613 |
| Sociedade | 1 | 256 | 19 | 1006 / 3564 / 3564 | 29549 / 55485 / 55485 |
| História | 1 | 256 | 12 | 522,5 / 570 / 570 | 28708,5 / 35508 / 35508 |
| Sociedade | 4 | 256 | 1 | 827 / 827 / 827 | 29250 / 29250 / 29250 |

O maior comando durou 3564 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 420894 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 23461888 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 37 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `38a5ab8d2fb1c9082a6bff95dc4a11115f30198eb897442d6b35f75c81380988` |
| Supervisor | `cb7b9334d73029f83021682ad571640a0dcdfcbe222c7a99639279e51918cff5` |
| Consumidor | `e9f4e66a082cc9b3fee9f82d8d518f96e405e8e8104c6b51cb3188df8e494ee0` |
| Saída comum | `a49e07de6adadefb563fb493fa5ab780ece5d9c11822c857a78ad316cc96d7d8` |
| Registro bruto conferido | `2bc0500104cfcbf20e2f4035298531e7b451f57a1cc9ed78660d50bfa23acddc` |
| bulletins.rs | `5ad885b515669028994fccbfa370a4f157f64d2d34f729b9d8a07724333c8471` |
| bulletins.metallib | `0cacbcbad6dcf18c8b894a8a16efcf402922a2673e5d324360ba9a92e0fcae64` |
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

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/261/head` e confira a árvore com `git rev-parse fe6d9b6b7ff1b3f056fb523b8b75fe536700c559^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh bulletins "$DESTINO" 11ddd4d92c2c2ef882815b74eaf5219ffacc7443` e `python3 -B scripts/metal/record.py bulletins "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
