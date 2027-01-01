# UNI-01

Perfil gpu

A [vila de referência](<../../engineering/authored-village.md>) pede uma população de 100 pessoas. A importação valida a estrutura no host. O [programa 17](<../../../kernels/src/society/authored.rs>) decide se é possível ocupar a vila e distribui as vagas na GPU. A prova cobre os três critérios da [ficha](<../../engineering/society-dag.md#uni-01>).

- T1 · A entrada conservou os locais 42 e 0, as coordenadas negativas, a escala de 100 cm por unidade, as duas casas, o mercado, a oficina e o lote autorizado. A rota 41 manteve 45 s na ida e a rota 5 manteve 4.294.967.300 s na volta. O lote 7 e a casa 7 continuaram distintos. A ocupação permaneceu separada do mapa.
- T2 · A casa 7 conservou as pessoas 90 e 0 e os saldos 35 e 4. O bem 9 continuou com a pessoa 90. A relação de 0 com 90 e o cargo de 90 permaneceram intactos. O morador 1 recebeu o cargo aberto. A casa 8 recebeu 70 novos moradores e o lote recebeu 28. Os IDs de 0 a 99 apareceram uma vez cada e os 98 novos saldos começaram em zero. Inverter os prédios conservou as atribuições. Só com os dois fundadores o posto aberto continuou vago. Com 110 porções sobraram 10.
- T3 · A importação rejeitou IDs repetidos, disputa de propriedade e ausência de capacidade. O dispositivo diagnosticou uma vaga em falta com 99 camas e também com a casa fixa superlotada. Sem caminho de volta, faltou acesso para dois moradores. Houve diagnóstico específico para um fundador excedente e para cada pedido incompatível de escassez. Com crise solicitada e 60 porções, a vila recebeu as 100 pessoas com déficit de 40. No limite de 128 moradores, a falta de 128 porções foi admitida. No lote misto, cinco recusas preservaram as duas saídas válidas vizinhas.

## Tentativas e alcance

Os [testes de importação](<../../../crates/engine/tests/authored_village.rs>) começaram pela ausência do módulo. Uma referência secundária confundiu o primeiro caso do mercado. Após isolar a mudança, os 19 casos passaram. Um teste anterior do workspace parou sob pressão de memória. A execução completa seguinte aprovou 1.675 testes na etapa de importação. A pressão local voltou a impedir o início da compilação da extensão no Linux. As execuções de host seguiram no M1 com os limites ativos.

O primeiro verificador de compilação leu um comentário LLVM como uma instrução. A inspeção dos 75 caminhos terminais e as duas compilações independentes confirmaram a mesma biblioteca. O primeiro teste Rust da extensão encontrou também arquivos de referência ausentes na cópia de trabalho. A cópia completa isolou os 18 erros esperados de tipos e métodos ainda ausentes. Após a implementação passaram 15 testes de resposta, 26 de transporte, 43 da ponte Metal e 17 do plano e do coletor.

A [CI da revisão técnica](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53207037101/job/164767018164) concluiu os 12 checks com 1.691 testes Rust aprovados no job nativo. A cobertura do host foi de 27.666 em 31.223 linhas e 3.483 em 4.556 ramos.

As cinco configurações viáveis, seis incompatíveis e o lote misto foram repetidos em cada largura. O caso mede alocação inicial com um estoque, até 128 moradores, 16 locais, 32 vias, 32 casas e lotes somados e 32 postos. Uma porção atribuída ainda precisa ser consumida. A simulação econômica do mês e a comparação com CUDA ficam fora desta prova.

A única execução física terminou com código zero em 438,870 s sob monitor independente. Nas 17.841 amostras o nível mínimo foi 69. A primeira exportação terminou com código 1 ao encontrar o caminho temporário do coletor em `probe.log`. A segunda conferiu novamente os arquivos originais e o selo da execução. Somente na cópia para exportação, dez ocorrências do prefixo absoluto do diretório temporário foram substituídas por `TEMP/` em três logs de compilação. A exportação usou as mesmas verificações de privacidade e terminou com código zero. O arquivo de 360.345 bytes teve o mesmo SHA-256 nas duas máquinas. Para evitar a colisão com o filtro, use um diretório temporário privado chamado `scratch` sob `.work` e fora do destino da coleta.

## Perfil e coleta

A revisão `22780625033a095b8433759ba677b42c317cab01`, árvore `391feeb5e69b55ecdf222b48babbb648a182b957`, inclui a base `24ef057b5c953a50807586498b10bf3cd4e1b4f9`. O [consumidor](<../../../crates/engine/examples/check_authored.rs>) seguiu o [plano](<../../../scripts/metal/plans/authored.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-01T22:09:56Z` e `2027-01-01T22:17:15Z` (439 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 73 a 76 com pressão 1. Cada modo completou 36 despachos e 54 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 2621030 |
| Validação de shaders | 2215774 |
| Balanço de recursos | 2252405 |
| Medição das margens | 2387609 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 11 | 592 / 730 / 730 | 32942 / 381378 / 381378 |
| Sociedade | 7 | 64 | 1 | 448 / 448 / 448 | 28540 / 28540 / 28540 |
| Sociedade | 1 | 128 | 11 | 595 / 738 / 738 | 28472 / 32901 / 32901 |
| Sociedade | 7 | 128 | 1 | 443 / 443 / 443 | 28629 / 28629 / 28629 |
| Sociedade | 1 | 256 | 11 | 578 / 714 / 714 | 29152 / 34779 / 34779 |
| Sociedade | 7 | 256 | 1 | 453 / 453 / 453 | 28025 / 28025 / 28025 |

O maior comando durou 738 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 381378 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 22495232 com teto de 4 GiB e a memória disponível mínima foi 12616466432 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 491520 com teto de 5 GiB e a menor margem foi 12884410368 com piso de 2 GiB. O maior preço de reserva foi 98304, o maior volume vivo foi 98304 e a variação máxima foi 98304. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 29 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `85cc1392772ee395069dd98ad1165e2dc02c5fbca78860439115376df9630d07` |
| Supervisor | `b9d1bdcc1aa5899d2b612b3c4f60528f6cbead2eef95bcf4df1d8e2f321ab0e2` |
| Consumidor | `48bc65cc830f946f8b4068380d9e684bba4f164700c6d49fd018dd6a1a22d5b3` |
| Saída comum | `e346f6cc977924f0813ab19134a3ea21731608ecd58ec79d7737a7cdef577400` |
| Registro bruto conferido | `534d7d74447ebc1746604b1bce0a6fbefe8d28531c0c3d79ffcc72e887d6b815` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/249/head` e confira a árvore com `git rev-parse 22780625033a095b8433759ba677b42c317cab01^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh authored "$DESTINO" 24ef057b5c953a50807586498b10bf3cd4e1b4f9` e `python3 -B scripts/metal/record.py authored "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
