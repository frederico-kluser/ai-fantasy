# AI Fantasy · Uma sociedade viva para jogos

**Primeira demonstração** · Gere uma vila com 100 moradores, simule 30 dias e entre no mercado no dia 15. Descubra por que um comerciante negou crédito a uma cliente. Deixe a história seguir ou feche uma porta, interrompa a caminhada dela e acompanhe a próxima escolha. Reabra o mesmo instante e compare os dois futuros.

[Produto](<docs/product.md>) · [Decisões D-51 a D-53](<docs/planning/decisions.md#sociedade-viva-para-jogos>) · [Contrato](<docs/architecture/adr/0097-living-society.md>) · [Execução das tarefas](<docs/engineering/society-dag.md>) · [DAG](#dag)

## Estado do desenvolvimento

A [prova do mercado](<docs/evaluation/poc/JOG-03.md>) concluiu os seis primeiros marcos no Apple M1. A visita preserva o histórico dos 100 moradores por 30 dias. Os dois desfechos físicos seguem a compradora até a próxima intenção. O [cenário](<docs/engineering/native-market-game.md>) usa um calendário fixo e uma entrega externa de alimento para testar a caminhada.

A [expansão local](<roadmap-futere.md>) foi autorizada em 01/01/2027. A [prova dos dois futuros](<docs/evaluation/poc/FUT-16.md>) comparou a dívida de Ana, as notícias sobre o emprego e a resposta a um novo pedido de crédito. A [apresentação em HTML](<docs/ai-fantasy.html>) permite consultar a história e os limites dos testes.

Na [comparação física do relógio](<docs/evaluation/poc/POR-01-rtx.md>), o M1 e a RTX 4070 Laptop produziram os mesmos 69 registros na revisão ensaiada. As séries instrumentadas em CUDA excederam os prazos do supervisor. A retomada de POR-01 deve reduzir os atrasos e repetir os diagnósticos dentro dos limites vigentes. POR-02 aguarda o aceite para cruzar os salvamentos em dois sentidos e medir duas escalas.

O [índice nativo anterior](<ROADMAP-native.md#dag>) preserva as 136 fichas, o inventário da conversão e os recibos. Na transição havia 11 concluídas e quatro conferidas. Os recibos de VRM-04 a VRM-07 e a [auditoria de VRM-08](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) elevaram o total a 16 e liberaram o [relógio por eventos](<docs/engineering/native-timeline.md>). O [roteiro TypeScript](<ROADMAP-legacy.md>) permanece como referência.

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

| Demonstração | Recorte |
| --- | --- |
| Uma compra interrompida | Revalidar a tentativa, preservar a reserva e retomar do ponto de interrupção em [FUT-13](<roadmap-futere.md#fut-13>). |
| Uma história conhecida por pessoas diferentes | Investigar fatos, versões e conflitos respeitando o acesso de cada leitor em [FUT-14](<roadmap-futere.md#fut-14>). |
| Dois futuros para a mesma vila | Comparar a intervenção no emprego, os relatos e a negociação do dia 15. Retomar até o dia 30 e medir o efeito da escala em [FUT-16](<roadmap-futere.md#fut-16>). |

## DAG

Cada linha é uma tarefa. As vírgulas significam que **todas** as dependências precisam de aceite integrado. Uma linha pendente com dependências atendidas está disponível. VRM-08 é o único requisito externo. A auditoria confere seu recibo no índice anterior. O [guia v4](<docs/engineering/society-dag.md>) define testes, donos de escrita e evidências.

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
| POR-01 | Verificar os mesmos casos em Metal e CUDA | RIT-01 | Em curso | — |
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

<!-- poc:end -->

## Decisões

- **Mundo gerado ou importado.** Um contrato comum representa locais e tempos de viagem. A ocupação do mapa importado fica separada da geografia fornecida. O diagnóstico informa restrições incompatíveis. O cenário pode exigir escassez, desemprego e conflito.
- **História individual completa.** Simular atos, ouvintes e consequências mesmo longe do jogador. Avançar entre eventos e reexecutar entradas registradas permite economizar trabalho. Inventar acontecimentos na primeira visita fica excluído.
- **Uma GPU por execução.** Bibliotecas e kernels em Rust. A CPU cuida de estrutura, submissão, transporte, supervisão e arquivos. Cada perfil exige provas próprias. Aumentar o mundo até o orçamento medido, com recusa explícita ao ultrapassá-lo.
- **Depois da demonstração.** Reavaliar países, diplomacia, geologia avançada, sucessão complexa, campanhas de 50 anos, mais fabricantes de GPU e distribuição. Sem cliente web, loja, hospedagem ou LLM dentro do motor.

## Contrato público proposto

| O jogo pede | O motor entrega |
| --- | --- |
| Gerar ou importar e preparar | Mapa identificável, ocupação separada, cenário e diagnóstico de prontidão |
| Avançar até um instante ou condição e pausar | Último instante confirmado, motivo da parada, pendências e revisão |
| Consultar pessoa, local e histórico | Dados limitados ao observador, à data e ao ramo, sem consumir sorteios |
| Consumir ações e diálogos | Intenção, destino e duração esperada ou atos resolvidos com tom, assunto e sinais permitidos |
| Informar bloqueio, proposta ou resultado físico | Aceite, recusa ou replanejamento na GPU. Reenvio idêntico preserva o resultado |
| Salvar e abrir em uma data | Continuação independente com o mesmo passado e sem acesso ao futuro original |

A LLM externa pode dar voz às falas já resolvidas. O jogo pode só renderizar movimentos ou executar tentativas físicas delegadas. O motor resolve as ações autônomas e continua responsável pelo tempo, custos e mudanças de estado.

## Contrato de execução

`cargo xtask roadmap audit` confere a árvore integrada ou candidata offline. Em uma revisão limpa de `origin/main`, `cargo xtask roadmap next` confirma online a lista disponível. Use uma worktree e um PR por tarefa. `cargo xtask roadmap qualify` identifica a prova de memória pendente. Veja o [guia dos agentes](<docs/planning/prompts/README.md>) e os [limites de execução](<ROADMAP-native.md#capacidade-e-interrupção>).

## Referências anteriores

As remissões históricas de fichas preservadas apontam para as seções correspondentes do [roteiro de 136 fichas](<ROADMAP-native.md>). As tarefas desse acervo fornecem casos e testes para os sete marcos.

<a id="rig"></a>[RIG](<ROADMAP-native.md#rig>) · <a id="vrm"></a>[VRM](<ROADMAP-native.md#vrm>) · <a id="det"></a>[DET](<ROADMAP-native.md#det>) · <a id="geo"></a>[GEO](<ROADMAP-native.md#geo>) · <a id="pop"></a>[POP](<ROADMAP-native.md#pop>) · <a id="sav"></a>[SAV](<ROADMAP-native.md#sav>) · <a id="api"></a>[API](<ROADMAP-native.md#api>) · <a id="bio"></a>[BIO](<ROADMAP-native.md#bio>) · <a id="cog"></a>[COG](<ROADMAP-native.md#cog>) · <a id="trc"></a>[TRC](<ROADMAP-native.md#trc>) · <a id="org"></a>[ORG](<ROADMAP-native.md#org>) · <a id="vda"></a>[VDA](<ROADMAP-native.md#vda>) · <a id="loc"></a>[LOC](<ROADMAP-native.md#loc>) · <a id="esc"></a>[ESC](<ROADMAP-native.md#esc>) · <a id="bas"></a>[BAS](<ROADMAP-native.md#bas>) · <a id="vel"></a>[VEL](<ROADMAP-native.md#vel>) · <a id="lib"></a>[LIB](<ROADMAP-native.md#lib>)

<a id="e1"></a>[E1](<ROADMAP-native.md#e1>) · <a id="e2"></a>[E2](<ROADMAP-native.md#e2>) · <a id="e3"></a>[E3](<ROADMAP-native.md#e3>) · <a id="e4"></a>[E4](<ROADMAP-native.md#e4>) · <a id="p00"></a>[P00](<ROADMAP-native.md#p00>) · <a id="lar-07"></a>[LAR-07](<ROADMAP-native.md#lar-07>) · <a id="int-01"></a>[INT-01](<ROADMAP-native.md#int-01>) · <a id="grp-01"></a>[GRP-01](<ROADMAP-native.md#grp-01>) · <a id="dia-01"></a>[DIA-01](<ROADMAP-native.md#dia-01>) · <a id="cor-01"></a>[COR-01](<ROADMAP-native.md#cor-01>)

<a id="transição"></a>[transição](<ROADMAP-native.md#transição>) · <a id="protocolos-de-decisão"></a>[protocolos de decisão](<ROADMAP-native.md#protocolos-de-decisão>) · <a id="referência-finita"></a>[referência finita](<ROADMAP-native.md#referência-finita>) · <a id="o-que-compõe-um-mundo-base"></a>[o que compõe um mundo base](<ROADMAP-native.md#o-que-compõe-um-mundo-base>) · <a id="capacidade-e-interrupção"></a>[capacidade e interrupção](<ROADMAP-native.md#capacidade-e-interrupção>) · <a id="dependências-técnicas"></a>[dependências técnicas](<ROADMAP-native.md#dependências-técnicas>)
