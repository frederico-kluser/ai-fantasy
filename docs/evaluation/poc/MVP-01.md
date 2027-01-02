# MVP-01

Perfil gpu

**A vila reservada passou nos três testes no Apple M1.** O jogo acompanhou 100 moradores de 25 lares por 30 dias simulados. A mesma partida mostrou que uma conversa pode mudar uma contratação e que bloquear uma viagem pode custar uma refeição mesmo quando a pessoa consegue retirar sua compra no dia seguinte. A economia manteve a atividade em condições de escassez severa. A alimentação insuficiente, a concentração de renda e o tempo de reabertura limitam o uso do cenário.

- T1 · Sem abastecimento externo ou ordens comerciais do jogo, a vila produziu 1.440 porções, realizou 423 compras de comida e pagou 22 consertos para clientes de dois lares. Todos os 30 balanços fecharam sem diferença. Houve 1.119 refeições em 15.000 oportunidades.
- T2 · O morador 40 contou ao 27 como foi o conserto feito pelo 70. O 11 ficou fora do alcance. Na escolha seguinte, o 27 pagou sete moedas ao 70. Na cópia sem a primeira oportunidade de falar, o 27 pagou seis moedas ao 31.
- T3 · Quatro mudanças de foco preservaram as 580 operações da simulação. Depois de 15 dias completos o jogo pôde confirmar ou bloquear a viagem do comprador 1. Ele pagou uma vez. A retirada atrasada custou zero. Reabrir cada ramo em outro processo reproduziu o respectivo histórico direto até o dia 30, byte a byte.

## O que a vila sustentou e quem ficou de fora

A [calibração](<CAL-02.md>) usou 98631 para ajuste e 98639 e 98641 para validação. O [ensaio do pacote](<EXE-02.md>) usou 98711. A confirmação seguiu o [plano anterior à coleta](<../../engineering/society-month.md>) com uma única vila na semente 98713. Os dois planos usam o mesmo [consumidor](<../../../crates/engine/examples/check_society.rs>). As larguras e os modos repetem a vila. A amostra não permite estimar a frequência desses resultados em outras sociedades.

O mapa tem três locais residenciais, a estação no local 42 e seis trechos de ligação. O mercado abriu com 100 porções, 75 ferramentas, 4.096 insumos, 1.000.000 de moedas na estação e 6.039 com os moradores. A GPU resolveu três períodos de trabalho por dia e até 16 ciclos por contratação, com preço aprendido e crédito. Depois de formar a vila não houve outro fornecimento, escolha de cliente, dia de compra ou preço pelo jogo.

| Etapa | Contagem observada no mês sem intervenção |
| --- | --- |
| Trabalho | Em 9.000 avaliações de disponibilidade, a fome teve prioridade em 8.352. Houve 290 incompatibilidades de horário e 235 atrasos para a entrevista. Houve ainda 33 candidaturas sem contratação. Dois moradores de dois lares cumpriram os 90 turnos. |
| Renda | Os salários somaram 86.400 moedas e os consertos transferiram 153. Só três pessoas receberam esses pagamentos. A maior renda bruta foi 57.600. As vendas de comida são contadas à parte. |
| Compras | Das 440 ofertas, 17 foram recusadas por preço. As 423 reservas viraram entregas a 96 compradores de 23 lares. Os pagamentos por novas vendas somaram 1.221 moedas e as amortizações de dívidas, 22. |
| Sem nova compra | Houve 120 avaliações com cobertura ou sem necessidade, 2.284 impedidas por atraso no pagamento e 156 sem excedente disponível. Não houve viagem inviável ou retirada anterior nessa execução. |
| Alimentação | Houve 1.119 refeições em 15.000 oportunidades. Dos 3.000 registros individuais de fechamento, 2.393 indicaram um dia sem refeição e 2.880 indicaram pelo menos 1.000 pontos de fome. O déficit atingiu 96 moradores distintos. |
| Ferramentas | Dois dos 75 titulares usaram as ferramentas por 86.400 segundos somados em 60 registros de uso diário. Duas pessoas precisaram de reparo. Das 29 solicitações acumuladas, sete ficaram sem atendimento. |
| Oficina | Depois da aula houve 44 propostas em 22 dias com contratação. Nos outros sete dias não houve cliente escolhido. Um único prestador realizou os 22 serviços, dos quais 20 foram retrabalhos. |
| Notícias | Os encontros produziram 132 recepções de informação sobre entregas e 21 escolhas por confiança. Um ouvinte pode receber notícias em vários dias. O controle abaixo identifica a causa de uma dessas escolhas. |

### Reconciliação dos 30 fechamentos

- **Alimento.** As 100 porções iniciais e as 1.440 produzidas se dividiram em 1.119 refeições e 421 perdas. O estoque e a custódia terminaram zerados.
- **Insumos.** A oficina terminou com 2.632 unidades depois de consumir 1.440 na produção, duas nos exercícios e 22 nos consertos.
- **Moeda.** O saldo final de 92.439 com os moradores e 913.600 na estação manteve as 1.006.039 moedas iniciais. O principal de 238 moedas em aberto teve 238 em direitos correspondentes. Todo o principal restante estava vencido.

O [controle de atividade](<../../../crates/engine/examples/check_society/autonomy/activity.rs>) conferiu cada transferência e comparou o resultado com o fechamento seguinte. A diferença foi zero em todos os dias. Cumprir a meta de produção em um cenário de escassez deixou a maior parte da demanda alimentar sem resposta. O ensaio também mostrou concentração de renda e recorrência de falhas nas ferramentas.

## Da primeira entrega à contratação de outro lar

No segundo dia, o morador 40, do lar 16, pagou seis moedas ao 70 por um conserto realizado entre os segundos 108.900 e 109.200. Com material de 5.000 pontos e precisão de 4.421, o resultado observado foi 7.210 diante de uma expectativa de 4.800. A ferramenta recebeu vida útil de 2.403 segundos. No quarto dia o cliente 40 voltou a pagar, agora sete moedas, depois de 3.840 segundos de uso acumulado. O retrabalho aponta para a primeira entrega.

O morador 27, do lar 3, chegou ao encontro no segundo 115.800. O cliente 40 ocupou o lugar 1 e o 27, o lugar 2. O morador 11, no lugar 14, ficou fora do alcance. O [controle de conversa](<../../../crates/engine/examples/check_society/autonomy/news.rs>) abriu duas condições no mesmo encontro, depois do pagamento. Até a primeira fala coincidiram a entrega, as avaliações, os deslocamentos, o dinheiro e a informação individual.

| Instante | Quem registrou o quê | Registro | Expectativa conhecida | Efeito na avaliação |
| ---: | --- | ---: | ---: | ---: |
| 109.200 | O cliente 40 observou o serviço do 70 | 1 | 4.800 | 2.410 |
| 115.802 | O 27 ouviu do 40 a qualidade de 7.210 | 2 | Ausente | 1.414 |
| 115.812 | Depois da retransmissão pelo 27, o 40 corrigiu o relato | 3 substitui 2 | 4.800 | 1.542 |

A informação do 27 tinha registro próprio e peso 6.400, contra 10.000 para a testemunha. Ele ainda estava no encontro, que para ele terminou no segundo 115.992. O efeito sobre o morador 11 ficou em zero. Ao fechar apenas a primeira oportunidade, as duas seguintes permaneceram disponíveis, mas sem uma fonte para a retransmissão e a correção. Só a testemunha direta conservou o conhecimento da entrega. A comparação mede o efeito conjunto dessa sequência. Não isola o valor de cada fala.

### Decisão e pagamento no terceiro dia

O orçamento do 27 era 2.892 moedas. A ordem dos dois prestadores, os preços, a espera de zero segundos, a necessidade e as demais condições coincidiram. A menor pontuação vence. A [verificação da contratação](<../../../crates/engine/examples/check_society/autonomy/choice.rs>) seguiu também o pagamento e o resultado entregue.

| Condição | Prestador | Preço | Confiança | Expectativa | Pontuação | Pagamento | Resultado observado |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Com notícia | 70 | 7 | 1.542 | 6.342 | −842 | 7 | 7.405 |
| Com notícia | 31 | 6 | 0 | 4.800 | 600 | 0 | — |
| Sem a primeira fala | 70 | 7 | 0 | 4.800 | 700 | 0 | — |
| Sem a primeira fala | 31 | 6 | 0 | 4.800 | 600 | 6 | 7.171 |

Em ambos os casos o serviço ocorreu do segundo 195.300 ao 195.600. O contrafactual terminou no terceiro dia. Ele retira a oportunidade de fala em uma cópia de diagnóstico, inacessível pela interface do jogador. Todos os outros controles da vila mantiveram a conversa original.

## O que mudou ao bloquear a viagem

O servidor instalado abriu a vila sem o gerador e aceitou o protocolo do [manual](<../../../crates/engine/examples/check_package/README.md>). O histórico sem observação coincidiu integralmente com o do coordenador. A visita mudou a câmera depois de 5, 10, 15 e 20 dias, mantendo a perspectiva autorizada. O [comparador de foco](<../../../crates/engine/examples/check_society/focus.rs>) conferiu separadamente as duas operações de interface da execução comum e as onze da visita. Todos os 580 pares de entradas e saídas da simulação coincidiram na ordem original, inclusive para os moradores fora de cena.

A meia-noite após 15 dias corresponde ao segundo 1.296.000 e abre o primeiro intervalo em que os diários dos dois futuros divergem. No segundo 1.310.220 o comprador 1 iniciou a viagem 16 até o local 42. A ida durava 180 segundos e a volta prevista, 177. Ele já havia reservado três moedas para o vendedor 40. O jogo respondeu no segundo 1.310.400. Essa resposta foi a primeira diferença física. Os dois ramos preservaram todas as cotações, a produção e os pagamentos daquele dia.

| Jornada | Ramo | Plano do comprador 1 | Pagou | Caixa final | Em custódia | Comeu |
| ---: | --- | --- | ---: | ---: | ---: | ---: |
| 16 | Chegada | Receber a compra | 3 | 453 | 0 | 1 |
| 16 | Bloqueio | Manter a porção paga com o vendedor | 3 | 453 | 1 | 0 |
| 17 | Chegada | Fazer outra compra | 3 | 450 | 0 | 1 |
| 17 | Bloqueio | Retirar a compra anterior | 0 | 453 | 0 | 1 |

No dia 17, a primeira mudança de plano foi a escolha entre uma compra nova e a retirada anterior. No dia 18 já não havia custódia nem nova tentativa de retirada. A fome do comprador estava no teto de 10.000 pontos, com resto zero, nos quatro fechamentos da tabela. A mudança no consumo só aparece ao examinar também as refeições e a posse.

| Fim do mês | Chegada | Bloqueio |
| --- | ---: | ---: |
| Porções produzidas | 1.440 | 1.440 |
| Comida entregue | 423 | 422 |
| Pagamentos por compras novas | 1.221 | 1.218 |
| Refeições | 1.119 | 1.118 |
| Perdas de comida | 421 | 422 |
| Reparos | 22 | 22 |
| Dívidas e direitos correspondentes | 238 | 238 |

Os dois futuros terminaram no segundo 2.592.000 com saldo de 92.439 moedas dos moradores, 913.600 da estação, 2.632 insumos e nenhuma porção pendente. O relógio de trabalho encerrou sem eventos em fila e com cursor 90. Os quatro valores seguintes registrados pela GPU foram `3787652646`, `871501992`, `4222240756` e `1797300629`. A conferência separa o relógio da aula e a seleção da viagem desse relógio.

### Como foi conferida a retomada

O [controle direto](<../../../crates/engine/examples/check_society/continuation.rs>) clonou a sessão com a viagem pendente. O controle conservou o ramo 1 e a revisão 19. A cópia recebeu a revisão 20 no ramo 2. O [cliente](<../../../crates/engine/examples/check_society/game.rs>) reabriu os dois cortes em processos separados. Conferiu a pendência e seu cursor, recusou a resposta do outro ramo e a resposta contraditória, reenviou o resultado aceito e comparou o arquivo completo na pausa, após o pagamento e no fim do mês. O ramo de chegada também coincidiu com o que o primeiro plano salvou pelo servidor.

Os testes dirigidos de [JOG-03](<JOG-03.md>) e [FUT-16](<FUT-16.md>) forneceram os controles de observação, bifurcação e reabertura. A visita dirigida anterior usava abastecimento externo. A comparação financeira de Ana fixava a compra e o pedido de crédito. A confirmação atual preserva a regra de comparar cada futuro com a execução direta da mesma sequência de entradas. A GPU selecionou a viagem a partir das reservas do mercado desta vila. O controle com a porta trancada de Ana e o pedido de crédito são evidências das revisões anteriores.

## Quanto o jogo esperou

A medição usou a compilação comum no M1. O coordenador externo cronometrou as mensagens de ponta a ponta. Não havia solicitações concorrentes. O relógio da medição não alimenta a simulação. As três amostras do mês vieram do servidor sem observação, da primeira chamada de avanço ao trigésimo fechamento. A gravação de cada mudança está incluída.

| Largura | Mês em segundos reais | Segundos simulados por segundo real | Registros individuais por segundo real |
| ---: | ---: | ---: | ---: |
| 64 | 25,720 | 100.777,6 | 116,6 |
| 128 | 32,698 | 79.271,3 | 91,7 |
| 256 | 25,897 | 100.089,2 | 115,8 |

A tabela de latência reúne as três larguras do modo comum. Abertura e retomada incluem criar o processo e obter a primeira resposta a `CAPS`. O custo de copiar o corte vem separado. O salvamento é a criação explícita de uma cópia com `SAVE`. A pausa inclui o avanço até a partida do viajante. A resposta física inclui o fechamento da jornada. Os 87 avanços medidos na visita são os 29 dias comuns em cada largura. Os outros 84 são os 14 dias comuns restantes de cada ramo reaberto. Cada observação de estado tem uma leitura repetida no mesmo ponto.

| Operação | Amostras | Mediana em ms | p95 em ms | Máximo em ms |
| --- | ---: | ---: | ---: | ---: |
| Primeira resposta em partida nova | 6 | 219,299 | 354,906 | 354,906 |
| Consulta de estado | 180 | 0,312 | 1,248 | 2,684 |
| Mudança de foco | 18 | 96,932 | 207,820 | 207,820 |
| Pausa na viagem | 3 | 580,497 | 663,185 | 663,185 |
| Cópia solicitada pelo jogo | 6 | 27,937 | 126,065 | 126,065 |
| Escrita do corte para reabertura | 6 | 0,440 | 0,473 | 0,473 |
| Reabrir e reconstruir a pendência | 6 | 12.153,739 | 13.079,227 | 13.079,227 |
| Resposta física | 9 | 525,611 | 583,060 | 583,060 |
| Reenviar o resultado | 6 | 0,243 | 0,274 | 0,274 |
| Avançar um dia comum | 171 | 858,853 | 1.081,436 | 1.199,208 |

A retomada usa o histórico inteiro até a pausa. A mediana foi de 12,154 s. O processo reaplica as entradas e compara cada resposta da GPU antes de atender o jogo. O p95 usa o posto inteiro superior. Nas séries pequenas ele coincide com o maior valor. Estes números não incluem uma aplicação gráfica nem representam uma garantia de tempo de resposta.

### Crescimento do histórico

| Dias completos na visita | 0 | 5 | 10 | 15 | 20 | 25 | 30 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bytes do arquivo | 5.093 | 589.549 | 1.179.582 | 1.769.620 | 2.361.817 | 2.951.626 | 3.541.559 |

Um registro individual nesta taxa é o comprovante diário de um morador. Há 3.000 em um mês. O arquivo inclui também a formação, os trabalhos, o comércio, as conversas e os demais eventos. O histórico da visita cresceu 3.536.466 bytes, cerca de 1.178,8 bytes por comprovante ao distribuir todo o crescimento entre eles. A taxa não mede o tamanho isolado de uma ação.

### Identidade entre as duas passagens

O [comparador](<../../../scripts/metal/compare_month.py>) conferiu revisão, árvore, cinco arquivos da instalação e os três cortes em comum. O comprovante da viagem só foi lido no processo novo depois da resposta de prontidão. As impressões digitais abaixo identificam o arquivo integral. Os dois finais com respostas físicas diferentes continuam distintos.

| Corte | Bytes | SHA-256 |
| --- | ---: | --- |
| Fim sem observação | 3.538.514 | `3c471fb17df4aee6820a92357104f88780197acb1edb0edd2e98b9c13035993e` |
| 15 dias completos | 1.769.620 | `ffa49ef0f8102b8ea4a100dc48aaf825713d80c4b954ef9d6751e0b305c4a4a0` |
| Viagem pendente | 1.816.337 | `a1d0445b5dd29acc49c257a15ad34896d531c86c7be4db5d229efb2d4cc063d6` |
| Fim com chegada | 3.541.559 | `585f53d0d3bae8ef12d127c0abbbfaf36a4470407cf1d3dc7718b26f0803f7c4` |
| Fim com bloqueio | 3.541.604 | `965da0f6dee15abaddb918b2c7cdc58202cc21a62931871bec6e45821e2892f4` |

## Supervisão das duas passagens

As duas qualificações físicas foram seriadas. Cada uma exigiu uma nova admissão. A tabela mostra as amostras do monitor externo durante as sete etapas. Os máximos por despacho estão nos perfis de medição.

| Plano | Amostras | Menor nível de memória | Duração em s | SHA-256 do registro bruto |
| --- | ---: | ---: | ---: | --- |
| Autonomia e visita | 50.498 | 80 | 1.474,736 | `ed6b07f1762e24f41ad693be69166bab7526912a89e136456db10744301a2a9d` |
| Continuação | 51.974 | 80 | 1.520,759 | `c3c01b268587b65251bce484044edf363b92cda6837828811fd6e3eaf4dfc07e` |

## Arquivos verificados

As duas instalações e as três larguras produziram os mesmos cinco arquivos no modo comum. A cópia compactada usa USTAR e gzip com data zero. A verificação no Linux comparou cada nome, permissão, tamanho e SHA-256 com o inventário das instalações no M1. A tabela permite conferir uma cópia de origem confiável.

| Componente | Bytes | SHA-256 |
| --- | ---: | --- |
| `hc-game` | 1.105.744 | `cb25949ae4189dc69df8d75a07f367b34b4569a1e0e7225ed2bda2c1d365f54b` |
| `hc-guard` | 843.536 | `167ebdaa47987b7d093dfbc056e2534cbe98e8a528325f121fbd601b4e177d88` |
| `world.hcu` | 4.929 | `ffdd2b8455587c2c2249b457e369852c13bdccaa10cebb2325bf727c0a884e5f` |
| `LICENSE` | 1.073 | `f8c389ac2dc44d907dc84bd798db5889c9f81eebca9cf4dbccc6501e1176cad4` |
| `README.md` | 3.815 | `4ec1d3de0332515fb9fe6a79823dc2033320a23bb799fa5cb89a1c814d8d9edf` |
| Pacote tar.gz | 814.805 | `1f0a8e6aa6f2d9c59fac7e30c8058fcf73bce8d7cf30527c9ae7b6b59a4b31fa` |

## Tentativas e limites

A confirmação utilizou uma formação reservada e nenhum ajuste de parâmetros. As duas passagens físicas concluíram a primeira tentativa. A autonomia usou 5.415 despachos por modo e a continuação, 6.183. Os quatro modos totalizaram 46.392 despachos dos cenários, além dos controles de qualificação. Nas três larguras, a saída de cada plano, os indicadores determinísticos e as identidades dos cortes foram os mesmos em todos os modos.

Na conferência posterior, o primeiro pedido de acesso aos dois diretórios foi recusado antes de iniciar a comparação. A leitura separada de cada diretório permitiu executar o comparador nos originais sem repetir a simulação. Uma segunda conferência no Linux reproduziu o resultado com as cópias verificadas.

Antes da coleta, os testes falharam pela ausência do leitor de transações e dos controles de atividade, foco e retomada. Os testes da leitura do relógio detectaram o cabeçalho de duas palavras omitido na interpretação inicial. O teste de troca da ordem dos prestadores detectou uma mudança adicional na comparação de preços. O primeiro ensaio do host no M1 ainda usava a versão que permitia a troca. Depois das correções passaram os 12 testes do histórico, oito de atividade, quatro de foco e sete de continuação no M1. O Linux aprovou 138 testes dos scripts Metal e 25 da integridade da ponte. A cobertura local do núcleo atingiu 27.531 de 30.478 linhas e 3.220 de 4.136 ramos. Das linhas novas do host, 107 de 108 foram exercitadas.

A prova cobre uma vila, um mês, um ofício e duas instalações no mesmo Apple M1. O servidor admite uma viagem delegável por dia, até 256 mudanças e até 16 MiB por corte. A reabertura reexecuta a história. Quem administra a partida precisa proteger os arquivos privados. O pacote dispensa rede e modelo de linguagem. A interface gráfica e a distribuição comercial ficam a cargo de trabalhos posteriores.

A [comparação anterior entre Metal e CUDA](<POR-01.md>) cobriu o relógio e os sorteios. Ainda falta transferir uma partida completa entre plataformas. Os resultados deste ensaio não qualificam outra GPU, uma população maior, uma campanha anual ou um limite de latência para jogos.

A revisão sincronizada passou em 2.194 testes Rust no Linux local. O mínimo amostrado foi 18.568 MiB disponíveis. A limpeza retirou 1.883 arquivos com 3.298.563.537 bytes.

A [CI da revisão 1c6f4319](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53259212757/job/164934114695) passou nas 12 verificações. O Linux aprovou 2.194 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 39279/44369 linhas e 4830/6252 ramos.

## Perfil e coleta

A revisão `1c6f43191f0b4ac9e25be0bf6a4fdb2411ca696b`, árvore `413f681516faa0aa01da48352e93289e6d3543a3`, inclui a base `8fb76b963491e7218abaa9c27eeb73ff6eff72b9`. O [consumidor](<../../../crates/engine/examples/check_society.rs>) seguiu o [plano de autonomia](<../../../scripts/metal/plans/autonomy.py>) e o [plano de continuação](<../../../scripts/metal/plans/continuation.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 38 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

As tabelas de operações separam o tempo do comando do tempo acumulado até a autorização final do supervisor. Cada tabela de operações usa a passagem de margens do respectivo plano. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

### Autonomia e visita

A execução ocorreu entre `2027-01-02T06:21:15Z` e `2027-01-02T06:45:46Z` (1471 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 5415 despachos e 5415 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 249081023 |
| Validação de shaders | 313405427 |
| Balanço de recursos | 233978558 |
| Medição das margens | 245301341 |

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 1241 | 993 / 3382 / 3681 | 26953 / 30555 / 460565 |
| História | 1 | 64 | 564 | 514,0 / 535 / 693 | 26753,5 / 27757 / 38410 |
| Sociedade | 1 | 128 | 1241 | 994 / 3401 / 3831 | 26706 / 30185 / 101999 |
| História | 1 | 128 | 564 | 514,0 / 535 / 676 | 26774,0 / 28349 / 41902 |
| Sociedade | 1 | 256 | 1241 | 996 / 3402 / 3698 | 26849 / 30227 / 106520 |
| História | 1 | 256 | 564 | 514,0 / 551 / 687 | 26733,5 / 27598 / 38124 |

O maior comando durou 3831 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 460565 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 101990400 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

### Continuação e bloqueio

A execução ocorreu entre `2027-01-02T06:47:20Z` e `2027-01-02T07:12:37Z` (1517 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 6183 despachos e 6183 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 248559661 |
| Validação de shaders | 339961538 |
| Balanço de recursos | 253721007 |
| Medição das margens | 249388231 |

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 1425 | 991 / 3379 / 3562 | 26706 / 29982 / 430186 |
| História | 1 | 64 | 636 | 514,0 / 528 / 680 | 25959,5 / 27438 / 32201 |
| Sociedade | 1 | 128 | 1425 | 991 / 3383 / 3567 | 26851 / 30085 / 95579 |
| História | 1 | 128 | 636 | 513,0 / 534 / 700 | 26590,0 / 27625 / 28907 |
| Sociedade | 1 | 256 | 1425 | 993 / 3398 / 3569 | 26771 / 29995 / 98836 |
| História | 1 | 256 | 636 | 513,0 / 549 / 734 | 26417,0 / 27617 / 46952 |

O maior comando durou 3569 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 430186 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 99008512 com teto de 4 GiB e a memória disponível mínima foi 13475459891 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `7732640e8defbf0f4e06a3394e1c7f2880e994067c2c054910839c30b5b70ce2` |
| Supervisor | `53f54713390305f0f578db706db0386319983b70383453dc57c3a123e16578f0` |
| Consumidor | `b09c8131bce670f9286dc1e760d508d770d22a09c92a834101e142bdca3a56f1` |
| Saída comum de autonomia | `b589fdd36fba54c827cab308577195bf48160de97c4984d2e7d8d5c8cde09164` |
| Saída comum de continuação | `6050d1cf14067c4e04df050d45a0e90069a586264cae8c7971cbc6391517e578` |
| Registro bruto conferido de autonomia | `ed6b07f1762e24f41ad693be69166bab7526912a89e136456db10744301a2a9d` |
| Registro bruto conferido de continuação | `c3c01b268587b65251bce484044edf363b92cda6837828811fd6e3eaf4dfc07e` |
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

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/265/head` e confira a árvore com `git rev-parse 1c6f43191f0b4ac9e25be0bf6a4fdb2411ca696b^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), prepare dois destinos novos fora da árvore e dois alvos de compilação privados em diretórios pais distintos. O mesmo perfil, revisão e configuração são obrigatórios. Em cada conjunto de comandos, defina `CARGO_TARGET_DIR` com o caminho absoluto do respectivo alvo. Reserve uma única carga por vez e confirme a admissão antes de cada plano.

```sh
base=8fb76b963491e7218abaa9c27eeb73ff6eff72b9
export CARGO_TARGET_DIR="$ALVO_AUTONOMIA"
bash scripts/metal/qualify.sh autonomy "$AUTONOMY" "$base"
python3 -B scripts/metal/record.py autonomy "$AUTONOMY"
export CARGO_TARGET_DIR="$ALVO_CONTINUACAO"
bash scripts/metal/qualify.sh continuation "$CONTINUATION" "$base"
python3 -B scripts/metal/record.py continuation "$CONTINUATION"
python3 -B scripts/metal/compare_month.py "$AUTONOMY" "$CONTINUATION"
```

Compare as saídas, os controles, os cortes comuns e os limites. O tempo e o hash do registro bruto dependem da execução. Depois de conferir, siga a [política de registro compacto](<../../engineering/version-evidence.md>) para os dados e as compilações descartáveis.
