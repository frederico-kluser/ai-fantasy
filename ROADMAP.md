# ROADMAP — AI Fantasy

> **Plano único de execução**, refeito em 2026-11-09. O que o produto é está em
> [`docs/product.md`](<docs/product.md>); as regras do motor, no
> [modelo de simulação](<docs/architecture/simulation-model.md>); o porquê das decisões, em
> [decisões](<docs/planning/decisions.md>) e nos [ADRs](<docs/architecture/adr/README.md>). Cada
> tarefa tem um prompt em [`docs/planning/prompts/`](<docs/planning/prompts/README.md>).

## 1. Onde estamos

- **F0 — Fundação documental: concluída** (refeita em 2026-11-09). Produto redefinido, plano
  antigo descartado (D-09), especificações, ADRs 0013–0019, regras de engenharia, este roadmap e
  os prompts escritos.
- **F1 — Base TypeScript: concluída** (FND-01). Monorepo com os quatro pacotes em esqueleto,
  gates de qualidade, CI em Node e o [ADR 0020](<docs/architecture/adr/0020-base-tools-and-libraries.md>)
  com as ferramentas de base.
- **F2 — Núcleo determinístico: concluída** (CORE-01..05). **F3 — Motor social: concluída**
  (SOC-01..06). **F4 — Simulador jogável com falas prontas: concluída** (SRV-01, WEB-01..03,
  AI-01). **F5 — IA via OpenRouter: concluída** (AI-02..04).
- **Rodada de construção por agentes (2026-11-23), pausada pelo maintainer** com 12 de 23
  tarefas integradas. O que foi feito, as decisões tomadas em nome do maintainer e **como
  retomar** estão no [diário da construção](<docs/planning/build-log.md>).
- **Segunda rodada (2026-12-13, D-30), pausada pelo maintainer no mesmo dia** com 13 de 23
  tarefas integradas e duas prontas em PR (seção 1.1). Os testes seguem enxutos (D-32,
  [ADR 0022](<docs/architecture/adr/0022-lean-tests-in-the-second-round.md>)); os cenários sem
  teste ficam no [backlog de cenários](<docs/engineering/test-backlog.md>). Como retomar: §7 do
  [diário da construção](<docs/planning/build-log.md>).
- **Retomada em 2026-12-17 (D-33).** 22 de 23 tarefas obrigatórias integradas. A F6 já tem
  painel de avaliação e 20 cenas douradas. A repetição da EVAL-03 com Gemini Decision 2 e
  DeepSeek Flash 1214 atingiu as metas técnicas de leitura, tempo, custo e passo do motor.
  A rubrica do maintainer e o teste cego seguem pendentes. Consulte o
  [relatório](<docs/evaluation/2026-12-17.md>) e a seção 8 do [diário](<docs/planning/build-log.md>).
- O plano anterior (região procedural em Rust, 46 tarefas em ondas com juiz) está no histórico do
  git até o commit `05dea65` e não vale mais.

### 1.1 Segunda rodada: o que foi feito e as decisões

| PR | Estado | O que |
| --- | --- | --- |
| #28 | ✅ integrado | SOC-04: decisão e turnos pela vontade de agir |
| #38 | ✅ integrado | Rodada 0: decisões D-30 a D-32, ADR 0022, backlog de cenários, porta do E2E por variável (`E2E_PORT`) e um teste de foco instável do site consertado |
| #39 | ✅ integrado | O CI isenta commits do Dependabot; versões maiores de `typescript` e `@types/node` ficam ignoradas |
| #40 | ✅ integrado | As quatro atualizações do Dependabot (#30, #35, #36, #37) num PR só |
| #32, #33 | fechados | TypeScript 7 (o typescript-eslint ainda não aceita) e `@types/node` 26 (o projeto roda no Node 24) |
| #46 | ✅ integrado | SOC-05: passo do motor, registro da sessão, replay exato, fork, transcrição de ouro e benchmark |
| #45 | ✅ integrado | AI-02, parte 1 (servidor): adaptador do SOM, rota `POST /api/som/player-line`, modo de teste e `npm run smoke:live` |

Decisões do maintainer (texto completo em [decisões](<docs/planning/decisions.md>)):

- **D-30:** rodada autônoma até a EVAL-03, até 2 tarefas em paralelo, merge com o CI verde e sem
  revisor separado; os testes ao vivo usam a chave do ambiente. Pausada pelo maintainer no mesmo
  dia.
- **D-31:** ficam confirmadas as 10 decisões tomadas em nome do maintainer em 23/11.
- **D-32:** testes enxutos: cobertura 80/70 (motor 85/75), linhas novas ≥ 60%, mutação só como
  relatório e cenários pendentes no backlog. O modelo de texto segue o `mimo-v2.6-pro`; a AI-03
  compara com o `mimo-v2.6-flash` e o `lfm-3-1.7b`.

Decisões tomadas pelo caminho (lista completa no [diário](<docs/planning/build-log.md>), §7.2):

- **AI-02 em duas partes.** A parte 1 (servidor) não depende da cena e adiantou o trabalho; a
  parte 2 (entrada livre no site, etiqueta "entendido como", fluxo E2E 3) entrou após a WEB-02. A
  AI-04 só precisa da parte 1.
- **SOC-05:** o `step` devolve `Result`; esperar o jogador não avança o tick; um drawer por tick;
  o hash do passo cobre só o estado dinâmico; o FNV-1a deixou de usar `BigInt` (mesmo resultado,
  cerca de 8 vezes mais rápido). No Windows, com 8 personagens, o passo leva em média 8,5 a
  10,4 ms, com p95 de 13,3 a 16,6 ms: perto do limite de 16 ms que acionaria a PERF-01.
- **AI-02:** o `typesafe/jev-1.14` respondeu ao vivo. Com instruções em inglês e em português, o
  SOM leu as 5 falas de teste do mesmo jeito (5/5 atos e alvos), a cerca de US$ 0,00008 e 200 a
  250 ms por fala; as instruções ficam em inglês. A decisão 9 de 23/11 (distribuições parciais)
  foi confirmada: as 90 respostas reais vieram completas.

## 2. O que vamos entregar

Um **simulador web de conversas com NPCs que simulam pessoas**, rodando em `localhost`, com o
motor decidindo tudo por porcentagens e duas IAs via OpenRouter só traduzindo (D-09 a D-24). O
produto está pronto quando passar pelo pacote de métricas B e pelo teste cego
([avaliação](<docs/engineering/evaluation.md>)).

## 3. Fases e marcos

| Fase | Objetivo | Tarefas | Marco ao terminar |
| --- | --- | --- | --- |
| F1 — Base TypeScript | monorepo, gates de qualidade e CI | FND-01 | base pronta para receber código |
| F2 — Núcleo determinístico | domínio, sorteio, tempo, grade, presets, status e elenco | CORE-01 a CORE-05 | motor calcula estado e contexto |
| F3 — Comportamento social | atos, sinais, consequências, decisão, turnos, sessão, replay e personalidade | SOC-01 a SOC-06 | **motor completo, sem IA** |
| F4 — Servidor e site sem IA | servidor local, playground manual, cena, inspetor, sessões e a parte de IA sem rede (portas, perguntas, falas prontas) | SRV-01, WEB-01 a WEB-03, AI-01 | **simulador jogável com falas prontas** |
| F5 — IA via OpenRouter | SOM, modelo de texto e playground por premissa | AI-02 a AI-04 | **simulador com IA** |
| F6 — Validação | avaliação, cenas douradas e rodada com o maintainer | EVAL-01 a EVAL-03 | **produto validado** |
| F7 — Condicional | WebAssembly se o passo do motor passar de 16 ms | PERF-01 | só se a medição pedir |

O núcleo vem antes da IA (S-06): primeiro o motor dirige conversas com falas prontas; só depois os
modelos dão voz. Assim, problemas do motor nunca se confundem com problemas dos modelos.

## 4. Dependências

```mermaid
flowchart TD
    FND01["FND-01 monorepo e gates"] --> CORE01["CORE-01 domínio e sorteio"]
    FND01 --> SRV01["SRV-01 servidor local"]
    CORE01 --> CORE02["CORE-02 tempo e grade"]
    CORE01 --> CORE03["CORE-03 presets"]
    CORE02 --> CORE04["CORE-04 status, presença e memória"]
    CORE03 --> CORE04
    CORE04 --> CORE05["CORE-05 elenco e laços"]
    CORE04 --> AI01["AI-01 portas, perguntas e falas prontas"]
    CORE04 --> SOC01["SOC-01 atos e audição"]
    SOC01 --> SOC02["SOC-02 sinais e percepção"]
    SOC02 --> SOC03["SOC-03 consequências"]
    SOC03 --> SOC04["SOC-04 decisão e turnos"]
    SOC04 --> SOC05["SOC-05 passo, sessão e replay"]
    SOC05 --> SOC06["SOC-06 personalidade e continuidade"]
    FND01 --> WEB01["WEB-01 site e playground manual"]
    CORE05 --> WEB01
    WEB01 --> WEB02["WEB-02 cena e controles"]
    SOC05 --> WEB02
    AI01 --> WEB02
    WEB02 --> WEB03["WEB-03 inspetor e sessões"]
    SRV01 --> WEB03
    SOC06 --> WEB03
    AI01 --> AI02["AI-02 SOM e fala livre"]
    SRV01 --> AI02
    WEB02 --> AI02
    AI01 --> AI03["AI-03 modelo de texto"]
    SRV01 --> AI03
    WEB02 --> AI03
    AI02 --> AI04["AI-04 playground por premissa"]
    WEB01 --> AI04
    WEB03 --> EVAL01["EVAL-01 avaliação e métricas"]
    AI03 --> EVAL01
    EVAL01 --> EVAL02["EVAL-02 cenas douradas"]
    AI02 --> EVAL02
    AI04 --> EVAL02
    SOC06 --> EVAL02
    EVAL02 --> EVAL03["EVAL-03 rodada de validação"]
    EVAL01 -. "só se o passo passar de 16 ms" .-> PERF01["PERF-01 WebAssembly"]
```

## 5. Ordem de execução e paralelismo

Cada linha é uma rodada: tudo o que está na mesma rodada pode correr em paralelo, cada tarefa na
sua worktree e branch (D-27).

| Rodada | Tarefas |
| --- | --- |
| 1 | FND-01 |
| 2 | CORE-01 · SRV-01 |
| 3 | CORE-02 · CORE-03 |
| 4 | CORE-04 |
| 5 | CORE-05 · SOC-01 · AI-01 |
| 6 | SOC-02 · WEB-01 |
| 7 | SOC-03 |
| 8 | SOC-04 |
| 9 | SOC-05 |
| 10 | SOC-06 · WEB-02 |
| 11 | WEB-03 · AI-02 · AI-03 |
| 12 | AI-04 · EVAL-01 |
| 13 | EVAL-02 |
| 14 | EVAL-03 (precisa do maintainer) · PERF-01 (só se a medição pedir) |

## 6. Tarefas

Estados: ⏳ pendente · 🚧 em andamento · ✅ concluída (com o PR) · ⏸️ condicional. Quem conclui
uma tarefa atualiza esta tabela no próprio PR.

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

## 7. Como uma tarefa é executada

1. Pegue uma tarefa com todas as dependências ✅.
2. Siga o [guia dos agentes](<docs/planning/prompts/README.md>) e o prompt da tarefa.
3. Uma branch e um PR por tarefa; TDD; gates verdes; especificações e esta tabela atualizadas.
4. Na segunda rodada (D-30), o merge exige só o CI verde; fora dela, revisão pelo maintainer ou
   por um agente revisor. Depois, squash merge.

A Definition of Done está nas [regras de desenvolvimento](<docs/engineering/development-rules.md>),
seção 10.

## 8. Fora deste roadmap

Tudo o que está em "fora do produto" ([`product.md`](<docs/product.md>), seção 6) só entra com
decisão nova. Depois da validação, candidatos naturais (cada um com decisão própria):

- modelos locais (LFM3-1.7B para texto e d1 para decisões) atrás das mesmas portas;
- publicar o site para outras pessoas;
- um mundo vivo em volta das fatias;
- um pacote para usar o motor em jogos e mods (D-24).
