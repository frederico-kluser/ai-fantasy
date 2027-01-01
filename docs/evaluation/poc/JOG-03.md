# JOG-03

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_market.rs>) executou a [ficha JOG-03](<../../engineering/society-dag.md#jog-03>) na revisão `1e0b16ea33c8307ddf92d8b84f0422132f2646c0` sobre `2478c9ee50d07ae99e1d441bd67714c3b79c2d3c`. O [roteiro do dia 15](<../../engineering/native-market-game.md>) descreve os pedidos do jogo e os limites da comparação.

- T1 · A visita ao mercado no dia 15 preservou os cortes de 100 moradores, a agenda, os sorteios e os bytes do mês. A execução observada e a autônoma terminaram com cursor 7 e o evento 31 pendente.
- T2 · Os ramos coincidiram na partida, na pausa após dez segundos e na espera pela resposta. A primeira diferença surgiu no segundo 1.296.030. A chegada permitiu pedir a refeição em casa e a porta trancada levou a compradora a procurar alimento perto da porta. Os dois diários chegaram à revisão 18 com um único evento 32 confirmado, cursor 6 e fome 10.000. A reabertura preservou a tentativa. O reenvio idêntico preservou os bytes. O resultado conflitante e a chave de outro ramo foram recusados.
- T3 · Os pedidos públicos de 7 nos dias 10 e 15 chegaram a 8 com tom neutro. A dívida de 100 venceu no dia 12. A confiança caiu para −3.000 e a resposta foi recusa. O medo de 8 passou de 500 para 3.500. A memória do atraso ficou com 8, sem cópia para 0. A quitação do dia 20 zerou a dívida e conservou o histórico da recusa.

## Entradas e limites

A GPU escolheu buscar comida no mercado com uma porção inicial atribuída à pessoa 0. Para testar a caminhada da mesma compradora nos dois ramos, o consumidor registrou o mesmo abastecimento externo de oito porções no total. A distribuição voltou a usar a mesma casa, incluindo agora a pessoa 7. A oficina e a venda anterior permaneceram intactas. O novo plano indicou a rota de 30 segundos até 77.

A prova compara os 30 dias sem intervenção e acompanha os dois retornos físicos até a próxima intenção. Nenhuma das respostas consome alimento. Cada ramo guarda em memória a entrada externa, a chave de ação, HCF1 e HCW1. O teste exige a reabertura dos dois arquivos e a igualdade de bytes do mesmo ramo entre as três larguras.

## Tentativas

Os primeiros testes registraram a ausência do consumidor de negociação e da função de comparação. Os testes de igualdade, mudança anterior ao plano e prefixo incompleto passaram após a implementação. Na exploração física, a largura 64 terminou e a de 128 parou durante a reabertura com `Production(Transport(Worker))` após 632 despachos acumulados. Logo depois, a memória disponível indicava 42% e a pressão estava em nível 2. O anexo conserva a saída parcial. A qualificação integral começou após a recuperação da máquina.

A primeira preparação na revisão ensaiada terminou na verificação de disponibilidade antes de abrir o coletor de despachos. A última amostra registrada foi 66% e pressão normal. O coletor passou a registrar a leitura imediatamente anterior a cada etapa e a voltar à espera se a disponibilidade mudar entre leituras. Preservou os limites de admissão do ensaio e a supervisão por despacho.

Na coleta seguinte, o exemplo terminou com sucesso. O verificador externo divergiu no despacho 209 ao prever que a reabertura intercalava relógio e moradores como no avanço direto. A leitura de HCF1 primeiro confere os 15 recibos de HCJ1. Depois reconstrói a ocupação e os dias. Corrigida a ordem esperada no coletor, a saída preservada conferiu integralmente. A prova abaixo repetiu os quatro modos na mesma revisão, com os mesmos executáveis de referência.

Com a ordem corrigida, a execução comum parou após 630 despachos com `Resident(Transport(Worker))`. O controle de saída encontrou 64% de disponibilidade e recusou a tentativa. O ensaio aguardou nova admissão antes de começar desde o primeiro despacho.

Em nova admissão, a disponibilidade passou de 66% para 65% antes do primeiro despacho. A ocupação retornou `Route(Transport(Worker))`. Para reduzir as partidas durante oscilações, o coletor passou a aguardar seis amostras seguidas com pelo menos 72% disponíveis ou 41 com pelo menos 66%. As leituras são espaçadas por três segundos e exigem pressão normal. A verificação independente do supervisor permanece ativa.

## Prova física

O Apple M1 de 16 GiB executou 1.179 despachos de história por modo, com 32.067 linhas nas larguras 64, 128 e 256. A ordem de cada lote, o dispositivo, a largura e a saída coincidiram com o plano. Os tempos incluem a supervisão e o transporte.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 65.431.481 | Saída de referência |
| Instrumentado | 66.270.884 | Validação de shaders ativa a cada despacho |
| Balanço | 58.888.235 | Nenhum objeto próprio pendente |
| Medição | 64.747.059 | Uso do dispositivo retorna à base |

Nas autorizações, o RSS combinado chegou a 27.312.128 bytes. A menor estimativa de memória disponível foi 12.272.869.048 bytes. O pico indicado pelo dispositivo foi de 606.208 bytes, com margem mínima de 12.884.295.680 bytes. O maior buffer vivo ocupou 212.992 bytes e a variação chegou a 212.992 bytes para uma reserva máxima de 212.992 bytes. O intervalo máximo de submissão até conclusão foi de 4.907 µs e a autorização final levou até 375.214 µs.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e 15 pares de testes íntegros e negativos de VRM-08. As bibliotecas de dispositivo permaneceram inalteradas. As medições valem para o perfil Metal ensaiado. A prova física do perfil CUDA está pendente.

## Reprodução

O [anexo](<JOG-03.txt>) tem SHA-256 `0a7a3a2ba03099717ec484ffa654a58ea9c815cbfab9b4005e3fd86f3c68184a` e inclui as identidades de módulos, os controles e os registros por despacho. Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada. Extraia as seções `ids`, `ready.sh`, `qualify.sh`, `plan.py`, `probe.py` e `margins.py` para uma pasta vazia fora do projeto. Exporte o caminho absoluto em `D` e execute `bash "$D/qualify.sh"`. Para repetir após a integração, use a base da primeira linha de `ids` onde os coletores consultam `origin/main`. Execute também `cargo test --workspace --frozen`.
