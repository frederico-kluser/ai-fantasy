# AI Fantasy · Uma sociedade viva para jogos

**Primeira demonstração** · Gere uma vila com 100 moradores, simule 30 dias e entre no mercado no dia 15. Descubra por que um comerciante negou crédito a uma cliente. Deixe a história seguir ou feche uma porta, interrompa a caminhada dela e acompanhe a próxima escolha. Reabra o mesmo instante e compare os dois futuros.

[Produto](<docs/product.md>) · [Decisões D-51 a D-61](<docs/planning/decisions.md#sociedade-viva-para-jogos>) · [Contrato](<docs/architecture/adr/0097-living-society.md>) · [Execução das tarefas](<docs/engineering/society-dag.md>) · [Ordem das entregas](#ordem-das-entregas) · [DAG](#dag)

## Estado do desenvolvimento

A [prova do mercado](<docs/evaluation/poc/JOG-03.md>) concluiu os seis primeiros marcos no Apple M1. A visita preserva o histórico dos 100 moradores por 30 dias. Os dois desfechos físicos seguem a compradora até a próxima intenção. O [cenário](<docs/engineering/native-market-game.md>) usa um calendário fixo e uma entrega externa de alimento para testar a caminhada.

As [16 entregas da expansão local](#expansão-local) têm provas no M1. A próxima pergunta é se os próprios moradores iniciam e repetem essas interações ao longo do tempo. O [plano de integração](#ordem-das-entregas) começa pelo mundo fornecido pelo jogo e usa a porta trancada como controle de continuidade até o fim do mês. [Ver a demonstração em HTML](<docs/ai-fantasy.html>).

Na [comparação física do relógio](<docs/evaluation/poc/POR-01-rtx.md>), o M1 e a RTX 4070 Laptop produziram os mesmos 69 registros na revisão ensaiada. As séries instrumentadas em CUDA excederam os prazos do supervisor. A retomada de POR-01 deve reduzir os atrasos e repetir os diagnósticos dentro dos limites vigentes. POR-02 aguarda o aceite para cruzar os salvamentos em dois sentidos e medir duas escalas.

O [índice nativo anterior](<docs/planning/archive/ROADMAP-native.md#dag>) preserva as 136 fichas, o inventário da conversão e os recibos. Na transição havia 11 concluídas e quatro conferidas. Os recibos de VRM-04 a VRM-07 e a [auditoria de VRM-08](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) elevaram o total a 16 e liberaram o [relógio por eventos](<docs/engineering/native-timeline.md>). O [roteiro TypeScript](<docs/planning/archive/ROADMAP-legacy.md>) permanece como referência.

## Ordem das entregas

**Próximo passo de produto · UNI-01.** Receber uma vila que o criador já desenhou, com moradores e condições que ele quer preservar. O primeiro teste é fazer um morador sair de casa, usar um serviço e voltar, mesmo quando o jogo só mostra parte do percurso. A qualificação [POR-01 e POR-02](<docs/engineering/society-dag.md#por-01>) segue em paralelo. A sequência abaixo orienta prioridades. O [DAG](#dag) indica quais trabalhos podem avançar de forma independente.

| Ordem | Entrega planejada | Como saber se funcionou |
| --- | --- | --- |
| 1 | [Mundo e API local](<docs/engineering/society-dag.md#uni-01>) · UNI-01 a 03 | Preservar mapa, territórios, pessoas e cargos. Ligar casas, mercado e prefeitura por viagens com duração e custo. Mostrar ao jogo só os locais e eventos que consome, mantendo todos os sistemas ativos. |
| 2 | [Continuidade](<docs/engineering/society-dag.md#viv-01>) · VIV-01 e 02, EXE-01 | Salvar uma ação pendente, reabrir, criar outro futuro e exportar o mundo inteiro. Comparar história integral e retenção por limite de disco. |
| 3 | [Regras do universo](<docs/engineering/society-dag.md#cal-01>) · CAL-01, HER-01 e 02 | Traduzir escolhas assistidas em parâmetros sem IA. Testar uma população minimamente estruturada, com predisposições familiares, saúde, capacidades excepcionais e necessidades de cuidado. |
| 4 | [Trabalho e serviços](<docs/engineering/society-dag.md#ofc-01>) · OFC-01, VIV-03 e 04, OFC-02 e 03 | Ligar prática e perda de destreza a oportunidades, renda, qualidade e reputação. Ver quando a medicina sustenta uma pessoa e quando ela também trabalha com carpintaria. |
| 5 | [Vida coletiva](#vida-contínua-na-vila) · VIV-05 a 07, FOC-01 | Seguir notícias, decisões e conflitos sem protagonistas fixos. Localizar o primeiro desvio. Medir o custo de mudar a área ativa sem mudar a história. |
| 6 | [Calibração e comparação](<docs/engineering/society-dag.md#cal-02>) · CAL-02 e 03 | Validar primeiro a sociedade configurada. Em seguida, retirar os papéis predefinidos e comparar o modo livre sob as mesmas condições. Limitar as tentativas e decidir se ele se sustenta. |
| 7 | [Entrega e duração](<docs/engineering/society-dag.md#exe-02>) · EXE-02 e VIV-08 | Abrir o mundo calibrado em outro processo pelo servidor local. Avaliar também um ano integrado em rotina e crise. A entrega configurada independe do sucesso do modo livre. |

**Como ler as etapas.** As sete etapas acima reorganizam o que falta. Os [sete marcos originais](#marcos) e a [expansão local](#expansão-local) preservam o que foi medido. Cada nova ficha tem três testes no [guia](<docs/engineering/society-dag.md#universos-configuráveis>). A implementação de cada tarefa continua sujeita a autorização.

## Marcos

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
| FUT-04 a FUT-07 | Trabalho, memória, dez emoções e rotas influenciam as escolhas. | A [rotina](<docs/evaluation/poc/FUT-04.md>) acompanha uma trabalhadora e um posto. A [memória](<docs/evaluation/poc/FUT-05.md>) guarda até 64 episódios. |
| FUT-08 a FUT-12 | Pagamento, retirada e consumo são separados. Preços aprendidos, turnos, crédito e correções mudam decisões. | O [teste de preços](<docs/evaluation/poc/FUT-09.md>) compara duas ofertas independentes. Cada [diário de rumores](<docs/evaluation/poc/FUT-12.md>) acompanha uma proposição por observador e pessoa avaliada. |
| FUT-13 a FUT-15 | O jogo pode interromper uma retirada, consultar causas e receber a fala permitida a cada ouvinte. | A [sessão](<docs/evaluation/poc/FUT-13.md>) cobre uma caminhada paga. A [consulta](<docs/evaluation/poc/FUT-14.md>) cobre dívida, atraso, recusa fundamentada e rumor contestado. A encenação usa um consumidor de teste. |
| FUT-16 | Um turno de trabalho muda a quitação de Ana e a resposta ao novo pedido. A retomada reproduz o dia 30 em cada ramo. | O [ensaio](<docs/evaluation/poc/FUT-16.md>) fixa os três papéis comerciais e o pedido de cinco moedas. A intervenção na porta fica fora dos arquivos do mês. Nas quatro vilas autônomas houve uma demissão, nenhum relato e nenhuma recusa. |

## Vida contínua na vila

**Meta seguinte.** Partir de 100 pessoas, observar um mês sem escolher antecipadamente os protagonistas e explicar por que cada negociação ocorreu ou deixou de ocorrer. Manter o caso de Ana como controle. Aumentar a duração depois de conferir os balanços, as perspectivas e a continuidade da mesma vila. As [fichas VIV](<docs/engineering/society-dag.md#vida-contínua-na-vila>) detalham três testes para cada entrega.

| Etapa | O que queremos demonstrar |
| --- | --- |
| Persistência e memória · VIV-01 e VIV-02 | O resultado físico volta à rotina do morador. Uma lembrança pode perder detalhes enquanto o arquivo integral preserva o fato e sua causa. |
| Autonomia e economia · VIV-03 e VIV-04 | Os moradores procuram trabalho, mudam de posto, produzem, negociam e consomem conforme as próprias necessidades, os recursos e as oportunidades reais. |
| Circulação de notícias e histórias · VIV-05 e VIV-06 | Uma versão percorre encontros da vila. O jogo encontra conflitos, rivalidades e vínculos assimétricos pelas evidências que o observador pode consultar. |
| Diagnóstico e duração · VIV-07 e VIV-08 | Reproduzir o primeiro desvio, corrigir a causa e repetir em outras vilas. Comparar um ano integrado em rotina e crise com os controles mensais. |

## O que o criador define

O [gerador interno](<docs/architecture/adr/0101-authored-worlds.md>) recebe escolhas assistidas, parâmetros avançados e limites de ajuste. O criador pode fixar uma civilização em coordenadas X e Y, indicar uma governante, atribuir riqueza e habilidades a uma pessoa e delimitar terrenos, construções e rotas comerciais. O gerador ocupa as lacunas permitidas e explica incompatibilidades. Uma crise intencional pode ser um resultado válido.

**Teste comparativo.** Medir sobrevivência, produção, especialização, desigualdade, cooperação e conflito em várias sementes. Repetir cada cenário com os mesmos recursos e condições externas, variando a estrutura inicial. Uma organização diferente pode ser coerente. Depois do limite de calibrações, escolher entre manter o modo livre, testar um híbrido ou encerrar essa frente. O modo configurado permanece disponível.

**Profissões.** O universo define necessidades, habilidades e serviços possíveis. A história classifica como médico, carpinteiro ou ambos quem exerce essas atividades. Prática, custo de aprender, demanda percebida, concorrência e preços orientam a escolha. Cada entrega tem qualidade. Um conserto durável ou um atendimento eficaz pode mudar a confiança, a procura e a renda posteriores.

## Questões para o próximo debate

- **Coordenação e liderança.** Proposta para depois de VIV-05, antes das campanhas longas. Variar escassez e interdependência, observar delegação, influência, resistência e conflitos. Comparar uma autoridade indicada, um conselho e a coordenação sem chefia. Investigar os casos de colapso sem exigir um líder ou atribuir o desfecho à sua ausência.
- **Preços dos serviços.** Até onde o prestador pode negociar e como urgência, personalidade e reputação afetam a cobrança permanece em aberto.
- **Limite de calibração.** Definir orçamento, tolerâncias e número de sementes antes dos ensaios. Cinco rodadas foram um exemplo para discussão.

## Horizonte posterior

**Horizonte de 50 anos.** Após a campanha anual e a demonstração de portabilidade, reavaliar [VDA-05 a VDA-08](<docs/planning/archive/ROADMAP-native.md#vda>). O [protocolo](<docs/engineering/gpu-qualification.md#desenho-dos-ensaios>) prevê comparar fechamentos anuais, retomar nos anos 1, 10, 25 e 49 e confirmar 24 execuções em três modos. A passagem a décadas exige decisão própria. O [piloto anual anterior](<docs/evaluation/2026-12-31-metal-village.md>) usou compras agendadas.

**Geografia e sociedade.** Aprofundar relevo, drenagem, clima, biomas, expansão territorial, instituições, sucessão e diplomacia depois de demonstrar os casos locais. Aprofundar planejamento, acústica, controle físico e padrões afetivos quando um caso revelar a necessidade. Estilo de fala e encenação pertencem ao consumidor.

**Portabilidade futura.** Manter o núcleo independente da apresentação. Adiar a escolha de interface de baixo nível e os adaptadores para desktop, web, Unity, Unreal, PlayStation, Xbox e Nintendo Switch. Cada destino precisará de prova própria. A comparação atual entre Metal e CUDA segue no sétimo marco.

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
| POR-01 | Verificar os mesmos casos em Metal e CUDA | RIT-01 | Pendente | — |
| POR-02 | Cruzar salvamentos e medir o limite da simulação integrada | POR-01, JOG-03 | Pendente | — |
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
| UNI-01 | Preservar territórios, sociedades e personagens fornecidos | MAP-03, FUT-04 | Pendente | — |
| UNI-02 | Ligar rotas comerciais, viagens e serviços fora de cena | UNI-01, FUT-07, FUT-08 | Pendente | — |
| UNI-03 | Unificar consultas, ações e área ativa na API local | UNI-02, FUT-13, FUT-15 | Pendente | — |
| VIV-01 | Integrar a retirada interrompida à história do mês | FUT-16 | Pendente | — |
| VIV-02 | Preservar biografias além da memória individual | FUT-02, FUT-05 | Pendente | — |
| EXE-01 | Exportar e ramificar com retenção integral ou adaptativa | VIV-01, VIV-02, UNI-03 | Pendente | — |
| CAL-01 | Configurar o universo e formar a sociedade de referência | UNI-01 | Pendente | — |
| HER-01 | Transmitir predisposições e capacidades pela genealogia | CAL-01, VIV-02 | Pendente | — |
| HER-02 | Ligar saúde e necessidade de atendimento à vida cotidiana | HER-01, UNI-02 | Pendente | — |
| OFC-01 | Ligar aprendizado, prática e perda de destreza às ações | CAL-01, FUT-05 | Pendente | — |
| VIV-03 | Gerar rotinas de trabalho e recontratação na vila | VIV-01, VIV-02, OFC-01, UNI-02 | Pendente | — |
| VIV-04 | Repetir negociações, produção e consumo entre lares | VIV-03, FUT-09, FUT-11 | Pendente | — |
| OFC-02 | Formar especializações mediante procura e concorrência | VIV-04, HER-02 | Pendente | — |
| OFC-03 | Medir qualidade das entregas e credibilidade do prestador | OFC-02, FUT-12 | Pendente | — |
| VIV-05 | Propagar notícias e correções por encontros autônomos | VIV-04, FUT-12 | Pendente | — |
| VIV-06 | Descobrir histórias pelas relações e causas registradas | VIV-05, FUT-14, OFC-03 | Pendente | — |
| VIV-07 | Localizar e reproduzir desvios na vila integrada | VIV-05 | Pendente | — |
| FOC-01 | Medir seleção local e avanço distante sem mudar decisões | UNI-03, FUT-03, VIV-05 | Pendente | — |
| CAL-02 | Calibrar e validar o cenário configurado em casos inéditos | OFC-03, VIV-07, UNI-03 | Pendente | — |
| CAL-03 | Comparar o modo livre com a referência configurada | CAL-02 | Pendente | — |
| EXE-02 | Entregar o universo calibrado em um executável local | EXE-01, CAL-02 | Pendente | — |
| VIV-08 | Comparar a campanha anual em rotina e crise | VIV-06, VIV-07, FOC-01, EXE-01, CAL-02 | Pendente | — |

<!-- poc:end -->

## Decisões

- **Mundo gerado ou importado.** Um contrato comum representa locais e tempos de viagem. A ocupação do mapa importado fica separada da geografia fornecida. O diagnóstico informa restrições incompatíveis. O cenário pode exigir escassez, desemprego e conflito.
- **História individual.** Simular atos, ouvintes e consequências mesmo longe do jogador. Guardar tudo por padrão. Com limite de disco escolhido pelo jogador, resumir o passado mais antigo preservando o estado, as memórias transmitidas, os registros do mundo e todas as consequências vivas. Informar as datas recuperáveis. Avançar entre eventos e reexecutar entradas registradas permite economizar trabalho. Inventar acontecimentos na primeira visita fica excluído.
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

As remissões históricas de fichas preservadas apontam para as seções correspondentes do [roteiro de 136 fichas](<docs/planning/archive/ROADMAP-native.md>). As tarefas desse acervo fornecem casos e testes para os sete marcos.

<a id="rig"></a>[RIG](<docs/planning/archive/ROADMAP-native.md#rig>) · <a id="vrm"></a>[VRM](<docs/planning/archive/ROADMAP-native.md#vrm>) · <a id="det"></a>[DET](<docs/planning/archive/ROADMAP-native.md#det>) · <a id="geo"></a>[GEO](<docs/planning/archive/ROADMAP-native.md#geo>) · <a id="pop"></a>[POP](<docs/planning/archive/ROADMAP-native.md#pop>) · <a id="sav"></a>[SAV](<docs/planning/archive/ROADMAP-native.md#sav>) · <a id="api"></a>[API](<docs/planning/archive/ROADMAP-native.md#api>) · <a id="bio"></a>[BIO](<docs/planning/archive/ROADMAP-native.md#bio>) · <a id="cog"></a>[COG](<docs/planning/archive/ROADMAP-native.md#cog>) · <a id="trc"></a>[TRC](<docs/planning/archive/ROADMAP-native.md#trc>) · <a id="org"></a>[ORG](<docs/planning/archive/ROADMAP-native.md#org>) · <a id="vda"></a>[VDA](<docs/planning/archive/ROADMAP-native.md#vda>) · <a id="loc"></a>[LOC](<docs/planning/archive/ROADMAP-native.md#loc>) · <a id="esc"></a>[ESC](<docs/planning/archive/ROADMAP-native.md#esc>) · <a id="bas"></a>[BAS](<docs/planning/archive/ROADMAP-native.md#bas>) · <a id="vel"></a>[VEL](<docs/planning/archive/ROADMAP-native.md#vel>) · <a id="lib"></a>[LIB](<docs/planning/archive/ROADMAP-native.md#lib>)

<a id="e1"></a>[E1](<docs/planning/archive/ROADMAP-native.md#e1>) · <a id="e2"></a>[E2](<docs/planning/archive/ROADMAP-native.md#e2>) · <a id="e3"></a>[E3](<docs/planning/archive/ROADMAP-native.md#e3>) · <a id="e4"></a>[E4](<docs/planning/archive/ROADMAP-native.md#e4>) · <a id="p00"></a>[P00](<docs/planning/archive/ROADMAP-native.md#p00>) · <a id="lar-07"></a>[LAR-07](<docs/planning/archive/ROADMAP-native.md#lar-07>) · <a id="int-01"></a>[INT-01](<docs/planning/archive/ROADMAP-native.md#int-01>) · <a id="grp-01"></a>[GRP-01](<docs/planning/archive/ROADMAP-native.md#grp-01>) · <a id="dia-01"></a>[DIA-01](<docs/planning/archive/ROADMAP-native.md#dia-01>) · <a id="cor-01"></a>[COR-01](<docs/planning/archive/ROADMAP-native.md#cor-01>)

<a id="transição"></a>[transição](<docs/planning/archive/ROADMAP-native.md#transição>) · <a id="protocolos-de-decisão"></a>[protocolos de decisão](<docs/planning/archive/ROADMAP-native.md#protocolos-de-decisão>) · <a id="referência-finita"></a>[referência finita](<docs/planning/archive/ROADMAP-native.md#referência-finita>) · <a id="o-que-compõe-um-mundo-base"></a>[o que compõe um mundo base](<docs/planning/archive/ROADMAP-native.md#o-que-compõe-um-mundo-base>) · <a id="capacidade-e-interrupção"></a>[capacidade e interrupção](<docs/planning/archive/ROADMAP-native.md#capacidade-e-interrupção>) · <a id="dependências-técnicas"></a>[dependências técnicas](<docs/planning/archive/ROADMAP-native.md#dependências-técnicas>)
