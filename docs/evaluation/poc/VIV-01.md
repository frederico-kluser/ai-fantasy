# VIV-01

Perfil gpu

O [ensaio da retirada](<../../engineering/native-interrupted-pickup.md>) usou a semente 91, oito filas e 100 moradores. A venda de Ana já estava paga. A intervenção mudou apenas o acesso ao balcão na primeira chegada do dia 15.

- T1 · Após a pausa em 1.296.407, a retirada divergiu em 1.296.408. No ramo 3 a porção saiu da custódia. No ramo 4 ela permaneceu reservada. Ana conservou duas moedas e o vendedor dezoito. Em 1.296.409, Ana comeu no primeiro ramo e reduziu a fome em 1.200 pontos. No outro, a fome permaneceu e a retirada ficou pendente.
- T2 · Outro processo reabriu a origem paga e reproduziu os dois futuros. Repetir a resposta devolveu o mesmo recibo. Uma resposta contraditória e a do ramo irmão foram recusadas sem mudar o estado. No ramo 4 a nova retirada em 1.296.410 usou a mesma reserva e o consumo em 1.296.411 encerrou o pedido. Cada ramo terminou com uma porção consumida e um único pagamento.
- T3 · Os 3.000 registros diários de cada ramo coincidiram até o dia 30, incluindo as escolhas e os sorteios seguintes dos 98 moradores ausentes. A retomada inverteu a ordem dos moradores e restituiu os mesmos arquivos do avanço direto em cada ramo. O atraso de dois segundos deixou históricos distintos. O relógio chegou a 2.592.322 com cursores físicos 5 e 7. O saldo e as decisões diárias convergiram.

O caso dirigido mantém o balcão livre após a primeira tentativa. A prova não estima a frequência de bloqueios nem demonstra a origem autônoma de uma compra. A pausa de 4 MiB pressupõe processos do mesmo coordenador de confiança. A proteção contra adulteração externa e a exportação do mundo completo ficam fora deste controle.

## Tentativas e controles do host

Os 12 testes iniciais do canal falharam antes de existir o transporte. Os nove casos novos da continuação falharam com os seis anteriores ainda verdes. A [revisão da retomada](<../../engineering/native-interrupted-pickup.md>) encontrou ainda dois problemas. Um passe válido apenas na primeira chegada poderia acompanhar a segunda tentativa, e um sorteio 70 era aceito após a previsão 7. Os 19 testes anteriores passaram enquanto os dois novos falharam. Após a correção os 21 passaram. O caso dirigido recusa sessões com passe independente antes da submissão e exige que o sorteio corresponda ao previsto. A retomada com passe exige outro contrato de acesso.

A [CI da revisão 0dfdfa56](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53209127073/job/164773727783) aprovou 1.721 testes Rust. O host cobriu 27.885 de 31.511 linhas e 3.530 de 4.624 ramos. A execução Linux em alvo privado confirmou a mesma contagem, o Clippy e o grafo. Passaram ainda 42 testes da coleta e 13 de integridade da ponte Metal. Duas compilações do programa 16 no M1 produziram a mesma biblioteca com cinco caminhos de falha conferidos.

A primeira janela de admissão do Mac foi recusada no nível 53. O monitor não iniciou outra carga durante episódios de pressão 2 nem enquanto o nível ficou abaixo de 66. A espera recomeçou após o encerramento de um observador local por sinal 143. A prova exige quatro leituras seguras consecutivas e pressão 1 antes de cada etapa.

Em 1º de janeiro de 2027, a revisão `0dfdfa56f8d72d453803dd1e5e8b466c2aaf2864` passou em 43 testes de compilação do Metal e 25 do coletor no M1. A qualificação começou às 23h15min23s UTC. Após compilar o consumidor e o supervisor, a admissão de `probe` registrou 69 com pressão 1. O nível caiu para 65 durante a espera da primeira passagem. O supervisor encerrou a tentativa antes do primeiro despacho do cenário. O inventário encontrou o manifesto e as identidades das bibliotecas, nenhum arquivo da execução comum e nenhum processo com arquivos abertos. O ensaio precisa recomeçar em uma nova pasta com nova admissão.

## Nova admissão após a integração da vila

A [CI da revisão 49f0b9ab](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53219391181/job/164806166653) passou nas 12 verificações. O Linux aprovou 1.760 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 28953/32754 linhas e 3641/4784 ramos.

A execução local confirmou os 1.760 testes, a formatação, o Clippy com avisos tratados como erros e o grafo. A sincronização preservou a verificação do programa 16, das viagens e dos parâmetros. Passaram 48 testes do coletor e 16 da ponte no Linux. O M1 executou 46 testes de construção e 25 da coleta. A nova tentativa começou em diretório vazio e concluiu as quatro passagens. O supervisor externo registrou 20.429 amostras, com nível mínimo de memória 78 e pressão 1.

## Perfil e coleta

A revisão `49f0b9ab21d847a3643e20677744cbb67a6aced7`, árvore `d9e4b4635f9fbddd36b8334aa2c4d2c4694a1dd7`, inclui a base `b4ab6143c602932d4d8afbd29a1181e09949dc14`. O [consumidor](<../../../crates/engine/examples/check_futures.rs>) seguiu o [plano](<../../../scripts/metal/plans/interrupted.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-01T23:56:48Z` e `2027-01-02T00:06:18Z` (570 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 900 despachos e 3276 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 45438280 |
| Validação de shaders | 53397315 |
| Balanço de recursos | 46848305 |
| Medição das margens | 47404129 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| História | 1 | 64 | 30 | 547,0 / 717 / 721 | 30399,0 / 63824 / 415552 |
| Sociedade | 100 | 64 | 8 | 677,0 / 849 / 849 | 31727,0 / 37198 / 37198 |
| Sociedade | 1 | 64 | 262 | 523,5 / 693 / 763 | 29523,0 / 36582 / 66257 |
| História | 1 | 128 | 30 | 518,0 / 687 / 691 | 28716,5 / 35790 / 37838 |
| Sociedade | 100 | 128 | 8 | 770,5 / 850 / 850 | 30733,0 / 37397 / 37397 |
| Sociedade | 1 | 128 | 262 | 525,0 / 703 / 855 | 29692,0 / 36094 / 76335 |
| História | 1 | 256 | 30 | 523,0 / 687 / 731 | 29448,0 / 32865 / 34020 |
| Sociedade | 100 | 256 | 8 | 725,0 / 875 / 875 | 31221,5 / 37658 / 37658 |
| Sociedade | 1 | 256 | 262 | 522,5 / 698 / 2346 | 29753,5 / 35848 / 51841 |

O maior comando durou 2346 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 415552 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 33800192 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 1622016 com teto de 5 GiB e a menor margem foi 12883279872 com piso de 2 GiB. O maior preço de reserva foi 1228800, o maior volume vivo foi 1228800 e a variação máxima foi 1228800. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 31 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `ee2bdaad8e8885cb3940bc134c573e8c8c92af2f0b3e05422bd5315aa18e4376` |
| Supervisor | `9540245e59a13c8652be3ec57efad541a364fef51ede9956fd81077529ee9a13` |
| Consumidor | `ae7da2e05d5455948c60ef1e7ef3a9ec338ee717bfb864c86a6f761f2efbbecb` |
| Saída comum | `019897f16603708b5b499bfe6997236954d521db123e7146732aa7a5f07e77cf` |
| Registro bruto conferido | `bec549718e90f9c39217a193e3ef8d13aafff80ccece1a821a30cd2183f82cd9` |
| futures.rs | `534f09a12425ad8af3942266755c1add15bc032f126db17ba67ad506f511a257` |
| futures.metallib | `c0ea31300244619c208ca3f76cd0824e59817bd9a629410fc90f01212446b487` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/251/head` e confira a árvore com `git rev-parse 49f0b9ab21d847a3643e20677744cbb67a6aced7^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh interrupted "$DESTINO" b4ab6143c602932d4d8afbd29a1181e09949dc14` e `python3 -B scripts/metal/record.py interrupted "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
