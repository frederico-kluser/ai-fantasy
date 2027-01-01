# JOG-03

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_market.rs>) executou a [ficha JOG-03](<../../engineering/society-dag.md#jog-03>) na revisão `16802852b7e60b7af15cf34fd6ff15eb8a0a1128` sobre `2478c9ee50d07ae99e1d441bd67714c3b79c2d3c`. O [roteiro do dia 15](<../../engineering/native-market-game.md>) descreve os pedidos do jogo e os limites da comparação.

- T1 · A visita ao mercado no dia 15 preservou os cortes de 100 moradores, a agenda, os sorteios e os bytes do mês. A execução observada e a autônoma terminaram com cursor 7 e o evento 31 pendente.
- T2 · Os ramos coincidiram na partida, na pausa após dez segundos e na espera pela resposta. A primeira diferença surgiu no segundo 1.296.030. A chegada permitiu pedir a refeição em casa e a porta trancada levou a compradora a procurar alimento perto da porta. Os dois diários chegaram à revisão 18 com um único evento 32 confirmado, cursor 6 e fome 10.000. A reabertura preservou a tentativa. O reenvio idêntico preservou os bytes. O resultado conflitante e a chave de outro ramo foram recusados.
- T3 · Os pedidos públicos de 7 nos dias 10 e 15 chegaram a 8 com tom neutro. A dívida de 100 venceu no dia 12. A confiança caiu para −3.000 e a resposta foi recusa. O medo de 8 passou de 500 para 3.500. A memória do atraso ficou com 8, sem cópia para 0. A quitação do dia 20 zerou a dívida e conservou o histórico da recusa.

## Entradas e limites

A GPU escolheu buscar comida no mercado com uma porção inicial atribuída à pessoa 0. Para testar a caminhada da mesma compradora nos dois ramos, o consumidor registrou o mesmo abastecimento externo de oito porções no total. A distribuição voltou a usar a mesma casa, incluindo agora a pessoa 7. A oficina e a venda anterior permaneceram intactas. O novo plano indicou a rota de 30 segundos até 77.

A prova compara os 30 dias sem intervenção e acompanha os dois retornos físicos até a próxima intenção. Nenhuma das respostas consome alimento. Cada ramo guarda em memória a entrada externa, a chave de ação, HCF1 e HCW1. O teste exige a reabertura dos dois arquivos e a igualdade de bytes do mesmo ramo entre as três larguras.

## Tentativas

As tentativas iniciais e a primeira prova completa usaram a revisão `1e0b16ea33c8307ddf92d8b84f0422132f2646c0`. O anexo identifica a primeira execução completa pelo diretório `first` e as preparações anteriores pelos diretórios `start1` a `start4`.

Os primeiros testes registraram a ausência do consumidor de negociação e da função de comparação. Os testes de igualdade, mudança anterior ao plano e prefixo incompleto passaram após a implementação. Na exploração física, a largura 64 terminou e a de 128 parou durante a reabertura com `Production(Transport(Worker))` após 632 despachos acumulados. Logo depois, a memória disponível indicava 42% e a pressão estava em nível 2. O anexo conserva a saída parcial. A qualificação integral começou após a recuperação da máquina.

A primeira preparação na revisão ensaiada terminou na verificação de disponibilidade antes de abrir o coletor de despachos. A última amostra registrada foi 66% e pressão normal. O coletor passou a registrar a leitura imediatamente anterior a cada etapa e a voltar à espera se a disponibilidade mudar entre leituras. Preservou os limites de admissão do ensaio e a supervisão por despacho.

Na coleta seguinte, o exemplo terminou com sucesso. O verificador externo divergiu no despacho 209 ao prever que a reabertura intercalava relógio e moradores como no avanço direto. A leitura de HCF1 primeiro confere os 15 recibos de HCJ1. Depois reconstrói a ocupação e os dias. Corrigida a ordem esperada no coletor, a saída preservada conferiu integralmente. A primeira prova integral repetiu os quatro modos na mesma revisão e com os mesmos executáveis de referência.

Com a ordem corrigida, a execução comum parou após 630 despachos com `Resident(Transport(Worker))`. O controle de saída encontrou 64% de disponibilidade e recusou a tentativa. O ensaio aguardou nova admissão antes de começar desde o primeiro despacho.

Em nova admissão, a disponibilidade passou de 66% para 65% antes do primeiro despacho. A ocupação retornou `Route(Transport(Worker))`. Para reduzir as partidas durante oscilações, o coletor passou a aguardar seis amostras seguidas com pelo menos 72% disponíveis ou 41 com pelo menos 66%. As leituras são espaçadas por três segundos e exigem pressão normal. A verificação independente do supervisor permanece ativa.

## Regressão do consumidor

O [primeiro CI](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53089711554/job/164398182284) registrou 18 de 336 linhas novas cobertas. Os três testes de comparação não percorriam o consumidor inteiro. A correção compartilha o [código da visita](<../../../crates/engine/examples/check_market/consumer.rs>) com o teste de transporte. A [captura do M1](<../../../crates/engine/src/local/history/market.txt>) conserva as 393 chamadas de largura 64, inclusive duas recusas por conflito. O teste de host usa a gravação somente durante a compilação de testes da biblioteca e exige o consumo de cada lote.

A primeira medição local separou o mesmo arquivo em dois caminhos. A importação por caminho absoluto reuniu as execuções no mesmo arquivo. A medição restrita à biblioteca e ao exemplo cobriu 369 de 380 linhas novas. O CI mede o workspace inteiro. Os quatro modos e os controles abaixo foram repetidos na revisão identificada no início deste relatório.

## Prova física

O Apple M1 de 16 GiB executou 1.179 despachos de história por modo, com 32.067 linhas nas larguras 64, 128 e 256. A ordem de cada lote, o dispositivo, a largura e a saída coincidiram com o plano. Os tempos incluem a supervisão e o transporte.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 45.894.485 | Saída de referência |
| Instrumentado | 53.928.518 | Validação de shaders ativa a cada despacho |
| Balanço | 45.648.383 | Nenhum objeto próprio pendente |
| Medição | 43.450.047 | Uso do dispositivo retorna à base |

Nas autorizações, o RSS combinado chegou a 26.427.392 bytes. A menor estimativa de memória disponível foi 13.131.862.507 bytes. O pico indicado pelo dispositivo foi de 606.208 bytes, com margem mínima de 12.884.295.680 bytes. O maior buffer vivo ocupou 212.992 bytes e a variação chegou a 212.992 bytes para uma reserva máxima de 212.992 bytes. O intervalo máximo de submissão até conclusão foi de 729 µs e a autorização final levou até 427.717 µs.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e 15 pares de testes íntegros e negativos de VRM-08. As bibliotecas de dispositivo permaneceram inalteradas. As medições valem para o perfil Metal ensaiado. A prova física do perfil CUDA está pendente.

## Reprodução

O [anexo](<JOG-03.txt>) tem SHA-256 `bfb5877934c8b4b7e38cf24dd9a6f80dce59698a904abb27a97376c221612558` e inclui as identidades de módulos, os controles e os registros por despacho. Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada. Extraia as seções `ids`, `ready.sh`, `qualify.sh`, `plan.py`, `probe.py` e `margins.py` para uma pasta vazia fora do projeto. Exporte o caminho absoluto em `D` e execute `bash "$D/qualify.sh"`. Para repetir após a integração, use a base da primeira linha de `ids` onde os coletores consultam `origin/main`. Execute também `cargo test --workspace --frozen`.
