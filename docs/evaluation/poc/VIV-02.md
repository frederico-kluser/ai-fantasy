# VIV-02

Perfil gpu

O [ensaio de biografia e lembrança](<../../engineering/native-biography.md#continuação-privada-de-viv-02>) usou a semente 91, a pessoa 7 e duas histórias com o mesmo prefixo. O coordenador manteve as causas técnicas fora da memória usada para decidir.

- T1 · A raiz reuniu 68 fatos, 68 recibos e 68 experiências. Os fatos do mesmo destinatário apareceram em páginas de 63 e 5 ou de 64 e 4, na ordem de 1 a 68, sem lacunas nem repetições. Os filtros dos dias 15 e 16 e do local 42 devolveram os eventos 64 e 65. As causas 63 e 64 recuperaram respectivamente 64 e 65. Os recibos mostraram os atores 11 a 78 sem origem técnica. A consulta sobre refeição recuperou o episódio 68.
- T2 · O episódio 64 reteve um reforço e relevância de 5.000 pontos, com fidelidade abaixo de 5.000. O diagnóstico autorizado identificou o ator 74. Dez leituras alternadas mantiveram a fonte ausente na memória da pessoa 7, os bytes do arquivo e o próximo sorteio. O episódio 65 ainda conservava o local 42.
- T3 · No corte de 64 eventos a fonte ainda era conhecida. O evento 65 ocorreu no local 42 do ramo 1 e no 77 do ramo 2, com as 64 origens anteriores preservadas. A tentativa de exceder a capacidade da biografia e a de exceder a memória preservaram o arquivo. Um processo filho reabriu os dois ramos. Após o relato do episódio 65 no ramo original, os bytes coincidiram com o avanço direto. O ramo alternativo permaneceu idêntico à geração salva.

O [perfil da memória](<../../engineering/native-recall.md#capacidade-e-continuação>) comporta até 68 episódios e 64 reforços por pessoa. A consulta seleciona até oito lembranças. O limite de 68 fatos e 68 recibos vale por raiz integrada. Esta prova mantém um destinatário e canais privados do mesmo coordenador. O arquivo detecta corrupção acidental e pressupõe uma origem confiável. A leitura de seções independentes teve controles de transporte separados.

## Tentativas e controles do host

A versão anterior recusava as duas raízes de 68 registros como inválidas e classificava o episódio 68 como resposta defeituosa. A prova inicial reabria somente o ramo original. Dois testes do plano falharam quando foi exigida também a reabertura do ramo alternativo. O plano ampliado prevê 30 operações de história e 350 de sociedade por largura. Ele exige que as duas gerações voltem do processo filho. As bibliotecas de biografia e memória foram compiladas duas vezes com resultados idênticos por programa.

A [CI da revisão 9a6dc11d](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53209440324/job/164774650436) aprovou 1.716 testes Rust. A cobertura do host chegou a 28.095 de 31.735 linhas e 3.522 de 4.606 ramos. A execução local também aprovou 1.716 testes, o Clippy e o grafo. Passaram 37 testes do coletor e 13 de integridade da ponte antes de sincronizar com VIV-01.

Na primeira combinação descartável dos coletores faltaram os arquivos do supervisor. Na cópia completa, o teste novo reproduziu a busca indevida de uma biblioteca chamada `interrupted`. O nome do plano identifica o primeiro ensaio de retirada. A biblioteca correspondente é `futures`. A correção manteve os dois módulos do plano de biografias e passou nos 47 testes do coletor.

## Conferência após a integração da retirada

A [CI da revisão 7ded7922](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53221327579/job/164812422100) passou nas 12 verificações. O Linux aprovou 1.785 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 29382/33266 linhas e 3680/4834 ramos.

A execução local confirmou os 1.785 testes, a formatação, o Clippy e o grafo. A sincronização preservou a verificação do mês e as bibliotecas de configuração e serviços. O Linux aprovou 53 testes do coletor e 16 da ponte. O Apple M1 aprovou 46 testes de construção e 30 da coleta. O supervisor externo registrou 23.169 amostras durante a qualificação, com nível mínimo de memória 80 e pressão 1.

## Perfil e coleta

A revisão `7ded79222f5e035750491733698d8c178b4a3d82`, árvore `83bfd1a806ec3274492e2fd082b143500da2bc24`, inclui a base `9c15f90af1a335e9f3d6eb0fd58c2d5baf286505`. O [consumidor](<../../../crates/engine/examples/check_biography_life.rs>) seguiu o [plano](<../../../scripts/metal/plans/biography_life.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T00:14:26Z` e `2027-01-02T00:24:28Z` (602 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 84 com pressão 1. Cada modo completou 1140 despachos e 1140 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 58700357 |
| Validação de shaders | 59612882 |
| Balanço de recursos | 57515787 |
| Medição das margens | 57914545 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| História | 1 | 64 | 30 | 582,5 / 774 / 908 | 32956,0 / 38845 / 401888 |
| Sociedade | 1 | 64 | 350 | 579,0 / 3163 / 6362 | 31324,0 / 37949 / 83458 |
| História | 1 | 128 | 30 | 579,5 / 733 / 841 | 28705,5 / 34338 / 38321 |
| Sociedade | 1 | 128 | 350 | 579,0 / 3132 / 6321 | 28936,0 / 34961 / 63259 |
| História | 1 | 256 | 30 | 586,5 / 856 / 864 | 28362,5 / 33102 / 64563 |
| Sociedade | 1 | 256 | 350 | 579,0 / 3156 / 6474 | 28616,0 / 33380 / 44836 |

O maior comando durou 6474 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 401888 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 23674880 com teto de 4 GiB e a memória disponível mínima foi 13990855966 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 31 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `ff7befd2b7da1b369e59e5270e6f2f0fd9e2e616b3f80e55dd34be5878fe9b5d` |
| Supervisor | `29d8abfc795ad68af3c45bd7cc9c633f3aac00cfae1bce49d44d7550c64983cd` |
| Consumidor | `4067a15304bdcefed0dfa57faf3bba2207227c7eb042d40760b2cdf0f746d1e8` |
| Saída comum | `06a7a2066caf393fe464c8dba39b2f1db2389ae1462ad30351a6b16eac38c5b9` |
| Registro bruto conferido | `97448e317e7030883110c11e99ac403dcb083065db19e71d1e6a1e9c3171f818` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/250/head` e confira a árvore com `git rev-parse 7ded79222f5e035750491733698d8c178b4a3d82^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh biography_life "$DESTINO" 9c15f90af1a335e9f3d6eb0fd58c2d5baf286505` e `python3 -B scripts/metal/record.py biography_life "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
