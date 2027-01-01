# Decisões do maintainer

> Registro das decisões do maintainer a partir de 09/11/2026. A direção da vila foi definida
> em 18/12/2026. Decisões estruturais também têm ADR. O produto que resulta delas está em
> [`docs/product.md`](<../product.md>).

## Como ler

- **Origem** diz de onde veio: pergunta da conversa (P1 a P15), item do formulário (Q-xx, S-xx)
  ou "derivada" (consequência registrada pelo agente a pedido do maintainer, que delegou a
  reconstrução do plano).
- Uma decisão só muda com outra decisão registrada aqui.

## Motor nativo em Rust e GPU

**22/12/2026.** O maintainer definiu o produto e delegou as decisões de planejamento. O [ADR 0090](<../architecture/adr/0090-native-gpu-engine.md>) registra a mudança de plataforma. O código do protótipo permanece consultável durante a transição.

| ID | Decisão | Origem e verificação |
| --- | --- | --- |
| D-44 | Entregar o Hermeneutic Core como biblioteca nativa Rust independente de aplicação. Encerrar a fila de React, web, servidor e encenação. | Pedido direto. [LIB-07](<prompts/LIB-07.md>) verifica instalação e reversão. |
| D-45 | Gerar e evoluir o mundo integralmente na GPU. Usar como referência a placa local. O host cuida de controle e I/O. Sem simulação em CPU se a placa faltar. | Pedido direto. O alvo técnico Rust para PTX em sm_89 é a escolha de execução a comprovar em [RIG-08](<prompts/RIG-08.md>). |
| D-46 | Produzir uma base imutável observável que o usuário possa continuar. Separar a evolução de consultas e da futura apresentação. | Pedido direto. [API-08](<prompts/API-08.md>) e [BAS-08](<prompts/BAS-08.md>) provam a continuidade. |
| D-47 | Priorizar desempenho e segurança de memória com fila bloqueante. Impedir avanço se faltar um critério, uma medição ou uma prova. | Pedido direto. Os limites de VRAM, perfis e tempos iniciais são escolhas de planejamento do [protocolo](<../engineering/gpu-qualification.md>). |
| D-48 | Permitir o desenvolvimento com até oito fichas conferidas no Mac à espera da RTX. Quitar em ordem e exigir a prova física para aceite e entrega. Limita D-47 apenas quanto à liberação de desenvolvimento. | Autorização direta em 28/12/2026 para adaptar o verificador conforme o [PR #174](https://github.com/frederico-kluser/ai-fantasy/pull/174). [ADR 0094](<../architecture/adr/0094-mac-functional-check.md>) e [protocolo v2](<../engineering/functional-qualification.md>). |
| D-49 | Usar a GPU disponível na máquina, incluindo Metal no Apple M1. Qualificar as capacidades por plataforma e preservar a execução integral das regras na GPU. | Pedido direto de 30/12/2026. [ADR 0095](<../architecture/adr/0095-local-gpu.md>) e [prova física do M1](<../evaluation/2026-12-30-metal.md>). |
| D-50 | Qualificar uma GPU física compatível por execução. Priorizar a conclusão do motor, a correção e a portabilidade entre plataformas. Medir o desempenho em cada perfil. | Pedido direto de 30/12/2026. [ADR 0096](<../architecture/adr/0096-portable-qualification.md>) e [qualificação v3](<../engineering/multiplatform-qualification.md>). |

Para o novo motor, D-44 e D-45 substituem a plataforma de D-09 e D-18 e retiram as integrações de modelos da entrega. O tempo contínuo e as restrições de domínio de D-36 a D-43 continuam onde refletidos no [roteiro ativo](<../../ROADMAP.md>). A narração de D-37 e as metas de avaliação de conversas pertencem ao histórico. D-05, que dispensava tetos, continua descartada.

## Sociedade viva para jogos

**31/12/2026.** O maintainer pediu a reorganização da prova de conceito. O [ADR 0097](<../architecture/adr/0097-living-society.md>) registra a nova direção e seus critérios de verificação. As entregas dependem de implementação e prova.

| ID | Decisão | Origem e verificação |
| --- | --- | --- |
| D-51 | Priorizar a sociedade local para jogos em Rust e GPU. Gerar o mundo ou povoar um mapa preservado. Verificar a prontidão de acordo com o cenário, inclusive em crise. Integrar necessidades, emoções, personalidade, memória, relações, economia e atos de diálogo. | Pedido direto. [Sete marcos](<../../ROADMAP.md>) com uma vila de 100 pessoas por 30 dias e retomada no dia 15. |
| D-52 | Manter a história individual completa desde a origem, inclusive fora do foco. Consultas preservam o futuro. Comandos, pausas e resultados físicos do jogo têm tratamento explícito. O motor valida e resolve efeitos uma vez. A encenação externa recebe o ato já resolvido. | Pedido direto. [História e interação](<../architecture/adr/0097-living-society.md#história-e-interação>) com comparação de ramos, observação distante e devolução repetida. |
| D-53 | Adotar o DAG v4 na prova de conceito. As dependências declaradas substituem a fila única de D-47 e a janela de D-48. Preservar os limites de segurança, a supervisão, os testes, as provas físicas e as pendências do roteiro anterior. | Replanejamento autorizado. [Guia do DAG](<../engineering/society-dag.md>) e [registro das 136 fichas](<archive/ROADMAP-native.md>). D-49 e D-50 continuam em vigor. |
| D-54 | Iniciar a expansão da sociedade no M1 a partir de JOG-03. Usar a dependência funcional de cada entrega e preservar a qualificação por perfil, inclusive POR-01 e POR-02. | Pedido de 01/01/2027 para avançar em tudo que independe da RTX. [ADR 0099](<../architecture/adr/0099-local-society-expansion.md>) e [fichas FUT](<../engineering/society-dag.md#expansão-local>). |
| D-55 | Concentrar o planejamento no ROADMAP e integrar os resultados FUT. Priorizar autonomia coletiva, economia recorrente, memória, propagação social, consequências persistentes e diagnóstico de campanhas longas. | Pedido de planejamento de 01/01/2027. [Etapas e limites](<../../ROADMAP.md#vida-contínua-na-vila>) e [critérios propostos](<../engineering/society-dag.md#vida-contínua-na-vila>). Preservar as provas existentes e a autorização por tarefa. |
| D-56 | Priorizar a configuração de territórios, assentamentos, personagens, recursos, serviços e rotas. Todos os sistemas continuam ativos. O jogo escolhe a representação e informa seu foco. | [UNI-01 a 03](<../engineering/society-dag.md#uni-01>) e [FOC-01](<../engineering/society-dag.md#foc-01>) comparam eventos e efeitos dentro e fora de cena. |
| D-57 | Usar opções assistidas e regras explícitas sem IA. Calibrar apenas dentro dos limites autorizados. Validar o cenário configurado antes de testar especializações livres com tentativas limitadas. Manter o modo configurado. | [CAL-01](<../engineering/society-dag.md#cal-01>), [CAL-02 e 03](<../engineering/society-dag.md#cal-02>). Comparar cenários equivalentes e reservar sementes independentes. |
| D-58 | Manter o histórico integral por padrão. Com limite de armazenamento escolhido pelo jogador, resumir os registros antigos preservando o presente, as consequências e os saberes transmitidos. Informar os cortes recuperáveis. | [EXE-03](<../engineering/society-dag.md#exe-03>) altera a retenção de D-52 somente no modo adaptativo. Conferir a mesma continuação nas duas políticas. |
| D-59 | Entregar o universo inteiro como executável com servidor e API locais. As regras calibradas permanecem fixas. Restringir geração, edição de parâmetros e calibração às ferramentas internas. Adiar outros alvos de distribuição. | [ADR 0101](<../architecture/adr/0101-authored-worlds.md>) e [EXE-02](<../engineering/society-dag.md#exe-02>). Só o pacote completo pode ser compartilhado pelo produto. |
| D-60 | Representar capacidades físicas e especiais e predisposições por herança probabilística ao longo da genealogia. Distinguir condições hereditárias e adoecimento no decorrer da vida. | [HER-01 e 02](<../engineering/society-dag.md#her-01>) ligam o histórico familiar e a saúde às escolhas e à procura por atendimento. |
| D-61 | Predefinir habilidades, necessidades e ações. Inferir especializações pelas atividades registradas. Vincular prática, perda gradual de destreza, demanda, preço, qualidade e confiança aos resultados de cada entrega. | [OFC-01 a 03](<../engineering/society-dag.md#ofc-01>) testam um serviço. [OFC-04](<../engineering/society-dag.md#ofc-04>) compara ocupações combinadas. |
| D-62 | Provar primeiro o MVP da sociedade local em um perfil qualificado. Portabilidade final, novos destinos e refinamentos ficam após o aceite. Preservar a qualificação independente do relógio em POR-01. | Pedido do mantenedor. O [recorte proposto](<../../ROADMAP.md#mvp-da-sociedade-local>) reúne autonomia, consequência social e continuação pelo mesmo pacote em [MVP-01](<../engineering/society-dag.md#mvp-01>). A prova cruzada POR-02 depende desse resultado. |

D-51 adia a meta de 50 anos de D-36 até demonstrar o primeiro mês. D-52 substitui, para esta prova, a reconstrução posterior por totais de D-38 e os trechos de D-40 a D-43 que dependiam dela. A reprodução do histórico confirmado continua obrigatória nas datas preservadas por D-58. A qualificação das fichas anteriores mantém o protocolo de origem.

## Decisões vigentes

As linhas abaixo documentam a vigência no protótipo. Para o motor nativo, aplicam-se as mudanças de escopo acima.

| Id | Decisão | Origem | Onde está |
| --- | --- | --- | --- |
| D-09 | **O motor é o produto.** O AI Fantasy é um simulador web de conversas com NPCs que simulam pessoas. O resto do planejamento antigo é descartado. | P1 | ADR 0013, `product.md` |
| D-10 | **Simula-se uma fatia de conversa, não o mundo.** Dentro dela o tempo anda em ticks, o corpo cansa, os status mudam e necessidades aparecem; quem está presente, e a que distância, afeta cada um conforme o laço. | P2, Q-01 | ADR 0013, simulação §3 e §6 |
| D-11 | **O mundo espera o jogador.** Ticks avançam pelos atos; na vez do jogador tudo pausa; entre NPCs, passo a passo ou automático. | P3 | simulação §11 |
| D-12 | **Status em camadas:** corpo, emoções, vontades (15, pela pirâmide de Maslow), laços, percepção do momento e traços. | P4, Q-13, Q-14 | simulação §5 |
| D-13 | **Cada fala é ato × tom × tópico, com valores.** Paquera e provocação são combinações. | P5 | `dialogue-acts.md` |
| D-14 | **O jogador é um personagem simulado:** decide os atos, mas sente tudo e transparece; pode largar o controle, como no The Sims. Decisões e interações passadas formam tendências (as recentes pesam mais) e um padrão mantido vira traço fixo, para todos. | P6 | simulação §7 e §13 |
| D-15 | **Turnos pela vontade de agir:** interrupções, silêncios e saídas surgem sozinhos; a fatia termina quando sobra uma pessoa (a especificação acrescentou o fim por 60 ticks de silêncio, "a conversa morreu"). | P7 | simulação §11 |
| D-16 | **A cena é uma grade com paredes;** distância e audição saem da geometria; a grade cobre só o lugar da cena. | P8 | simulação §3.1 e §8.2 |
| D-17 | **Personagens e laços nascem de arquétipos com história gerada;** a criação à mão usa as mesmas peças. | P9 | `presets.md` |
| D-18 | **Núcleo em TypeScript puro e determinístico;** WebAssembly só se o passo do motor passar de 16 ms com 8 personagens. | P10, Q-10 | ADR 0014 |
| D-19 | **Site em `localhost` com IA só via OpenRouter:** SOM `typesafe/jev-1.14`, texto `xiaomi/mimo-v2.6-pro`; chave só no servidor local; sem IA local por agora (LFM3 e d1 no futuro). **O motor decide tudo; os modelos só traduzem.** | P11, P1, Q-08, Q-09, Q-11, Q-14, Q-38 | ADR 0015, ADR 0016 |
| D-20 | **Entrada livre do jogador:** segue direto quando o SOM tem certeza; com confiança abaixo de 7000 bp, aparece a etiqueta "entendido como" para confirmar ou corrigir. | P12 | `ai-integration.md` |
| D-21 | **Qualquer cenário e qualquer tipo de personagem:** a premissa digitada vira presets pelo SOM; o motor só conhece presets; o modelo de texto usa o enredo. **A pirâmide de Maslow é o coração do jogo.** | P13 | `presets.md` |
| D-22 | **Sem limites de conteúdo próprios.** Valem as políticas do OpenRouter e de cada modelo, e a lei. | P14 | ADR 0015 |
| D-23 | **Validação pelo pacote B:** nota de naturalidade ≥ 4, coerência ≥ 90%, zero fatos inventados, leitura do SOM ≥ 90%, ≤ 5 s por fala (p95), teto de custo, passo ≤ 16 ms; teste cego com 3 a 5 pessoas antes de declarar validado. | P15, Q-07 | `evaluation.md` |
| D-24 | **Visão:** o projeto vai servir para criar sistemas de NPCs melhores para jogos e mods. | pedido do maintainer | `product.md` |
| D-25 | **Gates completos de qualidade** (TDD, cobertura e mutação) desde já. | Q-06 | ADR 0018 |
| D-26 | **Replay exato** com seed, e um modo de forçar o caminho dos sorteios para testes. | Q-12 | ADR 0017 |
| D-27 | **Processo enxuto:** uma tarefa por branch e PR, com prompt próprio; tarefas sem dependência pendente podem correr em paralelo; sem ondas, juiz ou manifesto com hash. | derivada de D-09 | `ROADMAP.md`, `planning/prompts/README.md` |
| D-28 | **Código do produto neste repositório, em monorepo** (`packages/`, `apps/`). A pasta `lab/` da Q-05 foi absorvida: o laboratório é o próprio simulador com o inspetor. | Q-05, Q-02, derivada | `architecture/overview.md` |
| D-29 | **Governança atualizada:** "offline-first" deixa de ser princípio; "o motor decide, os modelos só traduzem" passa a ser princípio inegociável; registrada a exceção da fase inicial para mudanças grandes com um único maintainer. | derivada de D-19 | `GOVERNANCE.md` |
| D-30 | **Segunda rodada autônoma** (2026-12-13): agentes executam o ROADMAP até a EVAL-03 sem perguntar, até 2 tarefas em paralelo; o merge exige só o CI verde, sem revisor separado; os testes ao vivo usam a chave do ambiente do maintainer. Lacunas se resolvem pela opção mais simples que respeita as regras, registrada no PR e no diário. **Pausada pelo maintainer no mesmo dia** (diário, §7). | plano de continuação de 2026-12-13 (respostas 1, 2, 3, 4 e 6) | `ROADMAP.md`, `planning/build-log.md` |
| D-31 | **As 10 decisões tomadas em nome do maintainer em 23/11 ficam confirmadas** (diário da construção, §5). | plano de continuação (resposta 8) | `planning/build-log.md` |
| D-32 | **Testes enxutos até a EVAL-03:** testes do comportamento principal e das invariantes; o resto vai para o backlog de cenários; cobertura 80/70 (motor 85/75), linhas novas ≥ 60%, mutação só como relatório. O modelo de texto segue o `mimo-v2.6-pro`, e a AI-03 compara com o `mimo-v2.6-flash` e o `lfm-3-1.7b`. | pedido do maintainer no plano de continuação (resposta 7 e anotação) | ADR 0022, `engineering/test-backlog.md` |
| D-33 | **Retomada da segunda rodada em 2026-12-17.** O maintainer delegou as decisões operacionais e pediu subagentes, conclusão do ROADMAP e revisão das worktrees existentes. As tarefas seguem D-30 e D-32. Os PRs dependentes foram publicados depois dos squashes de suas dependências. | pedido do maintainer em 2026-12-17 | `ROADMAP.md`, `planning/build-log.md` §8 |
| D-34 | **Calibrar e repetir a EVAL-03.** O Flash com fala breve e o limiar de gasto observado de US$ 0,0089 atingiu p95 de 3,846 s e custo máximo de US$ 0,009257 ante a meta de US$ 0,01. Uma de 12 leituras seguiu sem correção. O Pro segue como padrão, e o Flash será usado na próxima avaliação. Faltam as notas do maintainer e o teste cego depois das metas. O motor mediu média de 8,47 a 9,02 ms e a PERF-01 segue condicional. | rodada técnica de 2026-12-17 | [Relatório](<../evaluation/2026-12-17.md>) |
| D-35 | **Gemini Decision 2 no SOM e DeepSeek V4.1 Flash 1214 na encenação.** A configuração usa `google/gemini-decision-2` pela Decisions API v1 e `deepseek/deepseek-v4.1-flash-1214` pela Chat Completions API. A nova avaliação roda sem limiar de interrupção por gasto e mede o custo real das fatias. Esta escolha atualiza os modelos de D-19, D-32 e D-34. | pedido do maintainer em 2026-12-17 | [Integração](<../architecture/ai-integration.md#3-modelos-e-configuração>), [relatório](<../evaluation/2026-12-17.md>) |

### Direção da vila em 18/12/2026

| Id | Decisão | Origem | Onde está |
| --- | --- | --- | --- |
| D-36 | O Hermeneutic Core passa a ter como meta uma vila de 100 a 300 habitantes por 50 anos. Vida individual contínua, cognição limitada, biologia por sistemas, economia, bens com história e instituições emergentes ampliam o escopo. D-09 a D-16 continuam descrevendo o modo de conversa anterior. | Conversa do maintainer, escolhas 01, 03, 09 e 11 a 20 | [Caderno](<village-vision.md>) e [ADR 0033](<../architecture/adr/0033-village-and-world.md>) |
| D-37 | Na vila o Decision 2 apoia apenas a apresentação sob demanda, com reaproveitamento da interpretação. A LLM narra. Nenhum deles interfere em criação, cognição, evolução, reconstrução ou reprodução. As entradas livres de D-20 e D-21 permanecem delimitadas à experiência de conversa. | Escolhas 02, 09 e 10 e esclarecimento posterior do maintainer | [Produto](<../product.md#9-direção-de-produto-para-a-vila>) |
| D-38 | A cidade observada simula cada pessoa. Estados e países aprendem com cidades e o planeta aprende com regiões. Os totais fora de foco condicionam a reconstrução completa na volta. Treino e atualização são separados da campanha. O histórico da Terra orienta plausibilidade em várias trajetórias. | Escolhas 03 a 08 | [Escalas](<village-vision.md#como-ampliar-a-escala>) |

### Integração da pesquisa de 18/12/2026

As escolhas abaixo orientam o planejamento. Os limiares numéricos da pesquisa permanecem hipóteses até o piloto e o congelamento da amostra.

| Id | Decisão de planejamento | Evidência e revisão |
| --- | --- | --- |
| D-39 | A faixa de 100 a 300 vale na fundação. Todo crescimento, declínio e trânsito fica no balanço. Um limite de capacidade marca interrupção. | [E1 e orçamentos](<archive/ROADMAP-legacy.md#capacidade-e-interrupção>) |
| D-40 | A reprodução usa entradas fixadas. Para escolhas em aberto, sortear condicionalmente e guardar o resultado. Cada efeito entre cidades exige uma continuação conjunta possível, ou detalhe direto antes de confirmar. | [R14 e controles exatos](<research-findings.md#controles-exatos>) |
| D-41 | Antecipar RET-00 sem atrasar a vila. Manter o ensaio cego em RET-07. Avaliar separadamente previsão, reconstrução e custo integrado. | [E3](<archive/ROADMAP-legacy.md#e3>) e [E4](<archive/ROADMAP-legacy.md#e4>) |
| D-42 | Testar primeiro contratos, ofertas e cálculos locais. Fases explícitas resolvem simultaneidade. Cada obrigação tem um registro próprio. A informação disponível limita cada avaliação pessoal. | [E1](<archive/ROADMAP-legacy.md#e1>) e [E2](<archive/ROADMAP-legacy.md#e2>) |
| D-43 | Comparar redução de escala com detalhe direto e modelos complexos com referências simples. Condicionar a expansão ao ganho medido, respeitando suporte, composição social e reservas por escala. | [Síntese de R01 a R16](<research-findings.md#decisões-por-frente>) |

Essas decisões definem a direção. O pedido foi de planejamento e integração de pesquisa. O
[DAG da rodada anterior](<archive/ROADMAP-legacy.md#dag>) não herda autorização de execução das rodadas anteriores.

## O que aconteceu com cada item do formulário

O [formulário](<../studies/decisoes-mvp-conversa.html>) (versão de 2026-11-09, com os itens Q-xx e
S-xx, opções e tradeoffs) teve 14 itens respondidos. Os demais
foram resolvidos pela conversa ou pela especificação, conforme abaixo.

| Itens | Destino |
| --- | --- |
| Q-01, Q-02, Q-03, Q-04, Q-05 | D-10, D-28, D-09 (replanejamento feito nesta revisão), registro e ADRs, D-28 |
| Q-06, Q-07, Q-08, Q-09, Q-10, Q-11, Q-12 | D-25, D-23, D-19 (o DeepSeek foi trocado pelo Mimo na conversa), D-19, D-18, D-19, D-26 |
| Q-13, Q-14 | D-12 (camadas; 15 vontades de Maslow) e D-19 (o modelo nunca decide) |
| Q-15, Q-16, Q-17 | D-13; ADR 0016; probabilidade em bp com faixas (`dialogue-acts.md` §8) |
| Q-18, Q-19, Q-20 | emoções discretas e estado do dia; janela recente e memórias marcantes; continuidade entre fatias (D-14) |
| Q-21, Q-22, Q-23, Q-24, Q-25 | oito eixos de laço; D-17; D-14; até 8 personagens por cena; D-21 com edição da ficha |
| Q-26, Q-27, Q-28, Q-29, Q-30, Q-31 | D-20; o jogador escreve a própria fala; cena com grade; D-11 e D-15; D-15 e modo observar; D-16 |
| Q-32, Q-33, Q-34, Q-35 | descrições em palavras e saída `{fala, gesto}`; pt-BR no registro de cada personagem; inspetor com avaliação cega; D-23 |
| Q-36 | baseline de "LLM livre" **não adotado**: a validação usa as metas do pacote B |
| Q-37, Q-38 | D-22; D-19 |
| S-01, S-02, S-03, S-04 | cenas douradas (`evaluation.md`); acontecimentos de história como ganchos (`presets.md`); ideias dos estudos incorporadas onde couberam; registro em JSONL |
| S-05, S-06, S-07, S-08 | avaliação no site e exportação em Markdown; núcleo antes da IA (ROADMAP); arrumação feita nesta revisão; elenco de referência substituído pelas cenas douradas |

## Decisões substituídas

As decisões D-01 a D-08 foram tomadas em 2026-11-08 para o plano antigo e foram todas
substituídas em 2026-11-09. O texto completo está no histórico do git.

| Id | Decisão antiga | Situação |
| --- | --- | --- |
| D-01 | Motor validado antes do primeiro jogável 2D | substituída por D-09 |
| D-02 | Tempo avança por mover e falar | absorvida por D-11 |
| D-03 | Relações sociais e rumores no centro | absorvida por D-09 e D-12 |
| D-04 | Silhuetas de todos atrás das construções | descartada (fora do produto) |
| D-05 | CPU e GPU da própria máquina, sem teto | descartada (IA via OpenRouter, D-19) |
| D-06 | Visual 2D isométrico, stack em aberto | descartada (fora do produto) |
| D-07 | Região com várias localidades desde o início | substituída por D-10 |
| D-08 | Subagents sem limite, ondas e juiz | substituída por D-27 |
