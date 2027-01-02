# AI Fantasy · Uma sociedade viva para jogos

**MVP da sociedade local concluído no Apple M1.** As [17 entregas](#ordem-das-entregas) culminaram em uma única [prova de 30 dias](<docs/evaluation/poc/MVP-01.md>) pelo pacote local. O [DAG](#dag) reúne 50 fichas concluídas e dez de expansão. A portabilidade do mundo completo continua pendente.

[Produto](<docs/product.md>) · [Decisões D-51 a D-62](<docs/planning/decisions.md#sociedade-viva-para-jogos>) · [Ordem das entregas](#ordem-das-entregas) · [Depois do MVP](#depois-do-mvp) · [Provas existentes](#estado-do-desenvolvimento) · [DAG](#dag)

## MVP da sociedade local

**Resultado no perfil medido.** Uma vila configurada de **100 moradores em 25 lares** funcionou por 30 dias sem abastecimento externo ou ordens comerciais do jogo. Os 30 balanços fecharam sem diferença. O mês teve 1.119 refeições em 15.000 oportunidades e 22 consertos pagos. A fome apareceu em 96% das observações de fim de dia. Só três moradores receberam salário ou pagamento por consertos. A prova demonstra a atividade de uma sociedade sob escassez. Uma estimativa de frequência exigirá mais vilas.

| Critério | Evidência exigida na mesma versão |
| --- | --- |
| A vila funciona por conta própria | Em um cenário reservado para validação, moradores de lares diferentes voltam a produzir, negociar e prestar um serviço por necessidade. As escolhas revelam quem trabalha, quem compra e quanto paga. Registrar tentativas frustradas e reconciliar saldos, estoques e obrigações. |
| As consequências chegam às pessoas certas | A qualidade de uma entrega afeta uma escolha posterior. Seguir o fato, quem o presenciou, quem soube por relato e quem ficou de fora. Repetir sem a oportunidade de comunicação e explicar a diferença. |
| Um jogo consegue participar e continuar | Abrir o pacote sem o gerador, observar e mudar o foco sem mudar decisões. No dia 15, salvar e comparar uma intervenção com o controle. Reabrir cada ramo em outro processo e conferir até o dia 30 o mesmo resultado da execução direta daquele ramo. |

**Resultado conjunto.** Em [MVP-01](<docs/evaluation/poc/MVP-01.md>), quem soube do conserto pagou 7 moedas. Sem a primeira oportunidade de contar a notícia, esse cliente pagou 6 a outro prestador. A câmera preservou as decisões. Após 15 dias, bloquear uma compra manteve a porção paga em custódia até a retirada gratuita. A chegada e o bloqueio reproduziram os respectivos históricos diretos até o dia 30 em novas instâncias do servidor. O [protocolo](<docs/engineering/society-month.md>) define a amostra e os controles.

## Ordem das entregas

As cinco etapas abaixo estão concluídas. O [DAG](#dag) identifica as dependências de cada ficha e o relatório correspondente.

| Ordem | Fichas | O que passa a ser demonstrável |
| --- | --- | --- |
| 1 · Preparar a vila | [UNI-01](<docs/engineering/society-dag.md#uni-01>), CAL-01 e UNI-02 | Importar coordenadas, casas, mercado, personagens e postos. Preencher os espaços autorizados. Ir a um serviço, inclusive fora de cena, e voltar com custo e duração. |
| 2 · Continuar a partida | [UNI-03](<docs/engineering/society-dag.md#uni-03>), VIV-01, VIV-02 e EXE-01 | Consultar ações, devolver um bloqueio uma vez, salvar com pendências, abrir outro futuro e exportar a vila inteira com o histórico integral. |
| 3 · Observar autonomia | [VIV-03 e VIV-04](<docs/engineering/society-dag.md#viv-03>), VIV-07 | Primeiro teste do núcleo em um mês. Recontratar, produzir, consumir e negociar sem indicar os protagonistas. Localizar o primeiro desvio antes de ajustar parâmetros. |
| 4 · Ver consequências | [OFC-01 a OFC-03](<docs/engineering/society-dag.md#ofc-01>) e VIV-05 | Testar um ofício, prática, competição, preço, qualidade e reputação. Uma notícia chega por um encontro possível e influencia outra decisão. |
| 5 · Fechar a prova | [CAL-02](<docs/engineering/society-dag.md#cal-02>), EXE-02 e [MVP-01](<docs/engineering/society-dag.md#mvp-01>) | Validar a configuração em vilas reservadas, congelar as regras do pacote e repetir os três testes pelo mesmo consumidor local. |

## Depois do MVP

**Somente após MVP-01.** Estas frentes ficam fora do aceite da primeira vila. As fichas correspondentes dependem de MVP-01 no [DAG](#dag). Para uma nova plataforma, exigir prova no destino antes de anunciar suporte.

| Frente | O que fica para depois | Por que esperar |
| --- | --- | --- |
| Portabilidade e distribuição | POR-02, salvamentos Metal ↔ CUDA, novas GPUs, outros sistemas desktop, web, Unity, Unreal, PlayStation, Xbox, Nintendo Switch, instaladores e distribuição comercial | Primeiro demonstrar que o pacote completo roda em um perfil. Manter desde já a API independente da apresentação. |
| Comparação da formação | CAL-03, primeiro experimento após a referência configurada. Testar o modo livre e decidir se vale manter, combinar ou encerrar | Comparar com uma referência que já funciona, sem gastar tentativas para corrigir erros de integração. |
| Sociedades e ofícios | UNI-04, HER-01 e 02, OFC-04. Vários territórios, transporte de carga, políticas, genealogias, saúde e múltiplas especializações | Um único serviço recorrente já permite testar se os moradores escolhem e avaliam um prestador. |
| Escala, duração e armazenamento | FOC-01, EXE-03, VIV-08. Otimização por distância, retenção adaptativa, comparação de populações e campanhas anuais | Medir desde o MVP e manter os limites de segurança. Ampliar e otimizar depois de ter uma execução de referência. |
| Refinamentos | VIV-06, descoberta automática de padrões narrativos, geografia avançada, acústica fina, controles físicos adicionais, estilo da fala, personalização visual e acabamento | Cada melhoria deve responder a uma limitação observada. Erros de causalidade, perda de dados, vazamento de informação e falhas de segurança impedem o aceite desde o início. |

**Alcance da prova atual.** POR-01 já confirmou o relógio nos dois perfis. A execução do mundo completo em outra plataforma continua pendente. Manter a [qualificação física por perfil](<docs/engineering/multiplatform-qualification.md#como-decidir>) e a supervisão de uma GPU por vez.

## Estado do desenvolvimento

A [prova do mercado](<docs/evaluation/poc/JOG-03.md>) cobriu os seis primeiros [marcos originais](#marcos) no Apple M1. A visita preservou o histórico de 100 moradores por 30 dias com calendário fixo e abastecimento externo. A intervenção física acompanhou a compradora até a próxima intenção. A [apresentação em HTML](<docs/ai-fantasy.html>) mostra o ensaio.

As [16 fichas da expansão local](#expansão-local) têm provas no M1. Em [FUT-16](<docs/evaluation/poc/FUT-16.md>), uma decisão de emprego mudou o pagamento de uma dívida e a resposta ao pedido de crédito. A intervenção na porta foi ensaiada separadamente. O [código desse cenário](<kernels/src/society/futures.rs>) fixa três papéis e o limite de 30 dias. O [ensaio com 300 moradores](<docs/engineering/native-futures.md>) manteve os mesmos três participantes comerciais. Esses resultados são controles para o MVP.

Na [prova de POR-01](<docs/evaluation/poc/POR-01.md>), o M1 e a RTX 4070 Laptop reproduziram os mesmos 69 registros do relógio e do contador. As quatro séries de diagnóstico na RTX terminaram dentro dos limites de segurança após a especialização do módulo. O teste de transferência de uma partida completa em POR-02 continua pendente.

O [índice nativo anterior](<docs/planning/archive/ROADMAP-native.md#dag>) preserva as 136 fichas, o inventário da conversão e os recibos. Na transição havia 11 concluídas e quatro conferidas. Os recibos de VRM-04 a VRM-07 e a [auditoria de VRM-08](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) elevaram o total a 16 e liberaram o [relógio por eventos](<docs/engineering/native-timeline.md>). O [roteiro TypeScript](<docs/planning/archive/ROADMAP-legacy.md>) permanece como referência.

## Marcos

Os sete marcos abaixo documentam a prova de conceito original. O sétimo trata da portabilidade. A [ordem atual](#ordem-das-entregas) coloca a conclusão desse marco após o MVP.

| Marco | Demonstração de aceite | Término |
| --- | --- | --- |
| 1 · Mundo configurável | Gerar uma vila ou ocupar o mapa fornecido sem modificar o original. Verificar caminhos, distâncias, moradias e recursos. Uma crise intencional pode estar pronta. | MAP-03 |
| 2 · Pessoas autônomas | Fome, personalidade, memória e possibilidades percebidas levam a um plano. Uma porta trancada muda o plano e preserva a fome. | NPC-02 |
| 3 · Sociedade viva | O trabalho produz comida e renda. Duas pessoas disputam a última porção. Conferir o estoque, o pagamento e a consequência para quem ficou sem ela. | MER-02 |
| 4 · Diálogos simulados | Um pedido de fiado provoca uma resposta, uma reação emocional e uma lembrança. Só quem teve acesso ao ocorrido pode levar isso ao próximo encontro. | FAL-03 |
| 5 · História contínua | Chegar ao dia 30, voltar ao dia 15 e continuar em outro processo. As mesmas entradas reproduzem os acontecimentos e o futuro pendente. | LIN-02 |
| 6 · Integração com jogos | Um consumidor Rust local pede ações e diálogos, interrompe, intervém, salva uma ação pendente e devolve o resultado uma única vez. | JOG-03 |
| 7 · Portabilidade e escala | Continuar um arquivo entre M1 e RTX nos dois sentidos e medir mais de uma escala. Publicar limites observados por perfil. | POR-02 |

## Expansão local

O [guia de engenharia](<docs/engineering/society-dag.md#expansão-local>) reúne os contratos, os exemplos, as fontes e os testes das 16 fichas. O [DAG](#dag) mantém a prova de cada entrega. Os limites abaixo valem para os ensaios indicados.

| Entregas no M1 | Resultado observado | Limite a superar |
| --- | --- | --- |
| FUT-01 a FUT-03 | A agenda arbitra disputas. A biografia distingue papéis e a escuta depende do lugar. | A [biografia](<docs/evaluation/poc/FUT-02.md>) admite 64 fatos por raiz. A [praça](<docs/evaluation/poc/FUT-03.md>) reuniu até 100 pessoas. |
| FUT-04 a FUT-07 | A rotina reage ao emprego. [FUT-06](<docs/evaluation/poc/FUT-06.md>) exercita dez canais emocionais e [FUT-07](<docs/evaluation/poc/FUT-07.md>) verifica risco e rota. | A [rotina](<docs/evaluation/poc/FUT-04.md>) acompanha uma trabalhadora e um posto. A [memória](<docs/evaluation/poc/FUT-05.md>) guarda até 64 episódios. |
| FUT-08 a FUT-12 | Pagamento, retirada e consumo são separados. Preços aprendidos, turnos, crédito e correções mudam decisões. | O [teste de preços](<docs/evaluation/poc/FUT-09.md>) compara duas ofertas independentes. Cada [diário de rumores](<docs/evaluation/poc/FUT-12.md>) acompanha uma proposição por observador e pessoa avaliada. |
| FUT-13 a FUT-15 | O jogo pode interromper uma retirada, consultar causas e receber a fala permitida a cada ouvinte. | A [sessão](<docs/evaluation/poc/FUT-13.md>) cobre uma caminhada paga. A [consulta](<docs/evaluation/poc/FUT-14.md>) cobre dívida, atraso, recusa fundamentada e rumor contestado. A encenação usa um consumidor de teste. |
| FUT-16 | Um turno de trabalho muda a quitação de Ana e a resposta ao novo pedido. A retomada reproduz o dia 30 em cada ramo. | O [ensaio](<docs/evaluation/poc/FUT-16.md>) fixa os três papéis comerciais e o pedido de cinco moedas. A intervenção na porta fica fora dos arquivos do mês. Quatro sementes variaram a manutenção do posto e a oportunidade de contato. Houve uma demissão, nenhum relato e nenhuma recusa. |

## Vida contínua na vila

As [fichas VIV](<docs/engineering/society-dag.md#vida-contínua-na-vila>) ligam a rotina de cada pessoa aos resultados da vila. A prova mensal inclui memória, recontratação, negociação, circulação de notícias e diagnóstico de falhas. A busca automática por histórias em VIV-06 e o ensaio de 365 dias em VIV-08 usam essa prova como referência depois do MVP.

## O que o criador define

O criador pode fixar o mapa, os moradores de origem, seus cargos, recursos e locais. A [importação](<docs/evaluation/poc/UNI-01.md>) preservou esses dados ao preencher as vagas. O [gerador interno](<docs/architecture/adr/0101-authored-worlds.md>) oferece parâmetros assistidos ou explícitos. A [calibração](<docs/evaluation/poc/CAL-01.md>) apontou incompatibilidades e aceitou uma crise intencional.

**Profissões.** O universo definirá necessidades, habilidades e ações. No MVP, o histórico registra a aula, a prática e os consertos pagos. Depois, OFC-04 testará quando a medicina pode sustentar uma pessoa e quando ela também recorre à carpintaria. Um rótulo nunca decidirá sozinho quais ações a pessoa pode realizar.

**Comparação posterior.** Repetir o cenário configurado com as mesmas condições externas, retirando os vínculos iniciais sob estudo. Medir sobrevivência, produção, especialização, desigualdade, cooperação e conflito. Uma organização diferente pode ser coerente. Manter o modo configurado qualquer que seja o resultado.

## Questões para o próximo debate

- **Coordenação e liderança.** Proposta para depois do MVP, antes das campanhas longas. Variar escassez e interdependência, observar delegação, influência, resistência e conflitos. Comparar uma autoridade indicada, um conselho e a coordenação sem chefia. Investigar os casos de colapso sem exigir um líder ou atribuir o desfecho à sua ausência.
- **Preços dos serviços.** Até onde o prestador pode negociar e como urgência, personalidade e reputação afetam a cobrança permanece em aberto.
- **Limite de calibração.** Definir orçamento, tolerâncias e número de sementes antes dos ensaios. Cinco rodadas foram um exemplo para discussão.

## Horizonte posterior

**Horizonte de 50 anos.** Após a campanha anual, reavaliar [VDA-05 a VDA-08](<docs/planning/archive/ROADMAP-native.md#vda>). O [protocolo](<docs/engineering/gpu-qualification.md#desenho-dos-ensaios>) prevê comparar fechamentos anuais, retomar nos anos 1, 10, 25 e 49 e confirmar 24 execuções em três modos. A passagem a décadas exige decisão própria. O [piloto anual anterior](<docs/evaluation/2026-12-31-metal-village.md>) usou compras agendadas.

**Outras expansões.** Reavaliar relevo, drenagem, clima, biomas, instituições, sucessão e diplomacia com base nas necessidades verificadas depois do MVP. A [lista de prioridades posteriores](#depois-do-mvp) separa essas expansões das provas da vila local.

## DAG

Cada linha é uma tarefa. As vírgulas significam que **todas** as dependências precisam de aceite integrado. O comando `cargo xtask roadmap next` confirma as linhas pendentes disponíveis na revisão integrada. O desenvolvimento de cada uma requer autorização do mantenedor. VRM-08 é o único requisito externo. A auditoria confere seu recibo no índice anterior. O [guia v4](<docs/engineering/society-dag.md>) define testes, donos de escrita e evidências.

<!-- poc:begin -->

| ID | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| MAP-01 | Validar o contrato de mapa importado e cenário | — | Concluída | [Prova](<docs/evaluation/poc/MAP-01.md>) |
| FAL-01 | Expor atos de diálogo e percepções individuais para encenação | — | Concluída | [Prova](<docs/evaluation/poc/FAL-01.md>) |
| JOG-01 | Definir pedidos, ações pendentes e resultados do jogo | — | Concluída | [Prova](<docs/evaluation/poc/JOG-01.md>) |
| RIT-01 | Avançar o relógio por eventos com ordem estável e pausa | VRM-08 | Concluída | [Prova](<docs/evaluation/poc/RIT-01.md>) |
| MAP-02 | Gerar ou carregar locais, construções e rotas com custo | MAP-01, RIT-01 | Concluída | [Prova](<docs/evaluation/poc/MAP-02.md>) |
| MAP-03 | Povoar, distribuir recursos e verificar o cenário | MAP-02 | Concluída | [Prova](<docs/evaluation/poc/MAP-03.md>) |
| NPC-01 | Integrar necessidades, emoções, traços e memória | RIT-01 | Concluída | [Prova](<docs/evaluation/poc/NPC-01.md>) |
| NPC-02 | Escolher objetivos e rever planos de deslocamento | MAP-03, NPC-01 | Concluída | [Prova](<docs/evaluation/poc/NPC-02.md>) |
| MER-01 | Produzir, trabalhar, remunerar e controlar estoques | MAP-03 | Concluída | [Prova](<docs/evaluation/poc/MER-01.md>) |
| MER-02 | Disputar bens, comprar, consumir e contrair dívida | MER-01, NPC-02 | Concluída | [Prova](<docs/evaluation/poc/MER-02.md>) |
| FAL-02 | Resolver encontros, turnos, tom e escuta | FAL-01, NPC-02 | Concluída | [Prova](<docs/evaluation/poc/FAL-02.md>) |
| FAL-03 | Ligar promessas, confiança, comércio e novas decisões | FAL-02, MER-02 | Concluída | [Prova](<docs/evaluation/poc/FAL-03.md>) |
| LIN-01 | Persistir eventos, comandos e pontos de retomada | RIT-01 | Concluída | [Prova](<docs/evaluation/poc/LIN-01.md>) |
| LIN-02 | Consultar data e local, abrir um ramo e continuar a vila | LIN-01, FAL-03 | Concluída | [Prova](<docs/evaluation/poc/LIN-02.md>) |
| JOG-02 | Integrar ações físicas e interrupções ao relógio | JOG-01, NPC-02, LIN-01 | Concluída | [Prova](<docs/evaluation/poc/JOG-02.md>) |
| JOG-03 | Jogar o dia 15 pelo consumidor de teste e comparar futuros | JOG-02, LIN-02 | Concluída | [Prova](<docs/evaluation/poc/JOG-03.md>) |
| POR-01 | Verificar os mesmos casos em Metal e CUDA | RIT-01 | Concluída | [Prova](<docs/evaluation/poc/POR-01.md>) |
| FUT-01 | Agenda por lotes e revalidação | JOG-03 | Concluída | [Prova](<docs/evaluation/poc/FUT-01.md>) |
| FUT-02 | História por pessoa, local e papel | JOG-03 | Concluída | [Prova](<docs/evaluation/poc/FUT-02.md>) |
| FUT-03 | Vizinhança e escuta na GPU | JOG-03 | Concluída | [Prova](<docs/evaluation/poc/FUT-03.md>) |
| FUT-04 | Lares, empregos e rotinas mutáveis | FUT-02 | Concluída | [Prova](<docs/evaluation/poc/FUT-04.md>) |
| FUT-05 | Memória privada e evocação | FUT-02 | Concluída | [Prova](<docs/evaluation/poc/FUT-05.md>) |
| FUT-06 | Emoções e personalidade em contexto | FUT-05 | Concluída | [Prova](<docs/evaluation/poc/FUT-06.md>) |
| FUT-07 | Objetivos, planos e tempo de viagem | FUT-01, FUT-06 | Concluída | [Prova](<docs/evaluation/poc/FUT-07.md>) |
| FUT-08 | Compra, retirada e consumo separados | FUT-07 | Concluída | [Prova](<docs/evaluation/poc/FUT-08.md>) |
| FUT-09 | Preços aprendidos por cada pessoa | FUT-08 | Concluída | [Prova](<docs/evaluation/poc/FUT-09.md>) |
| FUT-10 | Conversas com vontades independentes | FUT-03, FUT-06 | Concluída | [Prova](<docs/evaluation/poc/FUT-10.md>) |
| FUT-11 | Promessas, crédito e reparação | FUT-08, FUT-10 | Concluída | [Prova](<docs/evaluation/poc/FUT-11.md>) |
| FUT-12 | Rumores, fontes e correções | FUT-11 | Concluída | [Prova](<docs/evaluation/poc/FUT-12.md>) |
| FUT-13 | Controle físico durante a gameplay | FUT-08 | Concluída | [Prova](<docs/evaluation/poc/FUT-13.md>) |
| FUT-14 | Descoberta de histórias e conflitos | FUT-04, FUT-12 | Concluída | [Prova](<docs/evaluation/poc/FUT-14.md>) |
| FUT-15 | Encenação externa dos diálogos | FUT-10 | Concluída | [Prova](<docs/evaluation/poc/FUT-15.md>) |
| FUT-16 | Duas histórias verificáveis no dia 15 | FUT-09, FUT-13, FUT-14, FUT-15 | Concluída | [Prova](<docs/evaluation/poc/FUT-16.md>) |
| UNI-01 | Preservar uma vila, seu mapa e seus moradores iniciais | MAP-03, FUT-04 | Concluída | [Prova](<docs/evaluation/poc/UNI-01.md>) |
| CAL-01 | Configurar a vila de referência por parâmetros sem IA | UNI-01 | Concluída | [Prova](<docs/evaluation/poc/CAL-01.md>) |
| UNI-02 | Resolver viagens e serviços locais dentro e fora de cena | UNI-01, FUT-07, FUT-08 | Concluída | [Prova](<docs/evaluation/poc/UNI-02.md>) |
| UNI-03 | Unificar consultas, ações e área ativa na API local | UNI-02, FUT-13, FUT-15 | Concluída | [Prova](<docs/evaluation/poc/UNI-03.md>) |
| VIV-01 | Integrar a retirada interrompida à história do mês | FUT-16 | Concluída | [Prova](<docs/evaluation/poc/VIV-01.md>) |
| VIV-02 | Preservar biografias além da memória individual | FUT-02, FUT-05 | Concluída | [Prova](<docs/evaluation/poc/VIV-02.md>) |
| EXE-01 | Salvar, ramificar e exportar o mundo com histórico integral | VIV-01, VIV-02, UNI-03 | Concluída | [Prova](<docs/evaluation/poc/EXE-01.md>) |
| VIV-03 | Gerar rotinas de trabalho e recontratação na vila | CAL-01, UNI-02 | Concluída | [Prova](<docs/evaluation/poc/VIV-03.md>) |
| VIV-04 | Repetir negociações, produção e consumo entre lares | VIV-03, FUT-09, FUT-11 | Concluída | [Prova](<docs/evaluation/poc/VIV-04.md>) |
| VIV-07 | Localizar e reproduzir desvios na vila integrada | VIV-04, EXE-01 | Concluída | [Prova](<docs/evaluation/poc/VIV-07.md>) |
| OFC-01 | Ligar aprendizado, prática e perda de destreza a um serviço | CAL-01, FUT-05 | Concluída | [Prova](<docs/evaluation/poc/OFC-01.md>) |
| OFC-02 | Escolher prestadores pela demanda e concorrência locais | OFC-01, VIV-04 | Concluída | [Prova](<docs/evaluation/poc/OFC-02.md>) |
| OFC-03 | Medir qualidade das entregas e credibilidade do prestador | OFC-02, FUT-12 | Concluída | [Prova](<docs/evaluation/poc/OFC-03.md>) |
| VIV-05 | Propagar notícias e correções por encontros autônomos | VIV-04, FUT-12 | Concluída | [Prova](<docs/evaluation/poc/VIV-05.md>) |
| CAL-02 | Calibrar e validar o cenário configurado em casos inéditos | OFC-03, VIV-05, VIV-07 | Concluída | [Prova](<docs/evaluation/poc/CAL-02.md>) |
| EXE-02 | Entregar o universo calibrado em um executável local | CAL-02, EXE-01 | Concluída | [Prova](<docs/evaluation/poc/EXE-02.md>) |
| MVP-01 | Provar a vila autônoma por 30 dias pelo pacote local | EXE-02 | Concluída | [Prova](<docs/evaluation/poc/MVP-01.md>) |
| CAL-03 | Comparar o modo livre com a referência configurada | MVP-01 | Pendente | — |
| UNI-04 | Ampliar territórios, regras de governo e rotas comerciais | MVP-01 | Pendente | — |
| HER-01 | Transmitir predisposições e capacidades pela genealogia | MVP-01 | Pendente | — |
| HER-02 | Ligar saúde e necessidade de atendimento à vida cotidiana | HER-01 | Pendente | — |
| OFC-04 | Comparar especialização e combinação de ofícios | HER-02 | Pendente | — |
| VIV-06 | Descobrir histórias pelas relações e causas registradas | MVP-01, FUT-14 | Pendente | — |
| FOC-01 | Medir seleção local e avanço distante sem mudar decisões | MVP-01, FUT-03 | Pendente | — |
| EXE-03 | Resumir o histórico antigo sob limite opcional de disco | MVP-01 | Pendente | — |
| VIV-08 | Comparar a campanha anual em rotina e crise | FOC-01 | Pendente | — |
| POR-02 | Cruzar salvamentos e medir o limite da simulação integrada | POR-01, MVP-01 | Pendente | — |

<!-- poc:end -->

## Decisões

- **Mundo gerado ou importado.** Um contrato comum representa locais e tempos de viagem. A ocupação do mapa importado fica separada da geografia fornecida. O diagnóstico informa restrições incompatíveis. O cenário pode exigir escassez, desemprego e conflito.
- **História individual.** Simular atos, ouvintes e consequências mesmo longe do jogador. Guardar tudo no MVP. Depois, com limite de disco escolhido pelo jogador, resumir o passado mais antigo preservando o estado, as memórias transmitidas, os registros do mundo e todas as consequências vivas. Informar as datas recuperáveis. Avançar entre eventos e reexecutar entradas registradas permite economizar trabalho. Inventar acontecimentos na primeira visita fica excluído.
- **Uma GPU por execução.** Bibliotecas e kernels em Rust. A CPU cuida de estrutura, submissão, transporte, supervisão e arquivos. Cada perfil exige provas próprias. Aumentar o mundo até o orçamento medido, com recusa explícita ao ultrapassá-lo.
- **Autoria sem IA.** Preservar dados obrigatórios. Variar só os parâmetros permitidos antes da entrega. Manter as regras matemáticas fixas durante a partida.
- **Pacote integral.** Compartilhar o mundo inteiro, com estado e servidor local. O pacote exclui o gerador, a recalibração e a exportação de componentes isolados.

## Contrato público proposto

O [contrato com o jogo](<docs/engineering/society-dag.md#configuração-pelo-jogo>) começa depois da geração. O criador usa ferramentas separadas para gerar, importar, calibrar e validar.

| O jogo pede | O motor entrega |
| --- | --- |
| Abrir o pacote e consultar capacidades | Identidade do mundo, versão das regras, locais e ações disponíveis |
| Informar posição, área ativa e locais representados | Eventos pertinentes e continuidade dos moradores distantes. A mudança de foco sozinha preserva o futuro |
| Avançar até um instante ou condição e pausar | Último instante confirmado, motivo da parada, pendências e revisão |
| Consultar pessoa, local e histórico | Dados limitados ao observador, à data e ao ramo, sem consumir sorteios |
| Consumir ações e diálogos | Intenção, destino e duração esperada ou atos resolvidos com tom, assunto e sinais permitidos |
| Informar bloqueio, proposta ou resultado físico | Aceite, recusa ou replanejamento na GPU. Reenvio idêntico preserva o resultado |
| Salvar, reabrir e criar um ramo | Datas disponíveis, continuação independente ou motivo da indisponibilidade, sem reconstruir fatos ausentes |

O consumidor pode dar voz às falas já resolvidas. O jogo pode só renderizar movimentos ou executar tentativas físicas delegadas. O motor resolve as ações autônomas e continua responsável pelo tempo, custos e mudanças de estado.

## Contrato de execução

`cargo xtask roadmap audit` confere a árvore integrada ou candidata offline. Em uma revisão limpa de `origin/main`, `cargo xtask roadmap next` confirma online a lista disponível. Use uma worktree e um PR por tarefa. `cargo xtask roadmap qualify` identifica a prova de memória pendente. Veja o [guia dos agentes](<docs/planning/prompts/README.md>) e os [limites de execução](<docs/planning/archive/ROADMAP-native.md#capacidade-e-interrupção>).

## Referências anteriores

As remissões históricas de fichas preservadas apontam para as seções correspondentes do [roteiro de 136 fichas](<docs/planning/archive/ROADMAP-native.md>). As tarefas desse acervo fornecem casos e testes para os marcos originais e a prova local.

<a id="rig"></a>[RIG](<docs/planning/archive/ROADMAP-native.md#rig>) · <a id="vrm"></a>[VRM](<docs/planning/archive/ROADMAP-native.md#vrm>) · <a id="det"></a>[DET](<docs/planning/archive/ROADMAP-native.md#det>) · <a id="geo"></a>[GEO](<docs/planning/archive/ROADMAP-native.md#geo>) · <a id="pop"></a>[POP](<docs/planning/archive/ROADMAP-native.md#pop>) · <a id="sav"></a>[SAV](<docs/planning/archive/ROADMAP-native.md#sav>) · <a id="api"></a>[API](<docs/planning/archive/ROADMAP-native.md#api>) · <a id="bio"></a>[BIO](<docs/planning/archive/ROADMAP-native.md#bio>) · <a id="cog"></a>[COG](<docs/planning/archive/ROADMAP-native.md#cog>) · <a id="trc"></a>[TRC](<docs/planning/archive/ROADMAP-native.md#trc>) · <a id="org"></a>[ORG](<docs/planning/archive/ROADMAP-native.md#org>) · <a id="vda"></a>[VDA](<docs/planning/archive/ROADMAP-native.md#vda>) · <a id="loc"></a>[LOC](<docs/planning/archive/ROADMAP-native.md#loc>) · <a id="esc"></a>[ESC](<docs/planning/archive/ROADMAP-native.md#esc>) · <a id="bas"></a>[BAS](<docs/planning/archive/ROADMAP-native.md#bas>) · <a id="vel"></a>[VEL](<docs/planning/archive/ROADMAP-native.md#vel>) · <a id="lib"></a>[LIB](<docs/planning/archive/ROADMAP-native.md#lib>)

<a id="e1"></a>[E1](<docs/planning/archive/ROADMAP-native.md#e1>) · <a id="e2"></a>[E2](<docs/planning/archive/ROADMAP-native.md#e2>) · <a id="e3"></a>[E3](<docs/planning/archive/ROADMAP-native.md#e3>) · <a id="e4"></a>[E4](<docs/planning/archive/ROADMAP-native.md#e4>) · <a id="p00"></a>[P00](<docs/planning/archive/ROADMAP-native.md#p00>) · <a id="lar-07"></a>[LAR-07](<docs/planning/archive/ROADMAP-native.md#lar-07>) · <a id="int-01"></a>[INT-01](<docs/planning/archive/ROADMAP-native.md#int-01>) · <a id="grp-01"></a>[GRP-01](<docs/planning/archive/ROADMAP-native.md#grp-01>) · <a id="dia-01"></a>[DIA-01](<docs/planning/archive/ROADMAP-native.md#dia-01>) · <a id="cor-01"></a>[COR-01](<docs/planning/archive/ROADMAP-native.md#cor-01>)

<a id="transição"></a>[transição](<docs/planning/archive/ROADMAP-native.md#transição>) · <a id="protocolos-de-decisão"></a>[protocolos de decisão](<docs/planning/archive/ROADMAP-native.md#protocolos-de-decisão>) · <a id="referência-finita"></a>[referência finita](<docs/planning/archive/ROADMAP-native.md#referência-finita>) · <a id="o-que-compõe-um-mundo-base"></a>[o que compõe um mundo base](<docs/planning/archive/ROADMAP-native.md#o-que-compõe-um-mundo-base>) · <a id="capacidade-e-interrupção"></a>[capacidade e interrupção](<docs/planning/archive/ROADMAP-native.md#capacidade-e-interrupção>) · <a id="dependências-técnicas"></a>[dependências técnicas](<docs/planning/archive/ROADMAP-native.md#dependências-técnicas>)
