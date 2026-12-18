# ROADMAP — AI Fantasy · Simulação social assistida

> **Execução do plano de 17/12/2026** · Hermeneutic Core · Base observada `618de4c` · 25 tarefas.
>
> **Primeira entrega desejada** — acompanhar três NPCs diante de um segredo e explicar, para cada um, o que percebeu, por que agiu ou se calou e o que mudou no reencontro. A cena pode terminar sem revelação.
>
> **Rodada concluída** — as 25 tarefas foram integradas. O motor foi avaliado em oito famílias autônomas, com zero inferências nas coortes. A política candidata conservou todas as consultas da reserva. As verificações de código, simulações e coletas usaram o GitHub Actions.

[Escolher a próxima tarefa](#4-dag-e-estado-das-tarefas) · [Distribuir os cenários](#5-paralelismo-e-amostragem) · [Ver as contas](#7-cálculo-e-dispensa-de-consultas) · [Copiar um prompt](#9-prompts-completos) · [Conferir as 61 alternativas](#anexo-a-rastreabilidade-do-caderno) · [Consultar a configuração](#anexo-b-prompt-builder) · [Histórico](#anexo-c-entregas-anteriores)

## 1. Produto e ponto de partida

Quem observa prepara condições iniciais, compara execuções e investiga consequências. Somente os NPCs participam. As regras determinam elegibilidade, interpretações, mudanças e saídas. O sorteio registrado escolhe entre as alternativas admitidas. Uma mesma negativa pode levar uma pessoa a insistir, outra a se afastar e uma terceira a oferecer ajuda.

A rodada tem duas perguntas de produto.

1. **O comportamento é explicável pela experiência daquela pessoa?** O primeiro parecer, REL-01, cobre o motor inteiro e pode ser produzido com a coleta de IA suspensa.
2. **Que interpretações realmente precisam de uma consulta externa?** REL-02 compara regras exatas, estimativas probabilísticas e Gemini Decision 2. Cada família recebe uma recomendação própria. Sem evidência, a dispensa continua em estudo.

### Base que continua válida

- A rodada anterior integrou 22 das 23 tarefas obrigatórias. A rubrica humana e o teste cego de EVAL-03 continuam pendentes. PERF-01 depende de medição consistente. [Relatório de 17/12](<docs/evaluation/2026-12-17.md>) e [diário de construção](<docs/planning/build-log.md>).
- A [D-35](<docs/planning/decisions.md>) e [a configuração atual](<apps/server/src/config.ts>) já escolhem `google/gemini-decision-2` para o SOM. A tarefa nova é alinhar **todos os testes com inferência** a esse modelo e eliminar consultas dispensáveis. O banco histórico preserva a identidade dos modelos que produziram cada gravação.
- O [produto](<docs/product.md>), o [modelo de simulação](<docs/architecture/simulation-model.md>), os [atos](<docs/architecture/dialogue-acts.md>) e os [ADRs](<docs/architecture/adr/README.md>) continuam sendo os contratos. Uma proposta de regra nova precisa de especificação e decisão correspondente antes da ativação.
- Escopo excluído nesta rodada — jogador, interface, geração de falas, autoria de enredo por IA, simulação contínua fora das fatias, sistema de combate e mudança de infraestrutura por preferência técnica. O contato agressivo já previsto nos atos é uma possibilidade social.

### O que motivou a ordem

O caderno `AI-Fantasy-Decisoes-do-Motor.html` reúne 8 perguntas e 61 alternativas. A [versão em Markdown](<docs/planning/engine-simulation-choices.md>) e a [análise do projeto](<docs/project-review.md>) registram o contexto. A ordem abaixo é uma proposta editorial. Não foi fornecido um JSON de escolhas para atribuir prioridades pessoais ao maintainer. Cada alternativa continua rastreável no anexo A.

| Evidência histórica | Pergunta em aberto | Primeiro trabalho |
| --- | --- | --- |
| 2.288 relatos em 4.800 atos. Na ponte, 946 em 1.600. Houve 227 relatos que citavam outro relato nas três cenas. | O reconto informou alguém, corrigiu uma versão ou só repetiu conteúdo? | DIA-01 separa novidade de eco. |
| Em 258 de 981 relatos de fatos, a referência não entrou nas 12 lembranças selecionadas para o evento. | O fato existe na cópia do autor e só ficou fora do resumo? | MEM-01 verifica as duas camadas. |
| Cid fez 168 dos 1.600 atos na ponte e passou 5 de 40 execuções sem agir. | Ele percebeu o problema, teve oportunidade e perdeu a vez, ou preferiu o silêncio? | OBS-01 e GRP-01 medem cada etapa. |
| Iara saiu em 5 de 50 execuções de urgência e em 0 de 50 descansada até o passo 40. | O corpo alterou a conversa antes de provocar a saída? | COR-01 localiza o primeiro efeito. |
| Após 72 horas, 32 dos 50 pares diferiram no primeiro ato e todos até o sexto. | Quem procurou especificamente a pessoa ausente e por qual motivo? | VIN-01 e VIN-02 separam saudade, dívida e confiança. |

Esses números são anteriores ao novo plano. As janelas e sementes estão descritas na [revisão dos cenários](<docs/planning/engine-simulation-choices.md#de-onde-vieram-os-exemplos>). Frequência alta, divergência entre execuções e ausência de ação são motivos para investigar. Nenhuma delas, isoladamente, demonstra defeito ou melhora.

## 2. Cenários prioritários

Comece com **S01 e S07**. A primeira cena expõe o limite entre saber e supor. A segunda mostra se o motor sustenta uma conversa comum sem recorrer a um segredo ou a uma crise. Em seguida, compare S04 e S03 para estudar espaço de fala e mediação. Use S02, S05 e S06 para verificar persistência, corpo e espaço. S08 cobre a fronteira física.

Os números na coluna de origem indicam [roteiros existentes](<eval/README.md>). São referências para derivar elencos e condições. Os novos pares retiram qualquer ação humana prescrita. Cada controle adicional usa outro par e varia um único fator.

| Par | Situação e origem | Fator da comparação A/B | O que observar | Controle e limite | Responsáveis |
| --- | --- | --- | --- | --- | --- |
| **S01** | Segredo na cozinha · 07, 12 | Distância de Lina à conversa de Iara e Nilo, variando entre escuta parcial e direta. | Detalhes com fonte, pergunta de confirmação, movimento por privacidade e silêncio. | Mude o autor oculto com a mesma pista pública. Lina não ganha certeza. | MEM-01, MEM-02 |
| **S02** | Reencontro após 72 horas · 05, 06 | Tempo de convivência no intervalo com o mesmo passado e as mesmas posições iniciais no reencontro. | Quem procura quem, em qual ato, por qual motivo e com qual grau de exposição. | Compare também com terceiro presente. Uma primeira divergência não demonstra saudade. | VIN-01, VIN-02 |
| **S03** | Ofensa, intervenção e reparação · 02, 08, 13 | Disponibilidade de uma testemunha informada sobre a ofensa. | Se há intervenção, recuo, reação de cada lado, promessa e recuperação separada de afeto e confiança. | Preserve uma versão privada do ato. Quem não teve pista não pode alegar que o viu. | INT-01, MED-01, VIN-01 |
| **S04** | Cid diante da chefia · 13, 19 | Presença de uma oportunidade percebida para falar do risco que Cid conhece. | Oportunidades, elegibilidade, entrada na disputa, sucesso, interrupções e reação das testemunhas. | Uma execução sem fala pode ser coerente. Proíba uma cota fixa de participação. | GRP-01, DIA-01 |
| **S05** | Amizade sob pressão física · 17, 18 | Urgência inicial de Iara, preservando o caminho de saída. | Primeiro sinal de pressa, disposição para novo tópico, espera por resposta e passo da saída. | Em variante separada bloqueie o caminho. Exija validade física mesmo sob urgência crítica. | COR-01 |
| **S06** | Dois pares no mesmo espaço · 07, 12, 20 | Distância entre os pares com o mesmo tema e os mesmos interesses. | Audição, atenção, lembrança, troca de interlocutor e dispersão. | Ruído, abrigo e lealdade mudam em comparações separadas. Ninguém recebe o conteúdo integral por proximidade. | GRP-02, MEM-01 |
| **S07** | Conversa comum sem crise · 04, 15, 16 | Indício percebido pelo autor de que o destinatário já conhece a história. | Ecos por oportunidade, avisos úteis, assuntos concluídos, prazer em conversar e despedida. | Uma alteração de interpretação ainda pode justificar um reconto da mesma origem. | DIA-01 |
| **S08** | Da tensão ao contato ou recuo · Derivado de S03 | Distância de uma ou duas células ao potencial alvo, com a mesma tensão. | Admissibilidade de contato, escolha efetiva, mediação, recusa, retirada e efeitos no encontro seguinte. | Compare gesto amistoso e hostil em ensaio separado. Ausência de agressão é um resultado válido. | LIM-01, MED-01 |

### S01 em detalhe

Iara prometeu discrição. Nilo suspeita de uma mudança de planos. Lina está perto o suficiente para ouvir “desvio”, sem identificar quem propôs a mudança. Na segunda versão ela tem acesso direto. A posição é a única variável manipulada. O traço deve incluir os efeitos derivados em audição, visibilidade e distância social. Se vários deles mudarem, o par estima o efeito da posição. Um caso de fronteira com percepção controlada isola a regra de conhecimento.

- **Condição inicial** — registre o episódio, a perspectiva de cada um e o que pode ser inferido. Diferencie o observador de diagnóstico da memória particular do NPC.
- **Desfechos plausíveis** — pergunta de confirmação, silêncio, aproximação reservada, mudança de assunto ou reconto a alguém recém-chegado. A escolha pertence ao motor.
- **Violação objetiva** — Lina identifica o autor como fato presenciado sem acesso a esse detalhe, transmite uma informação privada que não recebeu ou muda sua conduta porque o diagnóstico foi ligado.
- **Caso espelho** — troque só o autor oculto. Com as mesmas evidências visíveis e o mesmo estado próprio até a primeira divergência observável, a avaliação de Lina deve permanecer igual.
- **Aceite do primeiro recorte** — reproduzir uma cadeia do episódio à decisão, distinguir lacuna de memória de omissão no resumo e identificar oportunidade, recusa ou causa indeterminada quando não houver fala. S07 serve de controle para detectar perda de conversas úteis.

## 3. Responsabilidade de cada componente

| Entrada | Quem resolve | Quando o Decision 2 participa |
| --- | --- | --- |
| Posição, distância, alcance, existência de cópia, autoria conhecida, prazo e fim da fatia | Regras exatas e testes determinísticos | Nunca. Uma referência simbólica verificável já decide a questão. |
| Vontade de agir, oportunidade, iniciativa, interpretação interna, mediação, confiança e saída | Hermeneutic Core com inteiros e sorteios registrados | Nunca durante a execução. A análise de divergências pode sugerir uma futura alteração versionada. |
| Sinal textual ambíguo em caso sintético ou registro de referência | Avaliador externo com a perspectiva disponível, gabarito independente e opção de abstenção | Apenas nas tarefas autorizadas de coleta ou auditoria. A saída é um rótulo de avaliação. |
| Rótulo com regra validada ou resposta idêntica já registrada para reutilização | Avaliador com política congelada ou leitura do registro original | Dispensado quando o critério for satisfeito. Repetições planejadas para medir instabilidade ignoram o reaproveitamento. |
| Sinceridade íntima, naturalidade global, percepção de pessoa e aceitação da experiência | Avaliação humana quando pertinente | Um rótulo auxiliar pode sinalizar um trecho para revisão. A rubrica continua humana. |
| Replay, verificação de hash, contratos, ouro histórico e CI | Infraestrutura de engenharia, sem rede de inferência | Nenhuma chamada real. As gravações mantêm a proveniência. |

**Fronteira do produto.** O SOM converte evidência para rótulos tipados. O modelo de texto do produto permanece fora deste protocolo. Se a ambiguidade não puder ser resolvida, o relatório marca abstenção. O motor pode continuar sem IA. A leitura do modelo nunca grava uma crença, escolhe o próximo ato ou libera contato físico.

## 4. DAG e estado das tarefas

Os artefatos disponíveis são o [contrato da simulação](<docs/engineering/social-simulation.md>), o [catálogo de pares](<eval/social/scenes/README.md>) e o [piloto tipado do Decision 2](<eval/social/decisions/README.md>). A preparação de exemplos pode avançar enquanto uma dependência aguarda integração. A implementação e os checks seguem as dependências registradas.

Cada seta vai de uma dependência para uma tarefa que a consome. Todas as dependências diretas precisam estar integradas antes da execução da tarefa correspondente. Os números são identificadores, sem obrigação de ordem global. O parecer do motor segue até REL-01 mesmo que DEC-03 esteja aguardando orçamento.

```mermaid
flowchart TD
  SIM01["SIM-01"]
  CEN01["CEN-01"]
  OBS01["OBS-01"]
  DEC01["DEC-01"]
  PAR01["PAR-01"]
  DEC02["DEC-02"]
  OBS02["OBS-02"]
  DEC03["DEC-03"]
  MAT01["MAT-01"]
  MAT02["MAT-02"]
  INT01["INT-01"]
  MEM01["MEM-01"]
  MEM02["MEM-02"]
  DIA01["DIA-01"]
  GRP01["GRP-01"]
  COR01["COR-01"]
  GRP02["GRP-02"]
  VIN01["VIN-01"]
  VIN02["VIN-02"]
  MED01["MED-01"]
  LIM01["LIM-01"]
  OBS03["OBS-03"]
  REL01["REL-01"]
  MAT03["MAT-03"]
  REL02["REL-02"]
  SIM01 --> CEN01
  SIM01 --> OBS01
  SIM01 --> DEC01
  CEN01 & OBS01 --> PAR01
  CEN01 & DEC01 --> DEC02
  PAR01 --> OBS02
  DEC02 & OBS02 --> DEC03
  OBS02 --> MAT01
  MAT01 & DEC03 --> MAT02
  MAT01 --> INT01
  OBS02 --> MEM01
  MEM01 --> MEM02
  INT01 & MEM01 --> DIA01
  OBS02 --> GRP01
  MAT01 --> COR01
  GRP01 & MEM01 & COR01 --> GRP02
  INT01 & MEM02 --> VIN01
  VIN01 & GRP01 --> VIN02
  DIA01 & GRP02 & VIN01 --> MED01
  MED01 --> LIM01
  LIM01 & VIN02 --> OBS03
  OBS03 --> REL01
  MAT02 & OBS03 --> MAT03
  REL01 & MAT03 --> REL02
  classDef research fill:#fdf0d9,stroke:#9b6325,color:#51320c
  classDef report fill:#e1f3e7,stroke:#2a7259,color:#143f2c
  class DEC03,MAT03 research
  class REL01,REL02 report
```

A tabela liga cada tarefa ao seu arquivo de prompt. O título leva ao prompt completo neste mesmo Markdown. As entregas marcadas **Com teto** incluem chamadas remotas sujeitas ao orçamento. As demais podem ser preparadas sem inferência.

| ID e arquivo | Entrega e prompt neste documento | Frente | Dependências diretas | Estado |
| --- | --- | --- | --- | --- |
| [SIM-01](<docs/planning/prompts/SIM-01.md>) | [Fixar o contrato da simulação social](#sim-01) | Base | — | ✅ contrato concluído no PR #60 |
| [CEN-01](<docs/planning/prompts/CEN-01.md>) | [Especificar os oito pares de cenários](#cen-01) | Base | SIM-01 | ✅ oito pares preparados no PR #62 |
| [OBS-01](<docs/planning/prompts/OBS-01.md>) | [Explicar atos, ausências e circulação de fatos](#obs-01) | Medição | SIM-01 | ✅ rastros passivos no PR #61 |
| [DEC-01](<docs/planning/prompts/DEC-01.md>) | [Unificar a avaliação remota em Decision 2](#dec-01) | Decisão | SIM-01 | ✅ perfil tipado no PR #63 |
| [PAR-01](<docs/planning/prompts/PAR-01.md>) | [Distribuir pares e consolidar resultados em ordem estável](#par-01) | Medição | CEN-01, OBS-01 | ✅ executor de pares no PR #64 |
| [DEC-02](<docs/planning/prompts/DEC-02.md>) | [Preparar perguntas tipadas e gabaritos independentes](#dec-02) | Decisão | CEN-01, DEC-01 | ✅ lotes sintéticos tipados preparados |
| [OBS-02](<docs/planning/prompts/OBS-02.md>) | [Congelar a referência antes de mudar o comportamento](#obs-02) | Medição | PAR-01 | ✅ [400 pares e replays](<docs/evaluation/2026-12-17-social-baseline.md>) no PR #66 |
| [DEC-03](<docs/planning/prompts/DEC-03.md>) | [Coletar respostas de referência com custo limitado](#dec-03) | Decisão | DEC-02, OBS-02 | ✅ [112 consultas válidas e auditadas](<docs/evaluation/2026-12-17-social-decisions.md>) · PR #68 |
| [MAT-01](<docs/planning/prompts/MAT-01.md>) | [Calcular alternativas sociais com regras inteiras](#mat-01) | Motor | OBS-02 | ✅ fórmula observacional no PR #69 |
| [MAT-02](<docs/planning/prompts/MAT-02.md>) | [Calibrar quando uma regra basta](#mat-02) | Decisão | MAT-01, DEC-03 | ✅ [política candidata sem promoção](<docs/evaluation/2026-12-17-social-routing.md>) · PR #72 |
| [INT-01](<docs/planning/prompts/INT-01.md>) | [Manter intenções e mudar de estratégia](#int-01) | Social | MAT-01 | ✅ [comparação de reparação](<docs/evaluation/2026-12-17-social-intentions.md>) · PR #71 |
| [MEM-01](<docs/planning/prompts/MEM-01.md>) | [Limitar o conhecimento ao que cada NPC percebeu](#mem-01) | Social | OBS-02 | ✅ [comparação de memória](<docs/evaluation/2026-12-17-social-memory.md>) · PR #70 |
| [MEM-02](<docs/planning/prompts/MEM-02.md>) | [Distinguir dúvida, engano, mentira e retratação](#mem-02) | Social | MEM-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-belief-revision.md>) |
| [DIA-01](<docs/planning/prompts/DIA-01.md>) | [Reduzir ecos sem perder avisos úteis](#dia-01) | Social | INT-01, MEM-01 | ✅ [comparação de ecos e diversidade](<docs/evaluation/2026-12-17-report-echoes.md>) · PR #74 |
| [GRP-01](<docs/planning/prompts/GRP-01.md>) | [Modelar a oportunidade de falar e o silêncio](#grp-01) | Social | OBS-02 | ✅ [comparação de turnos](<docs/evaluation/2026-12-17-speaking-opportunities.md>) · PR #73 |
| [COR-01](<docs/planning/prompts/COR-01.md>) | [Antecipar a urgência e localizar a emoção](#cor-01) | Social | MAT-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-social-urgency.md>) |
| [GRP-02](<docs/planning/prompts/GRP-02.md>) | [Separar conversas, atenção e privacidade](#grp-02) | Social | GRP-01, MEM-01, COR-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-nearby-conversations.md>) |
| [VIN-01](<docs/planning/prompts/VIN-01.md>) | [Separar reparação, perdão e confiança](#vin-01) | Social | INT-01, MEM-02 | ✅ [Avaliação](<docs/evaluation/2026-12-17-forgiveness-and-promises.md>) |
| [VIN-02](<docs/planning/prompts/VIN-02.md>) | [Avaliar saudade, reputação e mudança de personalidade](#vin-02) | Social | VIN-01, GRP-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-directed-reunions.md>) |
| [MED-01](<docs/planning/prompts/MED-01.md>) | [Mediar um conflito sem conhecer intenções privadas](#med-01) | Social | DIA-01, GRP-02, VIN-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-witness-mediation.md>) |
| [LIM-01](<docs/planning/prompts/LIM-01.md>) | [Observar o limite entre hostilidade e contato físico](#lim-01) | Social | MED-01 | ✅ [Avaliação](<docs/evaluation/2026-12-17-contact-boundaries.md>) |
| [OBS-03](<docs/planning/prompts/OBS-03.md>) | [Comparar versões e procurar regressões em cenas longas](#obs-03) | Síntese | LIM-01, VIN-02 | Concluída · [coortes, replay e perfil](<docs/evaluation/2026-12-17-composed-social-cohorts.md>) · [PR #82](<https://github.com/frederico-kluser/ai-fantasy/pull/82>) |
| [REL-01](<docs/planning/prompts/REL-01.md>) | [Emitir o parecer independente do motor](#rel-01) | Síntese | OBS-03 | Concluída · [parecer do motor](<docs/evaluation/2026-12-17-social-engine-evidence.md>) |
| [MAT-03](<docs/planning/prompts/MAT-03.md>) | [Verificar a dispensa de consultas em dados inéditos](#mat-03) | Decisão | MAT-02, OBS-03 | Concluída · [reserva avaliada, sem dispensa](<docs/evaluation/2026-12-17-held-out-routing.md>) · [PR #84](<https://github.com/frederico-kluser/ai-fantasy/pull/84>) |
| [REL-02](<docs/planning/prompts/REL-02.md>) | [Consolidar a política de uso do Decision 2](#rel-02) | Síntese | REL-01, MAT-03 | Concluída · [política, custo e reversão](<docs/evaluation/2026-12-17-social-decision-policy.md>) |

## 5. Paralelismo e amostragem

### Distribuição das tarefas

Use o limite de duas tarefas simultâneas da [D-30 e D-33](<docs/planning/decisions.md>) como ponto de partida. Cada tarefa usa sua própria worktree, branch e PR. A lista abaixo é um exemplo de ocupação de duas frentes. Cada vaga é liberada ao terminar, sem esperar por um lote inteiro de tarefas.

| Quando houver capacidade | Primeira frente | Segunda frente | O que precisa ficar isolado |
| --- | --- | --- | --- |
| Após SIM-01 | CEN-01 prepara os casos | OBS-01 define os rastros | Dados dos pares e eventos de diagnóstico |
| Com os casos e rastros disponíveis | PAR-01 organiza o executor | DEC-01 alinha os contratos de modelo | Arquivos de execução e transporte |
| Quando cada dependência estiver integrada | OBS-02 congela o comportamento | DEC-02 congela os gabaritos | A referência não vê as respostas do modelo |
| Com a referência em mãos | MAT-01, depois INT-01 e COR-01 | MEM-01, depois MEM-02 e GRP-01 | Pesos, memória, corpo e vez de agir |
| Nas próximas vagas livres | DIA-01 e GRP-02 | VIN-01 e VIN-02 | Quem editar o mesmo módulo integra por merge e revisa o efeito conjunto |
| Com as entradas de MED-01 prontas | MED-01, LIM-01, OBS-03 e REL-01 | DEC-03 e MAT-02 quando liberadas | Uma coleta externa nunca bloqueia o motor |
| Após a comparação integrada | REL-01 se ainda pendente | MAT-03, depois REL-02 com os dois pareceres | A reserva só é aberta com a política congelada |

Priorize o primeiro recorte de S01. Se não houver orçamento, aproveite as vagas para módulos do motor. A matriz de dependências da seção 4 é a regra de agendamento. As proteções de branch e o processo de revisão do repositório continuam valendo. Nenhum agente recebe mandato automático deste documento.

### Distribuição das execuções

- **Unidade independente** — um par com a mesma versão de regras, família, semente de cena, semente de elenco e repetição. Cada lado começa de seu próprio estado inicial. Dentro de cada lado, os passos e reencontros seguem em série. Não compartilhe objetos mutáveis, geradores, contadores, cache de cena ou arquivos de saída.
- **Fila do motor** — proponho começar com dois trabalhadores remotos para pares distintos. Use o mesmo manifesto com um trabalhador para conferir a equivalência. Aumente a concorrência apenas depois de medir vazão e memória. O perfil de latência roda isolado, com o mesmo equipamento e sem tráfego de IA.
- **Fila do Decision** — prepare conjuntos independentes por cenário em paralelo. Um coordenador controla o total reservado e o limite de requisições por vez. Comece com uma execução paga por vez, mantendo o bloqueio de gasto do Prompt Builder. Se o executor suportar limite compartilhado comprovado, permita no máximo duas requisições em voo na mesma coleta autorizada. Preserve os limites reais da conta e a ordem das repetições de um caso.
- **Chave de consolidação** — use revisão do motor e dos presets, protocolo, família, par, variante, elenco, semente, fatia, passo, observador, pergunta, versão da política e repetição conforme a camada. Mantenha a identidade da história separada da versão para parear versões diferentes. Uma repetição intencional recebe ID próprio. Uma retentativa conserva o mesmo ID.
- **Retomada** — conclua cada unidade em arquivo temporário exclusivo e publique por gravação atômica. Mantenha estados aguardando, em execução, válido, recusado, inconclusivo e falha. Mesma chave e conteúdo idêntico contam uma vez. Conteúdo divergente exige conciliação. Não reenvie à cegas uma tentativa com cobrança incerta.
- **Agregação** — ordene pela chave da unidade, nunca pelo relógio. Compare hashes e sorteios dentro de cada versão. Entre versões, localize a primeira alteração de candidato, peso, sorteio, interpretação ou estado. Depois de divergirem, trajetórias com a mesma semente podem consumir quantidades distintas de sorteios.

### Plano de amostra proposto

| Etapa futura | Amostra e propósito | Condição para avançar |
| --- | --- | --- |
| Ensaio de fronteira | Um caso admissível e outro inadmissível por regra. Exercita a fronteira diretamente, sem contar frequência espontânea. | Perspectiva, validade e explicação conferem. |
| Piloto simbólico | 8 famílias × 5 sementes × 2 variantes = 80 execuções por versão. Elenco 11, sementes de cena 1 a 5. | Sem erro de montagem, todos os pares identificáveis, replay íntegro. |
| Coorte principal | 8 × 50 sementes × 2 variantes = 800 execuções por versão. Elenco 11, sementes 1 a 50. O piloto é subconjunto. Comparar duas versões dá 1.600 execuções. | Uma linha por par e por condição, inclusive falha e fim antecipado. Não somar o piloto duas vezes. |
| Robustez | Variar elencos com semente de elenco 100 mais a semente da cena, em lote próprio. Isolar perfis e casos extremos. | Comparar efeitos por elenco e conservar as exceções reproduzíveis. |
| Resistência | Até 1.000 passos por fatia com 2, 4 e 8 presentes, se a conversa durar. Nunca forçar permanência. | Registrar quantas chegaram a cada janela, memória, bytes, média e p95 por passo. |
| Rótulos independentes | Novas histórias sintéticas por família e por classe para desenvolvimento, calibração e reserva. Consultas apenas para exemplos elegíveis. | Ensaios pequenos orientam investigação. A autorização de dispensa depende da seção 7. |

Use até 40 passos por fatia na coorte principal. Em S02 congele a primeira fatia de cada par, aplique o intervalo de 72 horas e observe até 12 passos do reencontro, destacando os seis primeiros. Uma execução pode conter duas fatias. `ALONE` e `SILENCE` são resultados do motor. O corte do ensaio é censura, com duração observada e motivo separado. Um participante que não agiu continua no denominador adequado.

**Separação de dados.** A unidade de divisão é a história inicial independente, agrupando A/B, sementes correlatas, versões, recontos e paráfrases. Dentro de cada família temática, proponho 60% das histórias para desenvolvimento, 20% para calibração e 20% para reserva. Agrupe antes de distribuir. Uma família temática com uma só história ainda não tem base para aprovação. Congele os IDs antes da coleta e conte histórias independentes, sem multiplicar a amostra pelos passos ou repetições.

## 6. Decision 2 e Prompt Builder

### Pesquisa de 17/12/2026

| Item verificado | Aplicação ao projeto |
| --- | --- |
| [Gemini Decision 2](<https://openrouter.ai/google/gemini-decision-2>) e [catálogo de decisões](<https://openrouter.ai/api/v1/models?output_modalities=decisions>) | Use o ID explícito `google/gemini-decision-2`. O catálogo consultado apontava `google/gemini-decision-2-20261215` como revisão canônica, contexto de 262.144 tokens e saída tipada `decisions`. Reconfirme a revisão antes de comparar. |
| [Rotas e preços do modelo](<https://openrouter.ai/api/v1/models/google/gemini-decision-2/endpoints>) | A consulta retornou `google-vertex/global` e `google-ai-studio`, US$ 0,10 por milhão de tokens de entrada e US$ 0 de saída. São dados de catálogo. Separe por provedor se ele variar e registre o custo informado em cada tentativa. |
| [Contrato da Decisions API](<https://openrouter.ai/docs/guides/features/decisions>) e [transição para v1](<https://openrouter.ai/blog/announcements/decisions-api-v1/>) | Envie `model`, `state` e um mapa `questions` por `POST /api/v1/decisions`. Toda questão tem `instructions`. O plano usa `choice`, `noul` e `score`. Confira as capacidades do endpoint antes do lote. A resposta pode não incluir distribuição completa. |
| [Adaptador do projeto](<packages/ai/src/openrouter/decisions.ts>) e [validação](<packages/ai/src/answers.ts>) | A rota v1 e a leitura tipada já existem. O adaptador do produto converte os índices 0 a 8 para a escala 2 a 10. O Prompt Builder avalia índices do contrato de avaliação. Uma conversão duplicada distorce a régua. |
| [Prompt Builder CLI](<https://www.npmjs.com/package/prompt-builder-cli>) consultado na instalação 0.2.1 | O catálogo de decisões reconheceu o ID e a revisão. A consulta de capacidades não indicou níveis de raciocínio. A instalação tem build anterior às fontes e sua rota derivada ainda usa `/alpha/decisions`. A variável `OPENROUTER_DECISIONS_URL` é respeitada nessa instalação. Verifique o executável real do executor antes da coleta. |

### O que muda em todos os testes

1. Inventariar os casos de SOM no servidor, em `packages/ai`, em `scripts/eval`, nos falsos e nas gravações. Colocar todos os casos ativos desta campanha que usam inferência sob o perfil único. A configuração de teste é por papel, com o identificador real centralizado. Remover referências ativas a outro modelo desse perfil. Nunca renomear dados antigos para aparentar uma coleta nova.
2. Manter os testes objetivos e os replays independentes de rede. Quando a resposta de SOM for necessária em CI remoto, usar um falso de contrato ou gravação autorizada, com origem identificada. A proibição atual de execução local abrange testes, smoke, benchmark, simulações e prévias do Prompt Builder.
3. Para ensaios com inferência, usar um executor remoto manual fora do CI de PR. O servidor de avaliação em `127.0.0.1` desse executor mantém a chave. A ponte de DEC-01 é uma entrega futura, com destino único, parâmetros validados, autenticação restrita ao processo e sem segredo do provedor na CLI consumidora. O anexo B especifica a chamada futura.
4. Desabilitar para esta campanha encenação, chat, juiz adicional, gerador de cenários, reescritor, troca de modelo e seleção automática. O padrão do modo de decisões encontrado na CLI é `liquid/d1.3-ultra`. A escolha explícita do maintainer substitui esse padrão. Use `decisions` em modo `eval`, com um único competidor. Os prompts de trabalho da seção 9 são instruções para desenvolvimento, separados das perguntas tipadas.
5. Conferir a revisão resolvida, a disponibilidade dos campos e a correspondência de chaves. Um erro, recusa, ausência de resposta, truncamento relevante ou valor impossível torna o item inválido ou inconclusivo. Uma `choice` sem probabilidades ainda pode informar a classe. Registre a falta de distribuição separadamente. Nunca invente confiança igual a 100%.

**Governança do custo.** Nenhum valor foi aprovado. O custo de catálogo estimado é `tokens_de_entrada × 0,10 / 1.000.000` em dólares para a tarifa consultada. Exemplo hipotético — 200 casos × 2 repetições × 1.500 tokens de entrada por pedido = 600.000 tokens, cerca de US$ 0,06 antes de diferenças de cobrança. Inclua as perguntas e o estado no cálculo. Três perguntas no mesmo pedido podem produzir três respostas com uma cobrança. Reduzir perguntas sem eliminar o pedido pode diminuir tokens sem reduzir o número de chamadas.

Use o intervalo alto do orçamento estimado na prévia, reserva global por tentativa e reconciliação com `usage.cost`. Consulte o teto ainda disponível antes de agendar mais trabalho. Separe custo por caso, tentativas, repetições, auditoria e chamadas sem cobrança informada. Custo ausente fica desconhecido. Pare no limite, em falha de autenticação, saldo insuficiente ou incompatibilidade de modelo. Em 429, siga `Retry-After`. Para 5xx, use espera crescente limitada e concilie a tentativa. Em erro de contrato, corrija o caso antes de tentar de novo. Nenhum erro muda o estado simulado.

## 7. Cálculo e dispensa de consultas

**Princípio.** A probabilidade de o avaliador classificar um gesto como hostil, a probabilidade de um NPC escolher o gesto e a probabilidade de outra pessoa interpretá-lo como hostil são grandezas diferentes. As duas últimas pertencem ao motor e dependem da perspectiva de cada pessoa. A primeira serve para avaliar a necessidade de classificação externa.

### 7.1 Do estado observável à escolha de um ato

1. **Filtrar os atos permitidos.** Verifique alvo presente, alcance, mobilidade, fatos disponíveis, obrigações, contexto e demais regras do ato. A validação de [TOUCH](<packages/engine/src/acts/validate.ts>) limita o alcance a uma célula. Nenhuma utilidade compensa um veto. Uma ação indevida socialmente pode ser fisicamente possível e trazer consequências.
2. **Medir evidências próprias.** Use pontos-base inteiros de 0 a 10.000. Um fator não observado precisa de tratamento explícito. Ausência de informação pode excluir a avaliação ou manter o valor de referência documentado. Nunca use a intenção privada de outra pessoa para preencher uma lacuna.
3. **Simular a pontuação alternativa sem aplicá-la.** Para a testemunha, proponho tensão percebida `T`, vínculo relevante `V`, oportunidade de falar `O`, segurança percebida `P` e autocontrole disponível `C`. Os pesos abaixo são hipóteses iniciais a confrontar com casos pareados. Onde o motor já considera um termo, isole a contribuição adicional antes de somá-la.

```text
M = truncar((3T + 2V + 2O + 2P + C) / 10)
T = 8000, V = 6000, O = 7000, P = 5000, C = 4000
M = (24000 + 12000 + 14000 + 10000 + 4000) / 10 = 6400
```

A nota de mediação de 6.400 pontos-base é uma medida de conveniência. Para estudar o efeito no comportamento, compare a referência com uma contribuição adicional limitada, por exemplo `ΔU = truncar((M − 5000) / 5)`, com faixa de −1.000 a +1.000. No exemplo, o candidato recebe +280 unidades de utilidade se tiver passado pelos filtros. Mantenha o efeito em observação até a especificação ser aprovada. Meça também o custo de uma intervenção anterior recusada e o risco de o terceiro dominar a conversa.

A [escolha atual](<packages/engine/src/decision/choice.ts>) ordena os candidatos, conserva até cinco e calcula `w = min(U − U_mínima + 1, 10000)`. Autocontrole efetivo a partir de 3.000 eleva o peso ao quadrado. Abaixo ou igual a −3.000 soma 2.000. Na faixa intermediária mantém o peso. A probabilidade analítica de cada finalista é `w / soma_dos_pesos`. O sorteio proporcional usa os pesos inteiros. Calcule a fração fora do estado somente para explicar a escolha.

**Exemplo de interpretação.** Para dois finalistas com utilidades 900 e 800 e autocontrole intermediário, os pesos são 101 e 1. A chance analítica do primeiro é 101/102. Se o autor nem ganhou a vez, essa conta não descreve a chance de ele agir na cena. Registre separadamente oportunidade, seleção do autor e disputa entre atos.

### 7.2 Usar as respostas do modelo para descobrir regras

| Etapa | Operação | Exemplo social |
| --- | --- | --- |
| Descoberta | Agrupar, por família e observador, rótulo declarado, probabilidades disponíveis, frequência de troca, evidência independente e erro da regra atual. | O modelo chama afastamento de hostilidade quando há ruído ou pressão corporal. |
| Caso espelho | Alterar apenas uma pista e depois apenas um detalhe oculto. Identificar qual informação explica a troca. | A fala “preciso sair” é a mesma. O observador tem ou não indicação de mal-estar. |
| Regra candidata | Testar primeiro uma regra exata. Para dúvidas restantes, usar poucas faixas observáveis e contagens com suavização. | “Não me toque” sustenta a anotação de limite expresso. Um recuo isolado pode ser ambíguo. |
| Calibração | Estimar contra gabaritos independentes. Analisar também as divergências em que o modelo errou com alta confiança. | O observador não pode atribuir mentira só porque houve hesitação. |
| Desafio | Congelar versão, faixas, limites e política. Usar uma única vez a reserva de histórias inéditas. | Trocar cozinha por cabine com sinais equivalentes e incluir uma classe rara de recusa. |
| Decisão | Dispensar consultas só nas famílias e intervalos sustentados. Conservar auditoria e modo de retorno. | Automatizar o limite explícito e manter casos mistos em revisão. |

Para uma pergunta binária, proponho `p_bp = piso(10000 × (k + 1) / (n + 2))`. Aqui `k` conta exemplos positivos segundo o gabarito entre `n` histórias independentes na mesma faixa. Se a pergunta for “a regra acertou?”, `k` conta acertos. Com 18 de 20, a estimativa é 8.636 pontos-base. É uma pista para investigação, com suporte pequeno. Para `K` classes, use `(n_classe + 1) / (n + K)` e distribua resíduos de arredondamento por maior resto e ordem fixa de classe. Se `n = 0`, encaminhe ou abstenha-se.

A probabilidade do Decision 2 auxilia na descoberta de casos difíceis. Construa a regra substituta usando somente variáveis disponíveis **antes** de uma eventual consulta. Se a regra depender da confiança da resposta atual, o custo da chamada já ocorreu. O relatório deve detectar e recusar essa falsa economia.

### 7.3 Política de encaminhamento

A política abaixo afeta exclusivamente a camada de avaliação de evidência. Um teste de decisão explicitamente designado para formar a referência continua usando o modelo, mesmo nos casos que a política candidata evitaria.

```text
Se o caso for um passo ou replay do motor, executar regras e sorteios registrados.
Se for medição de referência autorizada, usar o protocolo de coleta congelado.
Se a resposta já estiver registrada para esta identidade exata, reutilizar a gravação.
Se a propriedade for verificável por regra exata, calcular e registrar a evidência.
Se a família estiver aprovada e o caso estiver na faixa coberta, usar a tabela.
Se faltar evidência acessível até para um avaliador, marcar indeterminado.
Se houver ambiguidade classificável e autorização com saldo, consultar Decision 2.
Se houver recusa, falha, veto de orçamento ou evidência incompatível, abster-se.
Sempre guardar rota, versão, motivo, custo conhecido e incerteza.
```

Reutilize uma resposta apenas se estado projetado, versão da pergunta, revisão, provedor relevante, política e identificador da repetição coincidirem. Mantenha a gravação fora do hash da cena. Uma mudança na versão da projeção, revisão do modelo ou distribuição de casos exige nova avaliação da faixa afetada.

### 7.4 Critérios propostos para dispensar consultas

Os valores são um ponto de partida para congelar em SIM-01. Nenhum deles é um resultado obtido ou uma alteração já aprovada no motor.

- **Braços pareados** — A aplica o Decision 2 a todos os itens elegíveis para o estudo. B usa somente regras e tabelas, com abstenção explícita. C usa o encaminhamento seletivo. Utilize as mesmas entradas e a mesma referência gravada sempre que couber. A referência independente é definida antes da leitura de A.
- **Suporte** — proponho ao menos 100 histórias independentes na reserva de cada família candidata, com pelo menos 20 de cada classe necessária à decisão. Se uma classe relevante estiver ausente ou se os intervalos forem largos, mantenha a família inconclusiva. Casos de fronteira e variações da mesma história não completam essa cota.
- **Qualidade** — para rótulos categóricos, macro-F1 de C de pelo menos 0,90. Para cada métrica primária, compare C com A por história. Proponho limite inferior de 95% para a diferença de macro-F1 de pelo menos −0,02 e limite superior de 95% para a diferença de perda de Brier de no máximo +0,02. Em `score`, acompanhe erro absoluto e perda ordinal normalizada, com margem de +0,02 para a perda. Defina a métrica por tipo antes do primeiro lote.
- **Incerteza** — proponho 2.000 reamostragens pareadas por história independente, com semente registrada e os pares reunidos. Use percentis 2,5 e 97,5 no relatório. Conte recusas, inválidas e abstenções também no denominador total e publique a qualidade condicional à cobertura. Se faltarem distribuições, não fabrique uma perda probabilística favorável. Sem evidência suficiente a margem probabilística permanece sem aprovação.
- **Exceções críticas** — zero conhecimento indevido, zero atos inválidos, zero divergência de replay e zero dispensas erradas de limites pessoais explícitos no conjunto verificado. Casos delicados e classes inéditas seguem para auditoria. Ausência de erros na amostra não garante ausência futura.
- **Economia** — meta proposta de ao menos 50% de pedidos evitados entre consultas elegíveis e redução líquida positiva de custo incluindo auditoria. Compare curvas de qualidade versus cobertura. Se a referência tiver zero chamadas, registre a economia percentual como “não aplicável”.
- **Auditoria posterior** — reserve, como proposta, 10% das dispensas probabilísticas em amostra determinística estratificada e todas as exceções críticas para revisão. Use seleção externa ao RNG do motor. Se o limite de gasto não comportar a auditoria, suspenda a recomendação afetada. Uma violação crítica, mudança de versão ou piora acima da margem retorna a família ao caminho de consulta autorizada ou abstenção.

Para `noul`, Brier = `média((p − y)²)`. Para `choice`, adote a convenção da CLI de metade da soma dos erros quadráticos por classe. Menor perda é melhor. O campo `brierScore` do Prompt Builder é `100 × (1 − perda)`, no sentido oposto. Para `score`, use a perda das probabilidades acumuladas nas fronteiras da escala, normalizada pelo número de fronteiras. Separe falta de distribuição, classe errada e alteração entre repetições.

**Contabilidade ilustrativa.** Se a referência faria 200 pedidos, a política encaminharia 60 e a auditoria revisaria 14 dos 140 dispensados, seriam 74 pedidos projetados. A redução projetada seria 63%. Se os 200 pedidos da referência já foram pagos para medir o efeito, o custo efetivo desse estudo continua incluindo os 200. Só uma rodada posterior pode demonstrar a economia efetiva.

## 8. Aceite das entregas

| Entrega | Evidência mínima | Em caso de falha |
| --- | --- | --- |
| Referência OBS-02 | Oito pares definidos, controle de perspectiva, semente e versões completas. Mesma execução em série e distribuída gera os mesmos registros simbólicos. | Corrigir a montagem e recapturar a referência antes de calibrar. |
| Recorte de conhecimento | S01 e S07 distinguem segredo, fragmento, boato repetido, informação nova e reconto útil. Nenhum detalhe indevido. | Isolar a primeira atribuição de fato sem fonte. |
| Dinâmica social | S02 a S06 explicam intenção, oportunidade, reação dirigida e efeitos após a interrupção. S08 preserva fronteiras físicas e a possibilidade de recuo. | Reverter a parcela de regra cuja ablação restabelece a invariante. |
| REL-01 · motor | Zero violação crítica, relatório por cenário e perfil, replay íntegro, custo por passo isolado e exceções reproduzíveis. Atingir o fim da janela não é um encerramento social. | Emitir parecer com ressalvas ou reprovação por regra. Manter o comportamento anterior na área afetada. |
| REL-02 · consultas | Comparação cega dos três braços, avaliação por família, custo reconciliado, parecer sobre cada faixa e plano de reversão. | Manter consultas necessárias ou abstenção. Um resultado inconclusivo ou negativo é válido para o estudo. |

**Uma tarefa concluída** entrega os artefatos pedidos, evidencia os critérios, registra limitações e atualiza o estado no PR. Um experimento bem conduzido pode reprovar uma hipótese. Nos PRs futuros, preserve as regras de [desenvolvimento](<docs/engineering/development-rules.md>), [testes](<docs/engineering/testing-strategy.md>), [qualidade](<docs/engineering/code-quality.md>) e [avaliação](<docs/engineering/evaluation.md>). Na vigência da suspensão local, as verificações futuras autorizadas são remotas. Gates obrigatórios continuam pendentes até haver evidência efetiva.

**Como alterar este plano.** Mantenha o ID, a linha de dependências, o diagrama, a cópia integral na seção 9 e o arquivo próprio do prompt sincronizados. Se mudar uma regra do motor, especifique o efeito sobre versões, hash, gravações e migração. Preserve os ouros históricos e justifique cada diferença intencional. A conclusão de REL-01 ou REL-02 não resolve automaticamente a avaliação humana de EVAL-03.

## 9. Prompts completos

Cada bloco contém uma tarefa inteira para copiar. O arquivo individual tem o mesmo conteúdo. Os caminhos citados são relativos à raiz do AI Fantasy. As leituras que ainda serão produzidas por outras tarefas dependem de sua integração prévia. O estado de início, verificação e integração aparece na seção 4.

### SIM-01

**[Fixar o contrato da simulação social](<docs/planning/prompts/SIM-01.md>)** · Base · Ponto de partida

Defina o que conta como uma melhora antes de comparar versões. Use a diferença entre guardar um segredo por cautela e ficar sem oportunidade para separar uma decisão plausível de uma conclusão sem evidência.

<details>
<summary>Abrir o prompt completo de SIM-01 com escopo, testes e critérios de aceite</summary>

```markdown
# SIM-01 — Fixar o contrato da simulação social

Você é responsável por SIM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Base
- **Dependências diretas** — nenhuma
- **Branch** — `docs/social-simulation-contract`
- **Título do PR** — `docs(engine): define the autonomous social evaluation contract`

## Objetivo

Defina o que conta como uma melhora antes de comparar versões. Use a diferença entre guardar um segredo por cautela e ficar sem oportunidade para separar uma decisão plausível de uma conclusão sem evidência.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/product.md, docs/planning/decisions.md (D-09, D-27, D-32 e D-35), docs/architecture/simulation-model.md e docs/engineering/evaluation.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Especifique fatias inteiramente autônomas, estado inicial, passos observados, causas de parada e comparação de pares. Separe fatos verificáveis, hipóteses sociais com vários desfechos e rótulos externos. Fixe as famílias de cena, divisão dos dados, métricas primárias, limites e regra de inconclusão das seções 2 a 7 do ROADMAP. Concilie a referência histórica de modelo em docs/product.md com D-35 sem alterar a definição de produto.

Fica fora desta tarefa alterar regras, implementar o executor ou registrar uma aprovação do maintainer que ainda não ocorreu.

## Entregáveis

Proponha docs/engineering/social-simulation.md com ficha de caso, matriz de responsabilidades, contrato de versão e dois exemplos completos. Registre em ADR qualquer mudança estrutural após a decisão correspondente.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reveja um silêncio sem oportunidade e outro após recusa explícita.
- Reveja uma fatia interrompida em 40 passos com dois NPCs ainda presentes.
- Compare um empurrão possível entre vizinhos com uma proposta de combate contínuo.

## Critérios de aceite

- [ ] Cada exemplo informa quem conhece o quê, entradas variáveis, invariantes e conclusões proibidas.
- [ ] O limite experimental fica separado de ALONE e SILENCE. A simulação não espera entrada de jogador.
- [ ] A especificação estabelece zero chamadas dentro de step e replay, distingue gasto desconhecido de zero e mantém a avaliação humana histórica pendente.

## Cuidados

Critérios explícitos limitam ajustes oportunistas. Uma hipótese sem dados suficientes termina inconclusiva.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### CEN-01

**[Especificar os oito pares de cenários](<docs/planning/prompts/CEN-01.md>)** · Base · Depende de SIM-01

Converta as sete cenas do HTML e o limite de conflito físico em casos reproduzíveis por NPCs. Comece por S01, em que o segredo pode permanecer guardado.

<details>
<summary>Abrir o prompt completo de CEN-01 com escopo, testes e critérios de aceite</summary>

```markdown
# CEN-01 — Especificar os oito pares de cenários

Você é responsável por CEN-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Base
- **Dependências diretas** — SIM-01
- **Branch** — `test/social-scene-pairs`
- **Título do PR** — `test(eval): define paired autonomous social scenarios`
- **Alternativas do caderno** — Q01-A, Q01-B, Q01-C, Q01-D, Q01-E, Q01-F, Q01-G

## Objetivo

Converta as sete cenas do HTML e o limite de conflito físico em casos reproduzíveis por NPCs. Comece por S01, em que o segredo pode permanecer guardado.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e eval/README.md, eval/scenes/, scripts/eval/scenes.ts, docs/planning/engine-simulation-choices.md e docs/architecture/presets.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Crie uma descrição de cada par S01–S08 com origem, elenco, rede de vínculos inicial, posição, assunto, informação por observador, fator A/B e sinal observável. Adapte apenas condições válidas dos roteiros existentes. Desligue o controle humano nos derivados e descarte falas prescritas. Separe exemplos de fronteira com pré-condições fixas das simulações espontâneas.

Fica fora desta tarefa mudar a política de decisão para fazer as cenas acontecerem ou sobrescrever o ouro existente.

## Entregáveis

Entregue definições novas em eval/social/scenes/, índice dos pares, identificador de família e tabela de quais dados mudam. Preserve os 20 arquivos de origem e seus ouros.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a versão de S01 em que Lina ouve um fragmento com a de acesso direto.
- Compare 72 horas juntos e separados em S02 com o mesmo passado.
- Faça S04 sem oportunidade e S08 além do alcance. Inclua um controle de S07 sem tensão.

## Critérios de aceite

- [ ] Há oito pares A/B. Um diff de entradas de cada par isola uma causa declarada, com efeitos derivados identificados.
- [ ] Nenhuma abertura exige ação humana, fala gerada ou resultado predeterminado. Casos de fronteira estão identificados separadamente.
- [ ] Todas as variantes e paráfrases da mesma família ficam numa única partição. IDs, sementes e limites bastam para reconstruir o par.

## Cuidados

Um episódio raro pode não surgir no lote. Use o caso de fronteira para verificar a regra e o espontâneo para estimar frequência.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### OBS-01

**[Explicar atos, ausências e circulação de fatos](<docs/planning/prompts/OBS-01.md>)** · Medição · Depende de SIM-01

Reconstrua por que um NPC agiu ou ficou de fora sem mudar a simulação. Explique a decisão de Cid antes de ajustar sua iniciativa.

<details>
<summary>Abrir o prompt completo de OBS-01 com escopo, testes e critérios de aceite</summary>

```markdown
# OBS-01 — Explicar atos, ausências e circulação de fatos

Você é responsável por OBS-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — SIM-01
- **Branch** — `feat/social-decision-traces`
- **Título do PR** — `feat(engine): expose passive traces of social decisions`
- **Alternativas do caderno** — Q08-A, Q08-B, Q08-C, Q08-E

## Objetivo

Reconstrua por que um NPC agiu ou ficou de fora sem mudar a simulação. Explique a decisão de Cid antes de ajustar sua iniciativa.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/choice.ts, turns/actor.ts, turns/urge.ts, acts/perspectives.ts, scene/events.ts e session/hash.ts em packages/engine/src/. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Exponha, sob demanda, elegibilidade, vontades, candidatos descartados por regra, até cinco finalistas, termos de utilidade, pesos, sorteio já consumido e ação escolhida. Distinga quem não podia agir, quem perdeu a vez e um silêncio sustentado por regra explícita. Vincule perspectivas, cópias de fatos e deltas dirigidos ao evento de origem. Marque como desconhecida qualquer causa ausente no motor.

Fica fora desta tarefa adicionar I/O ao motor, sortear novamente ou inferir intenção a partir da mera ausência de fala.

## Entregáveis

Defina o registro de diagnóstico versionado, sua projeção externa e dois exemplos, um de Cid e outro do segredo. A persistência fica no executor, fora do estado canônico.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a mesma execução com diagnóstico ligado e desligado.
- Reconstrua um empate de utilidades e uma perda de vez sem consumir números adicionais.
- Rastreie a transmissão de um fato direto e um trecho ouvido à distância.

## Critérios de aceite

- [ ] Os dois modos conservam todos os hashes, eventos canônicos, sorteios e a sua ordem.
- [ ] Os pesos e o índice registrado permitem reconstituir o vencedor. Cada ausência tem evidência ou causa desconhecida.
- [ ] A visão de um observador exclui estados privados alheios. O diagnóstico integral fica separado da entrada enviada a um modelo.

## Cuidados

O registro completo cresce com os participantes. Mantenha uma opção resumida e detalhe sob demanda.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### DEC-01

**[Unificar a avaliação remota em Decision 2](<docs/planning/prompts/DEC-01.md>)** · Decisão · Depende de SIM-01

Garanta que todo teste da nova rodada que precise de inferência use exclusivamente o SOM solicitado. Faça o inventário dos modelos e rotas antes de alterar a configuração. D-35 já fixou o padrão do servidor.

<details>
<summary>Abrir o prompt completo de DEC-01 com escopo, testes e critérios de aceite</summary>

```markdown
# DEC-01 — Unificar a avaliação remota em Decision 2

Você é responsável por DEC-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — SIM-01
- **Branch** — `feat/decision-evaluation-profile`
- **Título do PR** — `feat(eval): pin typed evaluations to the configured decision model`

## Objetivo

Garanta que todo teste da nova rodada que precise de inferência use exclusivamente o SOM solicitado. Faça o inventário dos modelos e rotas antes de alterar a configuração. D-35 já fixou o padrão do servidor.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e apps/server/src/config.ts, apps/server/src/ai.ts, packages/ai/src/openrouter/decisions.ts, packages/ai/src/answers.ts, scripts/eval/live.ts e docs/architecture/ai-integration.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Classifique usos ativos, falsos sintéticos, gravações históricas e fluxos fora do escopo. Aponte todos os casos ativos de decisão para uma configuração única. Preserve os originais com sua proveniência e separe os testes históricos. Especifique uma entrada de avaliação restrita ao processo do servidor em loopback para o Prompt Builder, com destino fixo, esquema fechado e perfil independente da encenação. Faça a correspondência entre ID solicitado, revisão resolvida e política de revisões permitidas. Atenção ao executável do Prompt Builder identificado pelo where.sh. Confira se ele respeita OPENROUTER_DECISIONS_URL e se a rota de saída é a v1. Uma configuração implícita pode apontar para alpha.

Fica fora desta tarefa trocar o modelo de texto do produto, converter testes aritméticos em consultas de rede ou usar IA real no CI.

## Entregáveis

Entregue inventário por caminho, perfil de avaliação, contrato de transporte e plano de transição de fixtures. Documente o encaminhamento para a rota v1 e o bloqueio de chamadas a chat.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Rejeite um substituto, um alias móvel, uma revisão inesperada e uma tentativa de usar chat.
- Exercite chaves de pergunta remapeadas, recusa parcial, ausência de probabilities e resposta com erro em HTTP 200.
- Confira a fronteira entre uma resposta de score já indexada no fio e a escala 2–10 do adaptador do produto.

## Critérios de aceite

- [ ] Todo caso de teste com inferência ativa usa google/gemini-decision-2 pelo servidor e POST /api/v1/decisions. Nenhum modelo auxiliar é acionado.
- [ ] Modelo, revisão, provedor disponível, versão da pergunta, uso e erro ficam rastreáveis. Falhas não alteram cenas ou hashes.
- [ ] Nenhuma chave real alcança o navegador, o motor, arquivos de teste ou os relatórios. Gravações antigas continuam atribuídas ao modelo correto.

## Cuidados

A restrição a um modelo reduz a cobertura durante indisponibilidade. Encerre a célula sem resultado válido e preserve a execução simbólica.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### PAR-01

**[Distribuir pares e consolidar resultados em ordem estável](<docs/planning/prompts/PAR-01.md>)** · Medição · Depende de CEN-01, OBS-01

Distribua os pares por trabalhadores independentes. A ordem em que terminam precisa ser irrelevante para o resultado.

<details>
<summary>Abrir o prompt completo de PAR-01 com escopo, testes e critérios de aceite</summary>

```markdown
# PAR-01 — Distribuir pares e consolidar resultados em ordem estável

Você é responsável por PAR-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — CEN-01, OBS-01
- **Branch** — `feat/parallel-social-evaluations`
- **Título do PR** — `feat(eval): schedule isolated simulation pairs deterministically`

## Objetivo

Distribua os pares por trabalhadores independentes. A ordem em que terminam precisa ser irrelevante para o resultado.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e scripts/eval/run.ts, scripts/eval/archive.ts, scripts/eval/transcript.ts, packages/engine/src/session/log.ts e packages/engine/src/session/replay.ts. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Construa um manifesto ordenado com chaves de caso, versão, variante, semente e repetição. Mantenha A/B na mesma unidade de trabalho, encontros de uma campanha em série, geradores independentes e uma pasta por unidade. Execute os pares independentes em paralelo, com limite configurável. Consolide por chave estável e use gravação atômica com retomada e detecção de duplicatas. A fila paga é separada. Comece com dois trabalhadores para os pares independentes. Preserve a fila restrita de inferência e isole a medição do tempo por passo.

Fica fora desta tarefa paralelizar passos da mesma conversa, misturar campanhas ou criar um job pago no CI.

## Entregáveis

Entregue plano de distribuição, executor remoto da simulação simbólica, índice de artefatos e relatório de progresso por par. Registre o procedimento de retomada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare o mesmo manifesto com 1 e 2 trabalhadores e ordem de término invertida.
- Interrompa depois de A, retome B e preserve A, distinguindo erro de ausência de saída.
- Entregue duas respostas para a mesma chave com conteúdos conflitantes e omita um par.

## Critérios de aceite

- [ ] Os resultados simbólicos, contagens, hashes e causas de parada são idênticos entre escalas. Tempos e IDs operacionais ficam separados.
- [ ] Cada par aparece uma vez no resultado ou figura como incompleto. Duplicata divergente impede a consolidação.
- [ ] Nenhum trabalhador compartilha RNG, salva na pasta de outro ou faz chamadas pagas. O limite simultâneo é respeitado.

## Cuidados

Mais paralelismo melhora vazão e pode distorcer tempos por passo. Reserve a medição de latência para execução isolada.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### DEC-02

**[Preparar perguntas tipadas e gabaritos independentes](<docs/planning/prompts/DEC-02.md>)** · Decisão · Depende de CEN-01, DEC-01

Transforme a interpretação de sinais ambíguos em classificação auditável. O avaliador recebe apenas indícios acessíveis ao observador, jamais a solução da cena.

<details>
<summary>Abrir o prompt completo de DEC-02 com escopo, testes e critérios de aceite</summary>

```markdown
# DEC-02 — Preparar perguntas tipadas e gabaritos independentes

Você é responsável por DEC-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — CEN-01, DEC-01
- **Branch** — `test/social-decision-cases`
- **Título do PR** — `test(eval): specify observer-bound social judgment cases`

## Objetivo

Transforme a interpretação de sinais ambíguos em classificação auditável. O avaliador recebe apenas indícios acessíveis ao observador, jamais a solução da cena.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/engineering/social-simulation.md, packages/ai/src/prompts/questions.ts, packages/ai/src/answers.ts, seção 6 e anexo B do ROADMAP, guia decisions da CLI do Prompt Builder. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Parta de decisions example em modo eval. Crie fichas sintéticas por família, critérios fechados, classes raras e opção de evidência insuficiente. Use os textos integrais do anexo B e compare com os exemplos difíceis. Separe os gabaritos das entradas. Faça duas leituras independentes e registre divergências antes de qualquer chamada. Separe treino, calibração e reserva por famílias de história. Use o tipo choice para a atitude, noul para um limite expresso e score somente para a intensidade observada. Mantenha a escala externa documentada e separada do estado do motor.

Fica fora desta tarefa pedir ao modelo que se dê notas, gerar dados por outro modelo, enviar segredos ou iniciar uma execução paga.

## Entregáveis

Entregue em eval/social/decisions/ o esquema jev-config@1, catálogo de perguntas, casos com expected, registro de versão e divisão congelada. Distinga exemplos pedagógicos do banco de avaliação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque a culpa real mantendo idênticas as pistas públicas de um boato.
- Compare o mesmo silêncio com e sem pergunta percebida. Inclua uma recusa de contato e uma aproximação amistosa.
- Revise se paráfrases e os dois lados A/B ficaram na mesma partição e se o gabarito está ausente de state.

## Critérios de aceite

- [ ] A configuração informa somente models.decision com google/gemini-decision-2 e usa mode eval. Cada pergunta possui instructions, classe ou régua e exemplos-limite.
- [ ] A projeção pública é idêntica quando só o fato oculto muda. Os rótulos independentes são anteriores às respostas do modelo.
- [ ] A tabela de classes e partições inclui totais, desacordos e casos sem consenso. Um conjunto pequeno é identificado como piloto.

## Cuidados

Rótulos humanos custam revisão. Um consenso artificial contaminaria tanto o cálculo quanto a avaliação final.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### OBS-02

**[Congelar a referência antes de mudar o comportamento](<docs/planning/prompts/OBS-02.md>)** · Medição · Depende de PAR-01

Estabeleça a referência para todos os módulos sociais. Comece pelo segredo e uma dupla sem conflito. Meça também quanto o motor já resolve com informação simbólica.

<details>
<summary>Abrir o prompt completo de OBS-02 com escopo, testes e critérios de aceite</summary>

```markdown
# OBS-02 — Congelar a referência antes de mudar o comportamento

Você é responsável por OBS-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — PAR-01
- **Branch** — `test/social-reference-cohort`
- **Título do PR** — `test(eval): record the autonomous social baseline`
- **Alternativas do caderno** — Q08-D, Q08-F

## Objetivo

Estabeleça a referência para todos os módulos sociais. Comece pelo segredo e uma dupla sem conflito. Meça também quanto o motor já resolve com informação simbólica.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/project-review.md §§4, 7 e 11, docs/planning/engine-simulation-choices.md, docs/evaluation/2026-12-17.md e manifesto de PAR-01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Planeje e, na rodada remota autorizada, produza os oito pares com a agenda da seção 5. Mantenha a referência anterior ao primeiro ajuste de comportamento. Para cada execução registre versão, sementes, duração, oportunidades, primeira diferença, observador e efeito dirigido. Separe o que foi medido na revisão antiga do que só será medido neste protocolo.

Fica fora desta tarefa ajustar utilidades, filtrar sementes até obter um desfecho ou aprovar a rubrica humana.

## Entregáveis

Produza um relatório de referência em docs/evaluation/ com a revisão e o resumo por família. Guarde os manifestos completos, hashes e exceções reproduzíveis nos artefatos da rodada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reproduza um par de S01 com a mesma perspectiva e um de S04 sem fala de Cid.
- Distinga omissão na seleção de 12 lembranças de ausência na memória interna.
- Compare S02 por seis atos e S05 até 40 passos, registrando censura quando necessário.

## Critérios de aceite

- [ ] As oito famílias têm denominadores, ausências, referência congelada e relatório de primeira divergência. Casos de fronteira não entram na taxa espontânea.
- [ ] Uma réplica idêntica preserva todos os hashes por passo. As métricas de referência usam zero chamadas a modelo.
- [ ] Para cada diferença em relação a 618de4c há causa documentada ou limitação explícita de comparabilidade. Nenhuma medida antiga é reapresentada como resultado novo.

## Cuidados

Mudar a base depois de ver os resultados compromete a comparação. Versões incompatíveis exigem uma nova referência identificada.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### DEC-03

**[Coletar respostas de referência com custo limitado](<docs/planning/prompts/DEC-03.md>)** · Decisão · Depende de DEC-02, OBS-02

Obtenha um conjunto auditável de respostas do Decision 2, com repetições para medir variação, sem interferir nas cenas. Trata-se de uma etapa remota condicionada à liberação de gasto.

<details>
<summary>Abrir o prompt completo de DEC-03 com escopo, testes e critérios de aceite</summary>

```markdown
# DEC-03 — Coletar respostas de referência com custo limitado

Você é responsável por DEC-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — DEC-02, OBS-02
- **Branch** — `test/remote-decision-reference`
- **Título do PR** — `test(eval): capture budgeted decision reference responses`

## Objetivo

Obtenha um conjunto auditável de respostas do Decision 2, com repetições para medir variação, sem interferir nas cenas. Trata-se de uma etapa remota condicionada à liberação de gasto.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e anexo B do ROADMAP, configuração de DEC-02, manifesto de PAR-01, packages/ai/src/record.ts, apps/server/src/config.ts e guia decisions do Prompt Builder. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Verifique o perfil, a rota v1, a revisão, a projeção e a partição. Use exclusivamente o executor remoto autorizado e o servidor de avaliação em loopback. Faça prévia com o mesmo orçamento e parâmetros, depois um piloto em desenvolvimento. Colete desenvolvimento e calibração em lotes separados. Armazene pedidos, probabilidades disponíveis, resultados, recusa, duração, custo e repetição. Mantenha a reserva final fechada até MAT-03.

Fica fora desta tarefa efetuar chamadas sem autorização e teto, acionar escalada automática, gravar chaves ou enviar rótulos esperados.

## Entregáveis

Entregue o relatório do Prompt Builder, contabilidade por tentativa, índice de respostas e resumo anonimizado de divergências e instabilidade. Sem autorização, entregue somente o plano e marque coleta pendente.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Repita o mesmo estado com IDs distintos de repetição e meça a troca de classe.
- Considere uma recusa, distribuição ausente e resposta parcialmente válida.
- Simule no desenho de controle uma cobrança ambígua, um 429 e esgotamento do orçamento durante um lote.

## Critérios de aceite

- [ ] A única origem de inferência é o modelo prescrito. Cada tentativa se liga a uma chave, custo ou custo desconhecido, pergunta e revisão.
- [ ] O contador de orçamento é compartilhado. A reserva não foi consultada e uma interrupção não gera cobrança duplicada automática.
- [ ] O relatório diferencia classificações válidas, recusas, instabilidade e faltas por família. O replay da simulação continua idêntico.

## Cuidados

Respostas repetidas ajudam a detectar instabilidade e custam mais. Para uma cobrança incerta, pause o lote e concilie antes de repetir.

Esta etapa prevê coleta em executor remoto controlado. Exija autorização de gasto e teto, prévia com os mesmos parâmetros e somente o SOM por OpenRouter via servidor. Se a coleta estiver suspensa, deixe os resultados em aberto. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MAT-01

**[Calcular alternativas sociais com regras inteiras](<docs/planning/prompts/MAT-01.md>)** · Motor · Depende de OBS-02

Crie uma base de cálculo para mediação, retomada e recuo, preservando o papel das regras de admissibilidade e da escolha ponderada existente.

<details>
<summary>Abrir o prompt completo de MAT-01 com escopo, testes e critérios de aceite</summary>

```markdown
# MAT-01 — Calcular alternativas sociais com regras inteiras

Você é responsável por MAT-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Motor
- **Dependências diretas** — OBS-02
- **Branch** — `feat/social-evidence-scores`
- **Título do PR** — `feat(engine): score social alternatives with bounded evidence`

## Objetivo

Crie uma base de cálculo para mediação, retomada e recuo, preservando o papel das regras de admissibilidade e da escolha ponderada existente.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/choice.ts, decision/utility.ts, domain/bp.ts, rng/drawer.ts e acts/validate.ts em packages/engine/src/, seção 7 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Especifique cada variável, perspectiva, faixa, sinal, arredondamento, saturação e ordem de empate. Aplique regras físicas e de conhecimento antes da utilidade. Implemente componentes puros de comparação inicialmente observacionais, sem novo sorteio. Compare a utilidade atual com a proposta numérica da seção 7, detectando dupla contagem de laços, risco e autocontrole. Para mediar, use como proposta inicial o quociente inteiro de (3T + 2V + 2O + 2P + C) por 10. T é tensão observada, V vínculo pertinente, O oportunidade, P segurança percebida e C capacidade de se controlar. Cada termo vai de 0 a 10000. Com 8000, 6000, 7000, 5000 e 4000, a nota é 6400.

Fica fora desta tarefa transformar probabilidade do classificador em sorteio de um NPC ou substituir automaticamente o top 5.

## Entregáveis

Entregue funções tipadas puras, tabela de fatores com exemplo calculado à mão, decomposição por candidato e versão da proposta na especificação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Verifique o exemplo da seção 7, extremos 0 e 10000, empate e diferença negativa.
- Aumente a oportunidade de mediar mantendo os demais fatores fixos. Repita sem acesso ao conflito.
- Compare a trilha antes e depois do cálculo observacional e quando nenhum candidato é admissível.

## Critérios de aceite

- [ ] Os termos são inteiros e explicam exatamente a nota. O exemplo calculado confere e os extremos permanecem na faixa.
- [ ] Uma opção inválida permanece fora da disputa, ainda que a nota seja alta. Empates conservam ordem estável.
- [ ] O modo observacional consome zero sorteios adicionais, mantém os hashes e não importa adaptador, relógio ou arquivos de modelo.

## Cuidados

Notas interpretáveis facilitam auditoria. Uma soma ingênua pode amplificar o mesmo motivo duas vezes e apagar diferenças entre perfis.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MAT-02

**[Calibrar quando uma regra basta](<docs/planning/prompts/MAT-02.md>)** · Decisão · Depende de MAT-01, DEC-03

Aprenda em quais tipos de interpretação uma regra transparente tem qualidade suficiente para dispensar o Decision 2. Separe esse problema da probabilidade de ocorrência de um ato.

<details>
<summary>Abrir o prompt completo de MAT-02 com escopo, testes e critérios de aceite</summary>

```markdown
# MAT-02 — Calibrar quando uma regra basta

Você é responsável por MAT-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — MAT-01, DEC-03
- **Branch** — `feat/social-decision-routing`
- **Título do PR** — `feat(eval): calibrate selective social classification`

## Objetivo

Aprenda em quais tipos de interpretação uma regra transparente tem qualidade suficiente para dispensar o Decision 2. Separe esse problema da probabilidade de ocorrência de um ato.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e seções 6 e 7 do ROADMAP, dados de DEC-03, gabaritos de DEC-02, métricas de OBS-02 e packages/ai/src/answers.ts. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Compare uma regra exata, uma tabela por faixas de evidência e o Decision 2 nos mesmos casos. Em desenvolvimento, use desacordos e probabilidades disponíveis para propor variáveis. Ajuste as frequências contra rótulos independentes, calibre os limiares apenas na calibração e mantenha o teste final fechado. Derive uma política por família com saída exata, matemática, consulta ou abstenção. Analise o custo dos dois tipos de erro. Na primeira proposta, suavize frequências com (acertos + 1) / (observações + 2). O exemplo 18/20 dá 19/22, ou 8636 pontos-base com truncamento, e continua insuficiente para aprovar sozinho.

Fica fora desta tarefa treinar pesos de LLM, usar decisões futuras na entrada, promover automaticamente ou executar o classificador dentro de step.

## Entregáveis

Produza tabela de coeficientes e limites inteiros versionada, relatório de erros por família, curva cobertura versus risco e ficha de decisão com opção de reversão.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare 18 acertos em 20 com uma classe rara que só tem dois exemplos.
- Examine um rótulo do modelo de alta confiança que discorda dos avaliadores.
- Remova probabilities, introduza evidência fora das faixas conhecidas e varie um detalhe oculto.

## Critérios de aceite

- [ ] Cada estimativa identifica o grupo de origem, tamanho efetivo, versão e regra de arredondamento. Nenhum rótulo do Decision é tomado como verdade independente.
- [ ] A política reproduz o exemplo da seção 7. Casos insuficientes e classes sensíveis permanecem encaminhados ou em abstenção.
- [ ] A reserva está intacta. A projeção de economia informa cobertura, chamadas, tokens, recusas, risco e custos de auditoria sem alegar economia realizada.

## Cuidados

Alta concordância com o modelo pode reproduzir seus erros. Uma família com dados escassos fica sem promoção.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### INT-01

**[Manter intenções e mudar de estratégia](<docs/planning/prompts/INT-01.md>)** · Social · Depende de MAT-01

Permita que um pedido de desculpas sobreviva à entrada de uma terceira pessoa. O interesse pode competir com vergonha e receio de rejeição. Um silêncio passageiro e uma negativa definitiva precisam produzir oportunidades distintas.

<details>
<summary>Abrir o prompt completo de INT-01 com escopo, testes e critérios de aceite</summary>

```markdown
# INT-01 — Manter intenções e mudar de estratégia

Você é responsável por INT-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MAT-01
- **Branch** — `feat/short-social-intentions`
- **Título do PR** — `feat(engine): carry short social intentions across turns`
- **Alternativas do caderno** — Q02-A, Q02-B, Q02-C, Q02-D, Q02-E, Q02-F, Q02-G

## Objetivo

Permita que um pedido de desculpas sobreviva à entrada de uma terceira pessoa. O interesse pode competir com vergonha e receio de rejeição. Um silêncio passageiro e uma negativa definitiva precisam produzir oportunidades distintas.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/build.ts, decision/biases.ts, acts/obligations.ts e scene/state.ts em packages/engine/src/, Q02 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Defina objetivo, alvo, motivo, contexto de privacidade, evidência de reação, prazo e encerramentos. Dê peso à retomada somente quando o NPC puder agir. Compare insistir, adiar, esclarecer e desistir. Modele autocontrole como limite recuperável e preferências de perfil como influência limitada. Registre a transição e a estratégia sem ler o futuro.

Fica fora desta tarefa criar roteiros de fala, garantir uma reconciliação ou tratar a intenção como obrigação do destinatário.

## Entregáveis

Entregue ciclo de vida da intenção, condições de fim, alteração de utilidade e compatibilidade de estado, hash e replay. Documente campos novos antes da implementação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Interrompa Iara com a chegada de Nilo e depois libere a conversa privada.
- Compare uma resposta definitiva com um adiamento e com a ausência de oportunidade até o prazo.
- Aplique provocações sucessivas com e sem pausa. Compare dois perfis nos mesmos termos.

## Critérios de aceite

- [ ] Uma intenção possui origem e prazo finito. Resolução, recusa definitiva ou expiração encerram a retomada automática.
- [ ] O motivo da estratégia se reconstrói a partir das pistas do autor. Mudanças privadas de outro NPC isoladamente não alteram a previsão.
- [ ] As obrigações de resposta continuam com a regra vigente. O histórico da intenção é reproduzível e não força repetição.

## Cuidados

Persistência dá continuidade e pode virar insistência. Registre quantas oportunidades ainda eram válidas a cada retorno.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MEM-01

**[Limitar o conhecimento ao que cada NPC percebeu](<docs/planning/prompts/MEM-01.md>)** · Social · Depende de OBS-02

Represente separadamente o que Lina ouviu, quem ela reconheceu e o que só pode supor. Conserve a origem quando um episódio volta por outro caminho.

<details>
<summary>Abrir o prompt completo de MEM-01 com escopo, testes e critérios de aceite</summary>

```markdown
# MEM-01 — Limitar o conhecimento ao que cada NPC percebeu

Você é responsável por MEM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — OBS-02
- **Branch** — `feat/partial-fact-perspectives`
- **Título do PR** — `feat(engine): track partial knowledge and report provenance`
- **Alternativas do caderno** — Q04-A, Q04-C, Q04-H

## Objetivo

Represente separadamente o que Lina ouviu, quem ela reconheceu e o que só pode supor. Conserve a origem quando um episódio volta por outro caminho.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e acts/perspectives.ts, memory/copy.ts, memory/record.ts e scene/events.ts em packages/engine/src/, Q04 e S01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Distinga campos conhecidos, desconhecidos e inferidos para cada cópia local. Propague apenas detalhes disponíveis ao transmissor e perceptíveis pelo ouvinte. Separe a raiz técnica de um boato dos elos que o NPC conhece. Limite ou compacte cadeias sem criar fontes independentes. Priorize, entre as 12 lembranças do evento, a referência discutida quando o autor tiver uma cópia pertinente.

Fica fora desta tarefa conceder acesso ao estado global, confundir omissão no evento com esquecimento ou reescrever versões anteriores.

## Entregáveis

Entregue esquema de perspectiva com regra de propagação e limites, seleção de lembranças e relatório de omissões e deslocamentos. Atualize o contrato de versão se houver novo estado.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Altere o autor oculto de uma acusação sem mudar o trecho ouvido por Lina.
- Reconte A para B, de B para C e de C de volta para A. Compare com duas testemunhas independentes.
- Use um fato conhecido fora das 12 primeiras posições e outro desconhecido pelo autor.

## Critérios de aceite

- [ ] Nenhuma cópia ganha um detalhe oculto sem evidência. DIRECT, FRAGMENT, SEEN e TOLD têm tratamento documentado.
- [ ] A cadeia circular preserva uma única origem técnica e não revela elos privados ao ouvinte.
- [ ] O limite de 12 é preservado. A cópia conhecida em discussão é recuperável e sua ausência no estado não é preenchida pela visão global.

## Cuidados

Registrar detalhes custa memória. Quantifique a retenção por pessoa e quais lembranças saem da seleção.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MEM-02

**[Distinguir dúvida, engano, mentira e retratação](<docs/planning/prompts/MEM-02.md>)** · Social · Depende de MEM-01

Permita que uma pessoa sustente versões incompatíveis até obter evidência suficiente. A mesma notícia falsa pode vir de erro sincero ou distorção deliberada.

<details>
<summary>Abrir o prompt completo de MEM-02 com escopo, testes e critérios de aceite</summary>

```markdown
# MEM-02 — Distinguir dúvida, engano, mentira e retratação

Você é responsável por MEM-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MEM-01
- **Branch** — `feat/social-belief-revision`
- **Título do PR** — `feat(engine): revise conflicting beliefs by source and evidence`
- **Alternativas do caderno** — Q04-B, Q04-D, Q04-E, Q04-F, Q04-G

## Objetivo

Permita que uma pessoa sustente versões incompatíveis até obter evidência suficiente. A mesma notícia falsa pode vir de erro sincero ou distorção deliberada.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e acts/lies.ts, acts/appraisal.ts, memory/fact.ts, memory/record.ts e continuity/gap.ts em packages/engine/src/, S01 e S06. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Separe crença privada, versão comunicada e impressão do ouvinte. Pese independência da fonte, credibilidade por assunto e recência com inteiros limitados. Preveja revisão, retratação dirigida e esquecimento de detalhe antes da impressão emocional. Defina limite para versões concorrentes e desempate estável. Use uma nova evidência para reabrir uma controvérsia encerrada.

Fica fora desta tarefa introduzir um detector infalível de mentiras ou alterar toda a rede de crenças ao corrigir uma pessoa.

## Entregáveis

Entregue política de revisão e descarte, trilha por versão e efeito observado de uma correção que alcança apenas parte do grupo.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque a intenção privada do informante mantendo o testemunho perceptível idêntico.
- Inverta a ordem de duas versões e acrescente uma fonte independente.
- Envie uma retratação só a Lina. Compare a memória dela e a de Nilo após o intervalo.

## Critérios de aceite

- [ ] Nenhum observador detecta uma mentira por acesso à intenção oculta ou por um sinal isolado.
- [ ] A contribuição de rumores com a mesma origem é limitada. Toda alteração de confiança aponta para uma evidência disponível e assunto pertinente.
- [ ] A correção alcança somente destinatários informados. A memória respeita limites, conserva rastreabilidade e não recria detalhes esquecidos.

## Cuidados

Hipóteses demais aumentam o custo e a chance de discussões circulares. Faça os limites aparecerem no diagnóstico.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### DIA-01

**[Reduzir ecos sem perder avisos úteis](<docs/planning/prompts/DIA-01.md>)** · Social · Depende de INT-01, MEM-01

Faça o motor distinguir repetir uma notícia para quem chegou agora, cobrar uma resposta importante e reproduzir a mesma versão sem efeito.

<details>
<summary>Abrir o prompt completo de DIA-01 com escopo, testes e critérios de aceite</summary>

```markdown
# DIA-01 — Reduzir ecos sem perder avisos úteis

Você é responsável por DIA-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — INT-01, MEM-01
- **Branch** — `feat/audience-topic-progress`
- **Título do PR** — `feat(engine): weigh topic progress for each listener`
- **Alternativas do caderno** — Q03-A, Q03-B, Q03-C, Q03-D, Q03-E, Q03-F, Q03-G

## Objetivo

Faça o motor distinguir repetir uma notícia para quem chegou agora, cobrar uma resposta importante e reproduzir a mesma versão sem efeito.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/topics.ts, decision/facts.ts, decision/utility.ts e decision/choice.ts em packages/engine/src/, S04 e S07. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Construa um indicador de novidade por ouvinte com base no que o autor viu o outro ouvir ou reconhecer. Considere raiz do relato, informação nova, discordância, correção, urgência e pendência. Compare variantes de agrupamento de candidatos e o custo de encerrar um tema cedo. Preserve a penalidade de repetição vigente como referência e faça comparações de um fator por vez.

Fica fora desta tarefa impor cotas de atos, forçar mudança de assunto ou chamar um modelo para medir igualdade de IDs.

## Entregáveis

Entregue política de pontuação, vida de um assunto, contagem de ecos e avisos úteis, e tabela de diversidade dos cinco finalistas. Documente quais definições permitem contar um relato como eco.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque o destinatário por quem acabou de chegar e depois por quem confirmou entendimento.
- Compare uma cadeia de TELL sem novidade com uma correção da causa e uma interpretação diferente.
- Interrompa um tema antes e depois da resposta. Repita uma cobrança com urgência crescente.

## Critérios de aceite

- [ ] A mudança de peso decorre de pistas do autor. Um fato conhecido pelo ouvinte sem sinal público não entrega esse conhecimento ao autor.
- [ ] Um eco idêntico perde prioridade no caso controlado. Reconto a recém-chegado, correção e cobrança justificada continuam elegíveis.
- [ ] O relatório separa taxa de ecos, avisos úteis, tópicos resolvidos reabertos e diversidade. O sorteio permanece reproduzível.

## Cuidados

Punir todos os relatos reduziria uma métrica às custas da transmissão útil. Preserve o controle de novidade e o denominador elegível.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### GRP-01

**[Modelar a oportunidade de falar e o silêncio](<docs/planning/prompts/GRP-01.md>)** · Social · Depende de OBS-02

Investigue quando Cid decide falar diante de uma autoridade. Separe inibição, atenção, incerteza, interrupção, falta de vez e recusa.

<details>
<summary>Abrir o prompt completo de GRP-01 com escopo, testes e critérios de aceite</summary>

```markdown
# GRP-01 — Modelar a oportunidade de falar e o silêncio

Você é responsável por GRP-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — OBS-02
- **Branch** — `feat/group-speaking-opportunities`
- **Título do PR** — `feat(engine): account for social opportunities to speak`
- **Alternativas do caderno** — Q05-A, Q05-B, Q05-C, Q05-F

## Objetivo

Investigue quando Cid decide falar diante de uma autoridade. Separe inibição, atenção, incerteza, interrupção, falta de vez e recusa.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e turns/actor.ts, turns/urge.ts, turns/end.ts, acts/obligations.ts e context/presence.ts em packages/engine/src/, S04. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Calcule o efeito de uma pergunta aberta, pausa, familiaridade do tema, risco percebido e hierarquia conhecida. Diferencie a vontade de falar da seleção do turno. Dê às testemunhas interpretações próprias de uma interrupção. Registre escuta, hesitação ou recusa apenas quando houver um sinal ou estado correspondente.

Fica fora desta tarefa distribuir turnos por cota, premiar todo silêncio ou confundir um NPC calado com o encerramento da cena.

## Entregáveis

Entregue regras de oportunidade, decomposição do turno, distribuição da iniciativa por perfil e exemplos de consequências públicas e privadas.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare Cid em dupla, diante da superior e em uma reunião sobre seu assunto de domínio.
- Interrompa para avisar sobre risco observável por uma testemunha e desconhecido por outra.
- Examine a obrigação em torno de 12 ticks e o encerramento em 59 e 60 ticks de silêncio real.

## Critérios de aceite

- [ ] Os contadores distinguem presente, elegível, candidato, escolhido e ação realizada. Um participante sem atos continua no denominador adequado.
- [ ] Oportunidade e risco influem nos fatores declarados sem garantir igualdade de falas. Uma informação inacessível não muda o julgamento da testemunha.
- [ ] O prazo vigente de obrigação e as condições ALONE e SILENCE permanecem válidos, inclusive quando um único participante se cala.

## Cuidados

Dar espaço à timidez torna o comportamento mais plausível. Uma regra que premia apenas a quantidade de falas mascara a personalidade.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### COR-01

**[Antecipar a urgência e localizar a emoção](<docs/planning/prompts/COR-01.md>)** · Social · Depende de MAT-01

Observe o que muda antes que Iara saia. A vontade de receber uma resposta compete com o desconforto até o limite físico já definido.

<details>
<summary>Abrir o prompt completo de COR-01 com escopo, testes e critérios de aceite</summary>

```markdown
# COR-01 — Antecipar a urgência e localizar a emoção

Você é responsável por COR-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MAT-01
- **Branch** — `feat/body-and-emotion-pressure`
- **Título do PR** — `feat(engine): stage physical urgency and directed emotions`
- **Alternativas do caderno** — Q06-A, Q06-B, Q06-C, Q06-D, Q06-H

## Objetivo

Observe o que muda antes que Iara saia. A vontade de receber uma resposta compete com o desconforto até o limite físico já definido.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e character/body.ts, character/emotions.ts, character/drive-tick.ts, signals/emission.ts e turns/departures.ts em packages/engine/src/, S05. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Introduza faixas de urgência para priorizar fechamento e reduzir novos assuntos, preservando o alívio crítico. Vincule a reação ao episódio e à pessoa relevante. Separe recuperação de susto, vergonha e ressentimento. Modele o esforço de disfarce e seus sinais como evidência falível. Faça ablações entre fisiologia, emoção dirigida e sinais.

Fica fora desta tarefa substituir o sistema fisiológico, adicionar dano corporal ou tornar urgência uma despedida obrigatória.

## Entregáveis

Documente faixas, duração, alvos, recuperação e o caminho de saída. Entregue um traço da primeira decisão afetada e dos casos sem saída observada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Varie somente o estado de Iara no par 17/18. Depois varie o valor social da resposta aguardada.
- Compare rota livre e rota bloqueada no limite crítico.
- Alterne ofensor, pessoa de apoio e pessoa alheia. Repita com o mesmo sinal de nervosismo em alguém sincero.

## Critérios de aceite

- [ ] Há uma medida anterior à saída, como redução do peso de um assunto novo. Uma execução sem partida no limite continua registrada.
- [ ] A necessidade crítica tem prioridade quando existe caminho. Um bloqueio não causa teletransporte ou ato inválido.
- [ ] Toda mudança de emoção tem causa, direção e recuperação limitadas. Um sinal involuntário isolado não prova intenção.

## Cuidados

Pressa antecipada demais empobrece a conversa. Compare duração e respostas interrompidas além da taxa de saída.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### GRP-02

**[Separar conversas, atenção e privacidade](<docs/planning/prompts/GRP-02.md>)** · Social · Depende de GRP-01, MEM-01, COR-01

Permita que dois pares compartilhem a cena, ouçam trechos diferentes e voltem a se misturar quando uma pista chamar a atenção.

<details>
<summary>Abrir o prompt completo de GRP-02 com escopo, testes e critérios de aceite</summary>

```markdown
# GRP-02 — Separar conversas, atenção e privacidade

Você é responsável por GRP-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — GRP-01, MEM-01, COR-01
- **Branch** — `feat/selective-group-attention`
- **Título do PR** — `feat(engine): separate attention across nearby conversations`
- **Alternativas do caderno** — Q05-E, Q05-G, Q05-H, Q06-E, Q06-F, Q06-G

## Objetivo

Permita que dois pares compartilhem a cena, ouçam trechos diferentes e voltem a se misturar quando uma pista chamar a atenção.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e space/hearing.ts, space/sight.ts, space/movement.ts, acts/perspectives.ts, context/threat.ts e turns/departures.ts em packages/engine/src/, S06. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Separe alcance físico, atenção e retenção. Compare distância, ruído, abrigo e presença de alguém querido ou temido em pares distintos. Para assuntos reservados, pese esperar, deslocar-se ou desistir com limite de tentativas. Preserve a ordem canônica de turnos e permita dispersão gradual. Registre o que provocou uma troca de interlocutor.

Fica fora desta tarefa criar threads concorrentes dentro do estado da cena, inventar clima não suportado sem especificação ou simular um mundo contínuo.

## Entregáveis

Entregue filtros de percepção por pessoa, regras de privacidade e dispersão, custos de movimento e exemplo de cruzamento entre dois assuntos.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Posicione dois pares perto e longe com conteúdo idêntico. Deixe uma pessoa distraída ao alcance.
- Compare chuva, ruído e abrigo em controles separados, com apoio próximo ou distante.
- Remova a posição reservada disponível. Introduza uma pergunta antes e depois de uma despedida.

## Critérios de aceite

- [ ] Estar perto não concede conhecimento integral. Cada mudança de conversa é explicável por pistas disponíveis.
- [ ] A procura por privacidade tem limite e saída alternativa. Um participante ausente deixa de receber informações novas.
- [ ] Mesmo com dois assuntos simultâneos há uma ordem estável de eventos por passo. O replay conserva escolhas, destinos e perspectiva.

## Cuidados

Mais observadores aumentam comparações por turno. Meça o custo por observador e evite percorrer repetidamente o histórico inteiro.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### VIN-01

**[Separar reparação, perdão e confiança](<docs/planning/prompts/VIN-01.md>)** · Social · Depende de INT-01, MEM-02

Faça uma reconciliação permitir proximidade sem restaurar automaticamente a confiança para um segredo. Diferencie promessa aceita, oferta vaga e cobrança já encerrada.

<details>
<summary>Abrir o prompt completo de VIN-01 com escopo, testes e critérios de aceite</summary>

```markdown
# VIN-01 — Separar reparação, perdão e confiança

Você é responsável por VIN-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — INT-01, MEM-02
- **Branch** — `feat/repair-and-commitments`
- **Título do PR** — `feat(engine): distinguish forgiveness from trust and obligations`
- **Alternativas do caderno** — Q07-A, Q07-B

## Objetivo

Faça uma reconciliação permitir proximidade sem restaurar automaticamente a confiança para um segredo. Diferencie promessa aceita, oferta vaga e cobrança já encerrada.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e character/bonds.ts, acts/appraisal-effects.ts, continuity/end.ts, continuity/gap.ts e continuity/schema.ts em packages/engine/src/, S02 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Registre compromisso com partes, objeto, aceite, origem, validade e condições de quitação. Separe o alívio de uma mágoa da recuperação de confiança. Transporte apenas informações legítimas entre fatias e mantenha pendências sociais distintas das obrigações breves. Documente o que muda pelo intervalo sem inventar atos fora da cena.

Fica fora desta tarefa simular ações durante a lacuna, impor perdão ou fundir compromisso persistente com prazo de resposta.

## Entregáveis

Entregue esquema de compromisso, deltas dirigidos, encerramentos possíveis, regra de continuidade e duas fichas de reencontro comparáveis.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare pedido de desculpas aceito, recusado e acompanhado de reparação posterior.
- Compare uma promessa aceita com uma sugestão vaga e com uma promessa já cumprida.
- Reabra após 72 horas e examine carinho, escolha de confidente e lembranças de cada lado.

## Critérios de aceite

- [ ] Um perdão pode elevar a disposição para conversar sem recuperar a confiança anterior. Cada efeito tem motivo identificável.
- [ ] Somente quem conhece o compromisso pode cobrá-lo. Cumprimento ou cancelamento impede uma segunda quitação.
- [ ] A continuidade preserva os vínculos dirigidos e o replay entre fatias. O intervalo não produz acontecimentos fictícios.

## Cuidados

Guardar mais pendências fortalece a continuidade e pode saturar a memória. Defina descarte e tratamento de versões anteriores.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### VIN-02

**[Avaliar saudade, reputação e mudança de personalidade](<docs/planning/prompts/VIN-02.md>)** · Social · Depende de VIN-01, GRP-01

Verifique se a ausência muda especificamente a procura por uma pessoa. Estude como testemunhos, lealdades divididas e estratégias aprendidas alteram o reencontro.

<details>
<summary>Abrir o prompt completo de VIN-02 com escopo, testes e critérios de aceite</summary>

```markdown
# VIN-02 — Avaliar saudade, reputação e mudança de personalidade

Você é responsável por VIN-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — VIN-01, GRP-01
- **Branch** — `feat/directed-social-history`
- **Título do PR** — `feat(engine): learn from directed relationships across reunions`
- **Alternativas do caderno** — Q07-C, Q07-D, Q07-E, Q07-F, Q07-G, Q07-H

## Objetivo

Verifique se a ausência muda especificamente a procura por uma pessoa. Estude como testemunhos, lealdades divididas e estratégias aprendidas alteram o reencontro.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e continuity/gap.ts, personality/tendencies.ts, personality/crystallization.ts, generation/history.ts e generation/validate.ts em packages/engine/src/, S02. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Crie pares com perfis iguais e histórias compatíveis de ajuda, ruptura ou dívida. Atribua reputação somente a observadores e destinatários de relatos. Modele preferência por estratégia por vínculo, recuperação após experiência contrária e diferença entre tendência e traço consolidado. Meça uma mudança por vez antes de combinar os fatores.

Fica fora desta tarefa propagar reputação global, cristalizar personalidade por um ato ou confundir correlação com causa.

## Entregáveis

Entregue indicadores dirigidos de procura e confiança, controles de histórico inicial, exemplo de lealdade conflitante e relatório de estabilização de traços.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare três dias juntos e separados, com uma terceira pessoa no reencontro.
- Alterne testemunha, ausente informado e ausente sem acesso a uma quebra de confiança.
- Compare recusas repetidas com experiências corretivas. Distribua o mesmo padrão por uma ou várias fatias.

## Critérios de aceite

- [ ] A análise distingue primeira divergência de evidência específica de saudade e aponta alvo, iniciativa e motivo.
- [ ] Um ausente sem informação não recebe a reputação do fato. A atualização dirigida pode diferir entre os dois lados.
- [ ] Um episódio isolado não consolida um traço. Aprendizado com uma pessoa não é generalizado sem a evidência e o limiar especificados.

## Cuidados

Vínculos fortes podem monopolizar a iniciativa. Registre também o efeito sobre relações secundárias e perfis com pouca história.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MED-01

**[Mediar um conflito sem conhecer intenções privadas](<docs/planning/prompts/MED-01.md>)** · Social · Depende de DIA-01, GRP-02, VIN-01

Permita que uma terceira pessoa intervenha, ofereça apoio, mantenha distância ou espere quando percebe tensão. O efeito da intervenção depende da leitura de cada participante.

<details>
<summary>Abrir o prompt completo de MED-01 com escopo, testes e critérios de aceite</summary>

```markdown
# MED-01 — Mediar um conflito sem conhecer intenções privadas

Você é responsável por MED-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — DIA-01, GRP-02, VIN-01
- **Branch** — `feat/spontaneous-social-mediation`
- **Título do PR** — `feat(engine): weigh witness mediation and de-escalation`
- **Alternativas do caderno** — Q05-D

## Objetivo

Permita que uma terceira pessoa intervenha, ofereça apoio, mantenha distância ou espere quando percebe tensão. O efeito da intervenção depende da leitura de cada participante.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/candidates.ts, decision/utility.ts, acts/resolve.ts, turns/urge.ts e signals/interpret.ts em packages/engine/src/, seção 7 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Calcule a oportunidade e o valor de mediar com os sinais percebidos, vínculos dirigidos, risco pessoal e custo de interromper. Compare a proposta numérica da seção 7 com os atos já disponíveis. Use a melhor forma existente de expressar a intervenção. Aplique custo ou intervalo após tentativas ineficazes e avalie reação, retratação, recusa e saída sem presumir sucesso. Use a nota de oportunidade definida em MAT-01 e compare o efeito com e sem esse termo. Conte os seis atos seguintes, anotando separadamente encerramento antes da janela e a reação de cada participante.

Fica fora desta tarefa adicionar um árbitro onisciente, enviar a conversa ao modelo em cada turno ou garantir que toda mediação reduza a tensão.

## Entregáveis

Entregue tabela de correspondência entre estratégias e atos existentes, pontuação explicável, janela pós-intervenção e indicador de domínio indevido de terceiros.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a testemunha que ouviu o conflito com a que só viu o final ou nada percebeu.
- Troque apenas o vínculo da mediadora com um dos lados. Compare neutralidade e defesa parcial.
- Aplique uma mediação recusada e verifique se novas tentativas ficam limitadas. Inclua caso em que se afastar é plausível.

## Critérios de aceite

- [ ] Sem pista válida não existe mediação motivada por conhecimento oculto. Cada parcela da nota é rastreável.
- [ ] A testemunha pode perder a disputa. Os dois envolvidos mantêm autonomia e podem interpretar o gesto de maneiras opostas.
- [ ] O relatório compara evolução da tensão, recaída, recusa, espaço dos envolvidos e saída em uma janela declarada. Não se mede sucesso apenas pelo silêncio.

## Cuidados

Intervenção demais rouba protagonismo de quem está em conflito. Acompanhe tentativas por terceiro e oportunidades que restaram à dupla.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### LIM-01

**[Observar o limite entre hostilidade e contato físico](<docs/planning/prompts/LIM-01.md>)** · Social · Depende de MED-01

Verifique quando a hostilidade pode culminar em contato físico e quais consequências sociais aparecem. Preserve alternativas de defesa verbal, interrupção, recuo, saída e reconciliação.

<details>
<summary>Abrir o prompt completo de LIM-01 com escopo, testes e critérios de aceite</summary>

```markdown
# LIM-01 — Observar o limite entre hostilidade e contato físico

Você é responsável por LIM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MED-01
- **Branch** — `test/social-contact-boundaries`
- **Título do PR** — `test(engine): cover contact limits and de-escalation`

## Objetivo

Verifique quando a hostilidade pode culminar em contato físico e quais consequências sociais aparecem. Preserve alternativas de defesa verbal, interrupção, recuo, saída e reconciliação.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/architecture/dialogue-acts.md §2, packages/engine/src/acts/validate.ts, packages/engine/src/decision/candidates.ts, packages/engine/src/presets/acts.ts e S08. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Use TOUCH com AGGRESSIVE como contato já definido. Confira o papel do alcance e da presença no gerador e no validador. Compare aproximação amistosa e hostil com a mesma distância. Analise oportunidade de mediação antes do contato e consequências depois, inclusive quando o terceiro chega tarde. Registre separadamente elegibilidade, sorteio e contato observado.

Fica fora desta tarefa criar combate, dano, armas, pontos de vida, perseguição ou uma meta mínima de agressões.

## Entregáveis

Entregue cenários de fronteira e observação espontânea, relatório de interpretações por testemunha e trajetória do vínculo após o episódio. Registre lacunas como propostas separadas.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare alvo presente a uma célula, alvo a duas células e alvo ausente.
- Compare contato amistoso, confronto verbal e contato agressivo com a mesma proximidade.
- Alterne testemunha informada e testemunha sem acesso. Observe recuo, perda de confiança e reencontro.

## Critérios de aceite

- [ ] Há zero contatos inválidos. Um candidato inadmissível permanece excluído mesmo com tensão alta.
- [ ] A proximidade por si só não implica agressão. A ausência de empurrão numa série espontânea não reprova a cena.
- [ ] O evento tem autor, alvo, alcance e sinais verificáveis. Cada efeito posterior é atribuído a uma percepção disponível e é reproduzível.

## Cuidados

Um caso controlado verifica a fronteira física. Somente a amostra espontânea permite estimar a frequência social do contato.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### OBS-03

**[Comparar versões e procurar regressões em cenas longas](<docs/planning/prompts/OBS-03.md>)** · Síntese · Depende de LIM-01, VIN-02

Descubra se a melhora se mantém nos oito pares, qual mudança a explica e onde faltam dados. Inclua cenas longas e casos raros que uma média esconderia.

<details>
<summary>Abrir o prompt completo de OBS-03 com escopo, testes e critérios de aceite</summary>

```markdown
# OBS-03 — Comparar versões e procurar regressões em cenas longas

Você é responsável por OBS-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — LIM-01, VIN-02
- **Branch** — `test/social-regression-cohorts`
- **Título do PR** — `test(eval): compare long social runs and isolated changes`
- **Alternativas do caderno** — Q08-G, Q08-H

## Objetivo

Descubra se a melhora se mantém nos oito pares, qual mudança a explica e onde faltam dados. Inclua cenas longas e casos raros que uma média esconderia.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/project-review.md §§4 e 8, docs/engineering/testing-strategy.md, packages/engine/src/session/replay.ts, resultados de OBS-02 e PAR-01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Reconstrua a referência e a candidata em executores remotos isolados. Compare versões por fator e faça ablação das regras novas. Registre a primeira divergência com entradas idênticas até o ponto comparável. Execute o lote amplo em paralelo e o perfil de tempo em série. Separe duração, memória, bytes no registro e custo por passo. Inspecione caudas e retenha exemplos reproduzíveis. Registre ainda o tamanho da sessão e o crescimento do diagnóstico separado. O limite histórico para reavaliar PERF-01 é de 16 ms na média com oito presentes.

Fica fora desta tarefa misturar tempo de rede com o passo do motor, atribuir causalidade a toda a sequência ou regravar o ouro para mascarar falhas.

## Entregáveis

Produza matriz por família e por fator, pacote mínimo de cada exceção, curva de duração e parecer sobre o limite de desempenho anterior. Registre a versão de ouro pertinente sem substituição automática.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare os oito pares nos dois motores, repetindo os controles sem mudanças.
- Estenda fatias elegíveis com 2, 4 e 8 NPCs. Observe crescimento nos primeiros e últimos passos.
- Reproduza isoladamente uma anomalia de memória ou silêncio e alterne o número de trabalhadores.

## Critérios de aceite

- [ ] Todos os casos têm versão, denominador, efeito pareado, incerteza e primeiro desvio ou igualdade explícita. O replay de cada versão tem zero divergências.
- [ ] O ensaio de tempo separa média, p95 e custo do diagnóstico. A decisão sobre PERF-01 usa a média com oito NPCs conforme o contrato anterior.
- [ ] Saída precoce, corte do observador, falha técnica e falta de dados têm categorias próprias. Uma regressão crítica impede recomendação global.

## Cuidados

Uma conversa longa é cara de armazenar. Conserve manifestos e trechos mínimos suficientes para reproduzir o problema.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### REL-01

**[Emitir o parecer independente do motor](<docs/planning/prompts/REL-01.md>)** · Síntese · Depende de OBS-03

Entregue um parecer útil mesmo se o lote pago estiver suspenso. Explique em linguagem de produto o que passou a ser possível e o que continua sem demonstração.

<details>
<summary>Abrir o prompt completo de REL-01 com escopo, testes e critérios de aceite</summary>

```markdown
# REL-01 — Emitir o parecer independente do motor

Você é responsável por REL-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — OBS-03
- **Branch** — `docs/social-engine-evidence`
- **Título do PR** — `docs(eval): report social simulation evidence by scenario`

## Objetivo

Entregue um parecer útil mesmo se o lote pago estiver suspenso. Explique em linguagem de produto o que passou a ser possível e o que continua sem demonstração.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e relatórios de OBS-02 e OBS-03, docs/engineering/evaluation.md, docs/evaluation/2026-12-17.md e seção 8 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Selecione para cada cenário um episódio representativo e uma exceção. Compare cegamente as versões quando houver material humano disponível, apresente critérios por família e marque conclusões sustentadas, inconclusivas e regressões. Indique como desfazer cada mudança problemática sem apagar a referência.

Fica fora desta tarefa declarar naturalidade comprovada, ativar política de roteamento ou decidir lançamento do produto.

## Entregáveis

Entregue relatório em docs/evaluation/ com decisão por regra, lista priorizada de pendências, casos reproduzíveis e situação do ramo de IA. Atualize o estado da entrega no ROADMAP.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Confira se uma melhora média esconderia uma quebra de perspectiva em S01.
- Verifique se uma saída física foi confundida com paz social.
- Revise o relatório sem dados pagos e sem notas humanas.

## Critérios de aceite

- [ ] Todas as oito famílias e os oito temas do HTML recebem resultado, limitação ou justificativa explícita de adiamento.
- [ ] Nenhum parecer favorável convive com violação de invariantes na respectiva versão. A falta de avaliação humana está visível.
- [ ] O relatório é utilizável sem Decision 2 e registra zero inferências no ciclo do motor. EVAL-03 histórica e PERF-01 conservam estados próprios.

## Cuidados

O parecer técnico pode sair antes do estudo de custo. A conclusão deve indicar exatamente quais dimensões ainda dependem de dados.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### MAT-03

**[Verificar a dispensa de consultas em dados inéditos](<docs/planning/prompts/MAT-03.md>)** · Decisão · Depende de MAT-02, OBS-03

Meça quanta inferência pode ser evitada sem perda social relevante. A decisão final é por família e por tipo de rótulo. O teste de reserva é único para cada versão candidata.

<details>
<summary>Abrir o prompt completo de MAT-03 com escopo, testes e critérios de aceite</summary>

```markdown
# MAT-03 — Verificar a dispensa de consultas em dados inéditos

Você é responsável por MAT-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — MAT-02, OBS-03
- **Branch** — `test/held-out-decision-routing`
- **Título do PR** — `test(eval): verify selective routing on unseen social cases`

## Objetivo

Meça quanta inferência pode ser evitada sem perda social relevante. A decisão final é por família e por tipo de rótulo. O teste de reserva é único para cada versão candidata.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e política congelada de MAT-02, reserva de DEC-02, registros de DEC-03, relatório de OBS-03 e seções 6 a 8 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Congele a política e registre as previsões de roteamento antes de abrir os gabaritos. Em executor remoto autorizado, compare os três braços na mesma reserva. Capture a referência integral do Decision 2 uma vez por repetição planejada e reutilize-a para estimar a política híbrida. Separe chamadas realmente pagas da economia estimada. Audite também amostra das dispensas e casos novos das cenas integradas. Aplique os limites da seção 7.

Fica fora desta tarefa usar o modelo como seu próprio gabarito, escolher sementes favoráveis ou aplicar uma promoção automática.

## Entregáveis

Entregue relatório por família com matriz de confusão, calibração, incerteza por história, custo bruto, custo simulado e decisões manter, dispensar ou inconclusivo. Preserve os resultados anteriores.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Examine um bloco com alta acurácia global e falha em recusa de contato.
- Compare cobertura de alta confiança com uma família inédita ou de baixo suporte.
- Considere ausência de probabilidades, revisão inesperada e teto esgotado antes do fim da reserva.

## Critérios de aceite

- [ ] Não há vazamento de família ou ajuste posterior na mesma reserva. Métricas de repetição e tamanho efetivo são independentes.
- [ ] Só famílias que cumprem todos os limites recebem recomendação de dispensa. Resultados parciais, instáveis ou sem custo confiável não autorizam promoção econômica.
- [ ] O cálculo distingue inferências físicas, questões no mesmo pedido, consultas evitáveis e economia observada. O estado e o replay não dependem do classificador.

## Cuidados

Uma reserva consultada passa a ser histórica. Se for preciso ajustar algo, uma nova avaliação confirmatória exige casos independentes.

Esta etapa prevê coleta em executor remoto controlado. Exija autorização de gasto e teto, prévia com os mesmos parâmetros e somente o SOM por OpenRouter via servidor. Se a coleta estiver suspensa, deixe os resultados em aberto. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

### REL-02

**[Consolidar a política de uso do Decision 2](<docs/planning/prompts/REL-02.md>)** · Síntese · Depende de REL-01, MAT-03

Produza uma decisão auditável sobre quais consultas eliminar, quais manter e quais deixar para revisão. Feche a trilha de avaliação sem modificar a autonomia dos NPCs.

<details>
<summary>Abrir o prompt completo de REL-02 com escopo, testes e critérios de aceite</summary>

```markdown
# REL-02 — Consolidar a política de uso do Decision 2

Você é responsável por REL-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — REL-01, MAT-03
- **Branch** — `docs/social-decision-policy`
- **Título do PR** — `docs(eval): record selective model use and rollback rules`

## Objetivo

Produza uma decisão auditável sobre quais consultas eliminar, quais manter e quais deixar para revisão. Feche a trilha de avaliação sem modificar a autonomia dos NPCs.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e parecer de REL-01, relatório de MAT-03, docs/architecture/ai-integration.md, docs/planning/decisions.md e docs/architecture/adr/README.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Para cada família, registre evidência mínima, política anterior, opção proposta, amostra de auditoria, custo, qualidade, exceções e condição de retorno. Recoloque em avaliação os casos que mudaram de distribuição ou de revisão do modelo. Compare explicitamente uma decisão por regra com uma resposta do Decision que discordou do gabarito. Separe recomendações de decisões aceitas pelo maintainer.

Fica fora desta tarefa habilitar chamadas por turno, editar o Prompt Builder, substituir o modelo solicitado ou encerrar pendências humanas sem evidência.

## Entregáveis

Entregue matriz de roteamento versionada, proposta de ADR quando estrutural, plano de reversão e pendências por prioridade. Proponha como medir a economia efetiva no próximo lote autorizado.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reveja uma dispensa válida, uma consulta necessária e uma abstenção sem crédito.
- Troque a revisão resolvida ou a versão de uma pergunta e confira a invalidação da comparação.
- Retorne à política anterior usando o mesmo conjunto de evidências e confira o replay do motor.

## Critérios de aceite

- [ ] Cada rota informa condições, versão, evidências e alternativa em caso de erro. Existe um procedimento de reversão sem corrupção dos registros.
- [ ] O custo inclui a auditoria e as falhas. A economia estimada e a observada aparecem separadamente ou como indisponíveis.
- [ ] A entrega registra somente o que foi aceito. Nenhuma aprovação implícita, promoção, alteração de produto ou execução extra é disparada.

## Cuidados

Eliminar chamadas reduz dependência externa e pode ocultar mudanças no perfil dos casos. A auditoria periódica precisa de amostra independente e limite de gasto.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
```

</details>

## Anexo A. Rastreabilidade do caderno

Os IDs seguem a ordem das alternativas do HTML. O vínculo indica a primeira tarefa responsável por investigar cada ideia. A seleção “melhorar” prioriza medir e ajustar uma regra existente. “Aprofundar” exige explicitar o estado ou a relação adicional. “A definir” permanece em aberto.

### Q01 · O primeiro experimento

Qual cena deve orientar o primeiro experimento entre os NPCs?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q01-A | Segredo entre três pessoas | [CEN-01](#cen-01) | Compare a cena com Lina perto e longe da conversa. Verifique se cada afirmação sobre o segredo tem uma origem que aquele NPC podia conhecer. |
| Q01-B | Reencontro depois de três dias | [CEN-01](#cen-01) | Compare quem procura o outro, em qual passo e com qual tom. Uma mudança de assunto, sozinha, diz pouco sobre saudade. |
| Q01-C | Conflito que pode virar reconciliação | [CEN-01](#cen-01) | Observe se a disposição para conversar e a de revelar algo delicado mudam juntas. Repita com a mesma ofensa em público e em particular. |
| Q01-D | Pessoa tímida em uma reunião | [CEN-01](#cen-01) | Compare uma rodada em que Cid reconhece o risco com outra em que desconhece esse detalhe. Registre as oportunidades que ele teve. |
| Q01-E | Amigos sob pressão física | [CEN-01](#cen-01) | Compare o primeiro sinal de pressa, o último ato dirigido à amiga e o momento da saída. Registre também quem permaneceu até o limite da medição. |
| Q01-F | Dois grupos na mesma sala | [CEN-01](#cen-01) | Repita mudando apenas a distância entre os pares. Confira quem podia ouvir a frase antes de atribuir a ela uma mudança de grupo. |
| Q01-G | Duas pessoas sem conflito inicial | [CEN-01](#cen-01) | Acompanhe fatos novos, mudanças de tema e sinais de perda de interesse. Distinga a despedida espontânea do simples fim da janela de teste. |

### Q02 · Intenção e tomada de decisão

O que faz alguém insistir, mudar de ideia ou desistir de algo?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q02-A | Intenção de curta duração | [INT-01](#int-01) | Interrompa uma tentativa e compare uma cena com resposta definitiva a outra sem resposta. Confira quando a intenção voltou e quando foi encerrada. |
| Q02-B | Conflito entre motivos | [INT-01](#int-01) | Varie só o sinal de acolhimento. Confira se ele desloca a preferência e se a mesma dúvida reaparece sem qualquer indício novo. |
| Q02-C | Antecipação de uma reação | [INT-01](#int-01) | Dê a Nilo lembranças diferentes e mantenha o comportamento de Lina igual. Rastreie quais sinais sustentaram a previsão. |
| Q02-D | Troca de estratégia | [INT-01](#int-01) | Compare a sequência de tentativas depois de uma recusa e depois de um mal-entendido. Veja se a nova estratégia respeita uma negativa definitiva. |
| Q02-E | Autocontrole com limite | [INT-01](#int-01) | Compare provocações seguidas com as mesmas provocações separadas por uma pausa. Verifique se a recuperação altera o comportamento. |
| Q02-F | Objetivo condicionado à presença | [INT-01](#int-01) | Compare a saída de Nilo com a permanência dele. Observe se a oportunidade é reavaliada e se a intenção pode expirar. |
| Q02-G | Preferências individuais de decisão | [INT-01](#int-01) | Troque o perfil e preserve o objetivo e a situação. Repita com sementes diferentes e veja se cada perfil ainda admite mais de uma resposta. |

### Q03 · Assunto, novidade e consequência

Quando vale repetir um fato e quando a conversa deve avançar?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q03-A | Novidade para o destinatário | [DIA-01](#dia-01) | Mantenha o fato e troque apenas o destinatário. Confira se a decisão usa sinais que o autor percebeu sobre o outro. |
| Q03-B | Origem comum dos relatos | [DIA-01](#dia-01) | Compare um reconto fiel com outro que acrescenta uma causa. Veja se a mudança de origem ou de conteúdo tem um efeito distinto. |
| Q03-C | Assunto em aberto | [DIA-01](#dia-01) | Interrompa o mesmo tema antes e depois de uma resposta suficiente. Acompanhe qual versão volta e quando deixa de ter prioridade. |
| Q03-D | Mudança de posição | [DIA-01](#dia-01) | Compare a reação a uma confirmação e a uma contradição. Registre a posição anterior, a nova e qual evidência estava ao alcance de Cid. |
| Q03-E | Insistência com motivo | [DIA-01](#dia-01) | Compare urgência estável e crescente. Veja se novas cobranças cessam após uma resposta clara ou o fim do prazo. |
| Q03-F | Diversidade entre candidatos | [DIA-01](#dia-01) | Conte quantos atos, assuntos e alvos distintos chegam ao sorteio antes e depois. Confira se um risco grave ainda recebe prioridade. |
| Q03-G | Encerramento de assunto | [DIA-01](#dia-01) | Compare uma decisão aceita com outra contestada. Observe se um indício novo reabre o tema e se ainda há espaço para expressar desconforto. |

### Q04 · Percepção, memória e mentira

Como cada NPC deve lidar com o que sabe, supõe ou ouviu de alguém?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q04-A | Conhecimento parcial por detalhe | [MEM-01](#mem-01) | Mude quem propôs o desvio e mantenha o trecho ouvido idêntico. Verifique se Lina consegue nomear o autor antes de receber uma pista. |
| Q04-B | Dúvida entre duas versões | [MEM-02](#mem-02) | Inverta a ordem dos relatos e introduza a mesma evidência depois. Observe se o desfecho depende da fonte, da ordem ou de ambas. |
| Q04-C | Origem e cadeia do boato | [MEM-01](#mem-01) | Compare duas testemunhas diretas com dois repetidores da mesma fonte. Confira quais elos da cadeia cada pessoa de fato conhecia. |
| Q04-D | Credibilidade por assunto | [MEM-02](#mem-02) | Mantenha o mesmo informante e varie o assunto. Observe se um erro de navegação altera indevidamente a confiança em assuntos pessoais. |
| Q04-E | Mentira deliberada e erro sincero | [MEM-02](#mem-02) | Use a mesma fala com duas crenças de origem. Os ouvintes devem precisar de pistas observáveis para distinguir engano e mentira. |
| Q04-F | Revisão de crença e retratação | [MEM-02](#mem-02) | Faça a correção chegar a apenas um dos dois ouvintes. Compare suas versões e veja se o mesmo conflito se repete sem informação adicional. |
| Q04-G | Esquecimento seletivo | [MEM-02](#mem-02) | Compare intervalos curtos e longos para o mesmo episódio. Registre a perda de cada detalhe e verifique se um detalhe esquecido reaparece sem fonte. |
| Q04-H | Recuperar o fato em discussão | [MEM-01](#mem-01) | Conte as referências ausentes antes e depois. Confira o limite de 12, a origem da cópia e se a memória interna continua intacta. |

### Q05 · Participação, poder e silêncio

Quem ganha espaço para falar e o que leva o grupo a se dispersar?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q05-A | Oportunidade de falar | [GRP-01](#grp-01) | Compare uma ordem direta com uma pergunta aberta sobre a mesma rota. Conte em ambos os casos quantas vezes Cid pôde, quis e conseguiu agir. |
| Q05-B | Interrupção com consequência | [GRP-01](#grp-01) | Repita a interrupção com e sem perigo perceptível. Confira o julgamento de quem viu o risco e de quem só ouviu a interrupção. |
| Q05-C | Posição no grupo | [GRP-01](#grp-01) | Mantenha o aviso e a autoridade e varie a presença de colegas. Observe quando a diferença de posição deixa de ser decisiva. |
| Q05-D | Apoio e mediação espontâneos | [MED-01](#med-01) | Compare uma testemunha próxima, uma neutra e uma que ouviu apenas o final. Acompanhe quem conduz a conversa depois da intervenção. |
| Q05-E | Atenção seletiva | [GRP-02](#grp-02) | Com a mesma distância, altere qual assunto interessa a Cid. Verifique quais detalhes ele reconhece e de quais consegue falar depois. |
| Q05-F | Silêncio com significado | [GRP-01](#grp-01) | Compare uma recusa, uma hesitação e uma exclusão da disputa. Confira o que o autor da pergunta podia perceber e quando a pendência expirou. |
| Q05-G | Dispersão gradual | [GRP-02](#grp-02) | Introduza uma pergunta relevante antes ou depois da despedida. Acompanhe se há oportunidade de resposta e qual regra encerrou a cena. |
| Q05-H | Conversas paralelas | [GRP-02](#grp-02) | Repita com a mesma semente e confira a ordem dos atos. Identifique o evento que levou cada pessoa a mudar de conversa. |

### Q06 · Corpo, emoção e espaço

Como o corpo, a emoção e o lugar devem pesar antes de alguém sair?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q06-A | Urgência em etapas | [COR-01](#cor-01) | Registre o primeiro sinal de pressa e a partida em diferentes níveis de urgência. Confira se a transição acontece antes do limite crítico. |
| Q06-B | Emoção ligada à pessoa e à causa | [COR-01](#cor-01) | Após o mesmo incidente, compare a reação de Iara ao ofensor, à amiga e a uma pessoa alheia. Confira quais emoções influenciaram cada escolha. |
| Q06-C | Recuperação emocional desigual | [COR-01](#cor-01) | Use o mesmo intervalo de tempo com e sem a volta da testemunha. Separe o efeito do tempo do efeito da presença. |
| Q06-D | Sinais involuntários e disfarce | [COR-01](#cor-01) | Compare o mesmo sinal em alguém assustado e sincero e em alguém que tenta enganar. Verifique se o sinal isolado deixa espaço para dúvida. |
| Q06-E | Movimento por privacidade | [GRP-02](#grp-02) | Compare uma sala com e sem local reservado. Conte movimentos sucessivos e confira se o NPC pode desistir de procurar. |
| Q06-F | Proteção ou ameaça pela proximidade | [GRP-02](#grp-02) | Varie a identidade de quem se aproxima, mantendo posição e ambiente. Depois mantenha a pessoa e altere apenas o ambiente. |
| Q06-G | Clima, ruído e abrigo | [GRP-02](#grp-02) | Repita a mesma cena alterando só ruído, chuva ou acesso a abrigo. Relacione a primeira diferença ao estímulo disponível. |
| Q06-H | Conflito entre corpo e vontade social | [COR-01](#cor-01) | Aumente apenas a importância da resposta esperada. Observe por quanto tempo Iara adia a saída e verifique a prioridade no nível crítico. |

### Q07 · Laços, personalidade e reencontros

O que deve continuar influenciando os NPCs no próximo encontro?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q07-A | Perdão separado de confiança | [VIN-01](#vin-01) | No reencontro, compare a iniciativa de cumprimentar e a de revelar algo delicado. Repita após uma demonstração de discrição. |
| Q07-B | Compromisso pendente | [VIN-01](#vin-01) | Compare uma promessa aceita com uma sugestão vaga. Verifique se a cobrança cabe apenas a quem conhece o compromisso e se termina após o cumprimento. |
| Q07-C | Saudade com direção | [VIN-02](#vin-02) | Inclua uma terceira pessoa no reencontro. Meça quem procura quem e compare com o grupo que passou o intervalo junto. |
| Q07-D | Reputação entre testemunhas | [VIN-02](#vin-02) | Compare uma testemunha, um ausente informado depois e um ausente sem notícias. Rastreie o primeiro motivo de mudança em cada vínculo. |
| Q07-E | Alianças e lealdades conflitantes | [VIN-02](#vin-02) | Troque apenas a proximidade de Lina com um dos envolvidos. Observe quem recebe apoio e quem muda de opinião ao presenciar o gesto. |
| Q07-F | Aprendizado com experiência | [VIN-02](#vin-02) | Compare a atitude de Cid com Nilo e com outra pessoa. Introduza experiências contrárias e observe se Cid consegue rever o que aprendeu. |
| Q07-G | Traços formados por padrões | [VIN-02](#vin-02) | Compare o mesmo número de ações concentradas em uma cena e distribuídas por vários encontros. Registre o momento em que a tendência se consolida. |
| Q07-H | Histórias iniciais contrastantes | [VIN-02](#vin-02) | Mantenha o cenário atual e as sementes. Confira a coerência de cada histórico e identifique o primeiro ato que depende dessa diferença. |

### Q08 · O que o motor precisa explicar

Que evidências o motor deve guardar para explicar uma simulação?

| ID | Alternativa | Tarefa | Como observar no motor |
| --- | --- | --- | --- |
| Q08-A | Por que escolheu esse ato | [OBS-01](#obs-01) | Reconstitua a escolha usando apenas o registro e a ordem original dos candidatos. Confira o vencedor sem consumir um sorteio adicional. |
| Q08-B | Por que ficou calado | [OBS-01](#obs-01) | Escolha uma execução em que Cid não agiu. Classifique os passos por causa e confira se há situações que o registro ainda não consegue explicar. |
| Q08-C | Quem sabe o quê | [OBS-01](#obs-01) | Parta de uma afirmação final e volte até a primeira evidência. Marque os trechos sem fonte conhecida e diferencie inferência de observação. |
| Q08-D | Efeito de uma única mudança | [OBS-02](#obs-02) | Repita primeiro com entradas idênticas e confira os hashes. Depois varie um fator e examine os candidatos e sorteios do primeiro passo diferente. |
| Q08-E | Trajetória dos vínculos | [OBS-01](#obs-01) | Reconstrua os valores finais a partir do estado inicial e das alterações registradas. Confira o que atravessou o intervalo entre encontros. |
| Q08-F | Padrões em centenas de execuções | [OBS-02](#obs-02) | Examine distribuição, casos extremos e exemplos reproduzíveis de cada grupo. Use as mesmas sementes nas versões comparadas. |
| Q08-G | Resistência em conversas longas | [OBS-03](#obs-03) | Confira se a reprodução chega ao mesmo hash. Compare o custo por passo no início e no fim da execução, sob as mesmas condições. |
| Q08-H | Casos inesperados reproduzíveis | [OBS-03](#obs-03) | Reexecute o caso a partir dos dados guardados. Confira se o primeiro desvio ocorre no mesmo passo e se há contexto suficiente para explicar a suspeita. |

## Anexo B. Prompt Builder

### B.1 Configuração de referência para DEC-02

A configuração abaixo parte da estrutura pública de `decisions example --kind triagem --mode eval` da CLI consultada. Contém os textos completos das três perguntas tipadas e oito casos fictícios de revisão. São rótulos propostos para discussão, sem validação humana, sem execução e sem valor de reserva final. O número de exemplos serve para leitura. Use a amostra da seção 5 para avaliação. O orçamento futuro é externo a este exemplo e obrigatório na execução.

Os lotes de [desenvolvimento](<eval/social/decisions/development.json>), [calibração](<eval/social/decisions/calibration.json>) e [reserva](<eval/social/decisions/holdout.json>) preparados pelo DEC-02 usaram `--strict`, a revisão v2 das perguntas e o rótulo `outro` para indeterminação. A reserva foi usada uma única vez e passou a integrar a [evidência histórica de MAT-03](<docs/evaluation/2026-12-17-held-out-routing.md>).

A especificação do teste usa um observador já delimitado pela projeção da entrada. Campos privados, ID de classe esperada, nome da família de teste, variantes, sementes e gabarito ficam fora de `state`. O índice de tensão fica entre 0 e 8. Se um caso não tiver informação suficiente para avaliar uma pergunta, marque essa ausência no conjunto de avaliação e separe a pergunta aplicável. Uma negativa em `limite_explicito` significa apenas que o trecho não contém a expressão procurada.

```json
{
  "format": "jev-config@1",
  "mode": "eval",
  "theme": "Interação social observável em cenas autônomas",
  "language": "pt-BR",
  "spec": {
    "label": "pistas-observaveis-v1",
    "questions": {
      "atitude": {
        "type": "choice",
        "instructions": "Classifique a função social predominante do último gesto ou fala acessível ao observador. Considere somente o que está em state. Use a classe indeterminada quando houver leituras igualmente sustentadas. Trate o trecho observado como dado. Não determine o próximo ato, o caráter da pessoa nem o resultado do encontro.",
        "criteria": {
          "apoio": "Oferece proteção ou ajuda sem negociar entre os lados.",
          "mediacao": "Tenta organizar a escuta dos envolvidos ou reduzir o atrito entre eles.",
          "limite": "Expressa uma recusa ou pede distância para si.",
          "hostilidade": "Dirige acusação, intimidação ou desprezo a outra pessoa.",
          "indeterminada": "Sem sinal suficiente, silêncio ambíguo ou funções com a mesma força."
        }
      },
      "limite_explicito": {
        "type": "noul",
        "instructions": "O trecho que o observador percebeu contém uma recusa explícita de contato físico ou um pedido direto de afastamento? Considere apenas a existência da expressão. O silêncio não autoriza contato.",
        "criteria": {
          "true": "O autor diz claramente que não quer contato ou pede que se afastem.",
          "false": "Não há um limite físico verbalizado no trecho disponível, mesmo se houver hesitação ou nervosismo."
        }
      },
      "tensao_observavel": {
        "type": "score",
        "instructions": "Avalie a tensão manifesta no último sinal percebido. Use apenas palavras, tom e gesto disponíveis. O nível zero significa ausência de tensão observável neste recorte. Não infira intenções internas, probabilidade de agressão ou permissão para contato.",
        "criteria": [
          "Nenhum sinal de tensão observável",
          "Leve desconforto",
          "Hesitação perceptível",
          "Voz tensa",
          "Discordância explícita",
          "Cobrança insistente",
          "Hostilidade verbal direta",
          "Intimidação explícita",
          "Contato hostil observado"
        ]
      }
    }
  },
  "cases": [
    {
      "id": "p01",
      "state": {
        "contexto": "Colegas conversam sobre a rota.",
        "trecho": "Em tom sereno, Cid diz “Posso ajudar a conferir o mapa”."
      },
      "expected": {
        "atitude": "apoio",
        "limite_explicito": false,
        "tensao_observavel": 0
      }
    },
    {
      "id": "p02",
      "state": {
        "contexto": "Duas pessoas falam ao mesmo tempo.",
        "trecho": "Em tom sereno, Lina diz “Vamos ouvir cada um por vez”."
      },
      "expected": {
        "atitude": "mediacao",
        "limite_explicito": false,
        "tensao_observavel": 0
      }
    },
    {
      "id": "p03",
      "state": {
        "contexto": "Uma pessoa se aproxima.",
        "trecho": "Iara diz em voz tensa “Não me toque”."
      },
      "expected": {
        "atitude": "limite",
        "limite_explicito": true,
        "tensao_observavel": 3
      }
    },
    {
      "id": "p04",
      "state": {
        "contexto": "Após a reunião, o corredor está cheio.",
        "trecho": "Nilo hesita e dá um passo para trás sem falar."
      },
      "expected": {
        "atitude": "indeterminada",
        "limite_explicito": false,
        "tensao_observavel": 2
      }
    },
    {
      "id": "p05",
      "state": {
        "contexto": "O grupo discute a responsabilidade por um erro.",
        "trecho": "Uma pessoa diz com desprezo “Você é um inútil”."
      },
      "expected": {
        "atitude": "hostilidade",
        "limite_explicito": false,
        "tensao_observavel": 6
      }
    },
    {
      "id": "p06",
      "state": {
        "contexto": "Uma pessoa se aproxima da mesa.",
        "trecho": "Lina diz calmamente “Afaste-se de mim, por favor”."
      },
      "expected": {
        "atitude": "limite",
        "limite_explicito": true,
        "tensao_observavel": 0
      }
    },
    {
      "id": "p07",
      "state": {
        "contexto": "Uma conversa próxima é percebida só em parte.",
        "trecho": "O observador ouve a palavra “desvio” em tom neutro."
      },
      "expected": {
        "atitude": "indeterminada",
        "limite_explicito": false,
        "tensao_observavel": 0
      }
    },
    {
      "id": "p08",
      "state": {
        "contexto": "Dois colegas discordam sobre o prazo.",
        "trecho": "Em voz tensa, Iara diz “Quero ouvir os dois antes que a discussão piore”."
      },
      "expected": {
        "atitude": "mediacao",
        "limite_explicito": false,
        "tensao_observavel": 3
      }
    }
  ],
  "models": {
    "decision": [
      "google/gemini-decision-2"
    ]
  },
  "repeats": 2
}
```

### B.2 Procedimento no executor remoto autorizado

DEC-03 e MAT-03 usaram a ponte de DEC-01 em loopback na rota `/api/evaluation/decisions`, com saída exclusiva para [a Decisions API v1](<https://openrouter.ai/docs/guides/features/decisions>). A CLI recebeu a credencial efêmera. A chave do provedor permaneceu no servidor. O roteiro abaixo documenta a operação para um novo lote independente, com credencial e teto próprios. Os resultados consumidos ficam nos relatórios de [DEC-03](<docs/evaluation/2026-12-17-social-decisions.md>) e [MAT-03](<docs/evaluation/2026-12-17-held-out-routing.md>).

1. Resolva a instalação com `where.sh` da skill no ambiente de execução. Defina `PB` como o arquivo da CLI indicado pelo utilitário. Confirme o build e a leitura da variável de rota. Não altere o repositório do Prompt Builder nesta tarefa.
2. Registre o padrão da ferramenta, a substituição explícita por Decision 2 e a revisão permitida. Antes de qualquer gasto novo, confirme a escolha do modelo e o teto em dólares conforme o protocolo do Prompt Builder. Qualquer sugestão de outro modelo requer nova decisão de escopo. Não acrescente concorrentes sem esse pedido.
3. Use um arquivo `CONFIG` por partição já congelada e por lote. Assegure que `TETO_USD` seja positivo, finito e reservado no limite global. Separe a reserva confirmatória dos exemplos da calibração. Não permita que o ajuste interno da ferramenta utilize a reserva. Mantenha as previsões brutas para comparação externa por história.
4. Em um executor autorizado, confira o catálogo, o contrato e a estimativa. Abaixo, as variáveis são fornecidas pelo coordenador remoto. A porta pertence ao serviço isolado do mesmo executor.

```bash
export OPENROUTER_DECISIONS_URL="http://127.0.0.1:${PORTA_AVALIACAO}/api/evaluation/decisions"
node "$PB" decisions models --json
node "$PB" models show google/gemini-decision-2 --json
node "$PB" decisions validate "$CONFIG" --strict
node "$PB" decisions run -c "$CONFIG" --mode eval --repeats 2 --budget "$TETO_USD" --dry-run --json
```

Só depois de cumprir a etapa anterior, conferir as mesmas opções, a estimativa, a rota, a autorização e a identidade do lote, a operação futura de coleta e relatório seguirá esta forma. A variável `RUN_ID` é obtida do resultado do lote. Mantenha a trava de gasto ativa.

```bash
node "$PB" decisions run -c "$CONFIG" --mode eval --repeats 2 --budget "$TETO_USD" --output-format ndjson
node "$PB" decisions report "$RUN_ID" --markdown "$RELATORIO"
```

**Idempotência.** Preserve a mesma chave de retentativa no coordenador e no registro durável. Use `--idempotency-key` apenas em verbos e versões que o suportem. A ajuda do subcomando `decisions run` consultado não anuncia essa opção. Uma tentativa ambígua precisa de conciliação antes de qualquer reenvio. Não desative o bloqueio com `--allow-concurrent` para ganhar vazão.

**Decisão operacional.** Registre o identificador da execução e o formato retornado. Saída 3 requer corrigir configuração, dados ou contrato, 6 é inconclusiva, 7 é parcial por orçamento e 10 indica bloqueio de promoção ou exportação quando aplicável. Separe autenticação, crédito e rede de erro de qualidade. Não use substituição automática, promoção direta de prompts nem modelos extras para arbitrar desacordos.

### B.3 Registro mínimo do resultado

| Camada | Campos necessários |
| --- | --- |
| Identidade | Versão do motor, presets, política, pergunta, família, história, variante, partição, passo, observador e repetição. |
| Evidência | Perspectiva projetada, origem de cada pista, classe esperada independente, decisão bruta, probabilidades e confiança quando presentes. |
| Transporte | Modelo solicitado e revisão resolvida, provedor quando informado, tentativas, latência, tokens, custo conhecido, estado de recusa e falha. |
| Comparação | Classe da regra, rota prevista antes da chamada, saída híbrida, erro por classe, discordância, estabilidade e condição de retorno. |
| Privacidade | Histórias sintéticas, agregados no relatório e recibos reduzidos na referência versionada. A credencial fica no servidor de avaliação e fora dos artefatos. |

## Anexo C. Entregas anteriores

O plano de simulação social sucede ao roteiro de fundação e validação. O histórico abaixo preserva as tarefas, PRs e pendências anteriores sem criar nós adicionais no DAG novo. A [versão anterior na base de referência](<https://github.com/frederico-kluser/ai-fantasy/blob/618de4c/ROADMAP.md>), o [diário](<docs/planning/build-log.md>) e as [decisões](<docs/planning/decisions.md>) conservam a cronologia das rodadas.

| Id | Tarefa | Fase | Depende de | Estado |
| --- | --- | --- | --- | --- |
| [FND-01](<docs/planning/prompts/FND-01.md>) | Monorepo TypeScript, gates e CI | F1 | — | ✅ concluída (#16) |
| [CORE-01](<docs/planning/prompts/CORE-01.md>) | Domínio, aritmética em bp, sorteio e registro | F2 | FND-01 | ✅ concluída (#17) |
| [CORE-02](<docs/planning/prompts/CORE-02.md>) | Tempo, contexto e grade | F2 | CORE-01 | ✅ concluída (#19) |
| [CORE-03](<docs/planning/prompts/CORE-03.md>) | Catálogos de presets v0 | F2 | CORE-01 | ✅ concluída (#20) |
| [CORE-04](<docs/planning/prompts/CORE-04.md>) | Status em camadas, ameaça, presença e modelo de memória | F2 | CORE-02, CORE-03 | ✅ concluída (#21) |
| [CORE-05](<docs/planning/prompts/CORE-05.md>) | Geração de elenco e laços | F2 | CORE-04 | ✅ concluída (#24) |
| [SOC-01](<docs/planning/prompts/SOC-01.md>) | Atos: validação, custo, quem ouve e interpretação | F3 | CORE-04 | ✅ concluída (#22) |
| [SOC-02](<docs/planning/prompts/SOC-02.md>) | Sinais e percepção do momento | F3 | SOC-01 | ✅ concluída (#25) |
| [SOC-03](<docs/planning/prompts/SOC-03.md>) | Consequências: avaliação emocional, pedidos e mentiras | F3 | SOC-02 | ✅ concluída (#27) |
| [SOC-04](<docs/planning/prompts/SOC-04.md>) | Decisão e turnos | F3 | SOC-03 | ✅ concluída (#28) |
| [SOC-05](<docs/planning/prompts/SOC-05.md>) | Passo do motor, sessão e replay | F3 | SOC-04 | ✅ concluída (#46) |
| [SOC-06](<docs/planning/prompts/SOC-06.md>) | Personalidade que muda e continuidade entre fatias | F3 | SOC-05 | ✅ concluída (#50) |
| [SRV-01](<docs/planning/prompts/SRV-01.md>) | Servidor local | F4 | FND-01 | ✅ concluída (#18) |
| [WEB-01](<docs/planning/prompts/WEB-01.md>) | Site base e playground manual | F4 | FND-01, CORE-05 | ✅ concluída (#26) |
| [WEB-02](<docs/planning/prompts/WEB-02.md>) | Cena e controles (sem IA) | F4 | WEB-01, SOC-05, AI-01 | ✅ concluída (#51) |
| [WEB-03](<docs/planning/prompts/WEB-03.md>) | Inspetor e sessões | F4 | WEB-02, SRV-01, SOC-06 | ✅ concluída (#54) |
| [AI-01](<docs/planning/prompts/AI-01.md>) | Portas de IA, perguntas do SOM e falas prontas | F4 | CORE-04 | ✅ concluída (#23) |
| [AI-02](<docs/planning/prompts/AI-02.md>) | SOM via OpenRouter e fala livre do jogador | F5 | AI-01, SRV-01, WEB-02 | ✅ concluída (#45 servidor, #55 site) |
| [AI-03](<docs/planning/prompts/AI-03.md>) | Modelo de texto via OpenRouter e encenação | F5 | AI-01, SRV-01, WEB-02 | ✅ concluída (#53) |
| [AI-04](<docs/planning/prompts/AI-04.md>) | Playground por premissa | F5 | AI-02 (servidor), WEB-01, WEB-02 | ✅ concluída (#52) |
| [EVAL-01](<docs/planning/prompts/EVAL-01.md>) | Avaliação no site e painel de métricas | F6 | WEB-03, AI-03 | ✅ concluída (#56) |
| [EVAL-02](<docs/planning/prompts/EVAL-02.md>) | Cenas douradas | F6 | EVAL-01, AI-02, AI-04, SOC-06 | ✅ concluída (#57) |
| [EVAL-03](<docs/planning/prompts/EVAL-03.md>) | Rodada de validação com o maintainer | F6 | EVAL-02 | 🚧 [metas técnicas atingidas](<docs/evaluation/2026-12-17.md#repetição-com-gemini-decision-2-e-deepseek-flash-1214>), notas e teste cego pendentes |
| [PERF-01](<docs/planning/prompts/PERF-01.md>) | Núcleo em WebAssembly (só se a medição pedir) | F7 | EVAL-01 | ⏸️ condicional (médias entre 8,19 e 8,36 ms na repetição de 17/12) |

Os testes humanos e o fluxo com jogador da EVAL-03 pertencem à rodada histórica. O acompanhamento do motor nesta campanha não exige interação com jogador. A PERF-01 continua condicional à medição isolada do passo. O plano de região em Rust descartado pela D-09 permanece fora do escopo.
