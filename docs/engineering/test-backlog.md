# Backlog de cenários de teste

> Cenários que precisam de teste e que a rodada de testes enxutos
> ([ADR 0022](<../architecture/adr/0022-lean-tests-in-the-second-round.md>), D-32) deixou para
> depois. Cada tarefa preenche a sua seção **no próprio PR**. Quando um cenário ganhar teste,
> apague a linha no PR que escreveu o teste.

## Como escrever

- Um cenário por linha: `- **A** given … when … then … — onde (arquivo ou função)`.
- Prioridade: **A** = invariante ou regra do produto (determinismo, validação de saída de modelo,
  chave, número da especificação); **B** = comportamento importante; **C** = borda ou acabamento.
- O que só se confere à mão (olhar a tela, jogar com a IA real) vai em "Verificar à mão".
- Edite só a seção da sua tarefa, para os PRs em paralelo não brigarem.

## SOC-05 — Passo do motor, sessão e replay

### Automatizar depois

- **A** given any step of a long NPC session when checking the state then every value is within its scale (invariant 2) — `step` (`packages/engine/src/scene/step.ts`)
- **A** given any step when checking positions then nobody stands on a cell that cannot be crossed and no two share a cell (invariant 11) — `advanceTicks` (`scene/ticks.ts`)
- **A** given an obligation created at tick c when the steps advance then it has ended by tick c + 12 (invariant 12) — `expire` (`scene/ticks.ts`)
- **A** given the canonical state after a step when searching it then no name, premise or other free text is there (invariant 3) — `sceneHash` (`scene/state.ts`)
- **A** given a log of another engine or presets version when replaying then it is refused with `ENGINE_VERSION` or `PRESETS_VERSION` — `replay` (`session/replay.ts`)
- **A** given a log whose setup builds another world or another tick 0 when replaying then it is refused with `WORLD_MISMATCH` or `HASH_MISMATCH` at step 0 — `replay`
- **A** given a log with an input the engine refuses when replaying then it stops with `STEP_REJECTED` and the step number — `replay`
- **B** given a fork past the last step or below 0 when forking then it is refused with `STEP_OUT_OF_RANGE` — `fork` (`session/replay.ts`)
- **B** given a log with model calls before and after step k when forking at k then only the calls up to k are kept — `fork`
- **B** given a log with a step out of order or a line ahead of its step when loading then it is rejected with its line number — `parseSessionLog` (`session/log.ts`)
- **B** given a log text without the final line break when loading then the last line is rejected — `parseSessionLog`
- **B** given a log with forced and `MOST_LIKELY` draws when loading then the draw records read back as recorded — `parseSessionLog`
- **B** given an ended scene when stepping then it is refused with `SCENE_ENDED` — `step`
- **B** given a `PLAYER_ACT` while the engine is not waiting when stepping then it is refused with `NOT_AWAITING` — `step`
- **B** given `TAKE_TURN` or `SET_CONTROL` for an NPC or for a player who left when stepping then it is refused with `NOT_THE_PLAYER` — `step`
- **B** given the awaited player switched to `AUTO` when stepping then the engine chooses and resolves its act at once — `resume` (`scene/step.ts`)
- **B** given `FORCE_DRAW`, `SET_DRAW_MODE` or `TAKE_TURN` while the engine waits when stepping then the state changes and it keeps waiting without a tick — `step`
- **B** given nobody above the urge threshold when stepping then one tick of silence passes and `Silence` carries the counter — `silence` (`scene/step.ts`)
- **B** given an act of cost c at tick t when stepping then the next decision point is t + c, with one drawer per tick — `advanceTicks`
- **B** given an AUTO debtor of a request when it takes the turn then the band drawn first goes with its answer to the consequences — `chooseFor` (`scene/step.ts`)
- **B** given a speech act when stepping then `RenderRequested` lists the speaker's 12 most important facts before the act, by fact id, with the offenders it believes — `knownFactsOf` (`scene/events.ts`)
- **B** given an act without speech (`MOVE`, `TOUCH`…) when stepping then no `RenderRequested` is emitted — `eventsOf` (`scene/act.ts`)
- **B** given a `MOVE` and then another `MOVE` before arriving when stepping then the new goal keeps the effort spent — `moveAuthor` (`scene/act.ts`)
- **B** given a `LEAVE` with no reachable exit when stepping then the author stops leaving — `moveAuthor`
- **B** given the player's `LEAVE` in `MANUAL` when its character reaches the exit then it leaves and the scene goes on without the player — `step`
- **B** given an act with `isFalse` when its ticks advance then the author counts as lying for the signals — `planOf` (`scene/act.ts`)
- **B** given an act addressed to a `DIRECT` listener when its ticks advance then the author and that listener are interested (no boredom from the pace) — `interestedIn` (`scene/act.ts`)
- **B** given two obligations expiring in the same tick when advancing then each creditor takes the ignored effects, in pending order, with `StatusChanged` of cause `IGNORED` — `expire` (`scene/ticks.ts`)
- **B** given the second-to-last character leaving, or the silence limit reached, when stepping then `SceneEnded` comes with `ALONE` or `SILENCE` — `finish` (`scene/step.ts`)
- **C** given a mean above the CI limit when benchmarking then `npm run bench` exits with 1 — `withinCiLimit` (`packages/engine/bench/run.ts`)

### Verificar à mão

- Rodar `npm run bench` na máquina de desenvolvimento e comparar a média e o p95 com o orçamento de 16 ms (gatilho da PERF-01).
- Ler a transcrição de ouro da cena de três (`packages/engine/test/replay/fixtures/three-characters.golden.jsonl`) e conferir se a sequência de atos faz sentido como conversa (a naturalidade é medida pela avaliação, não por teste).

## SOC-06 — Personalidade que muda e continuidade entre fatias

### Automatizar depois

- Dado um reconto falso de segredo alheio, conferir a soma limitada dos dois sinais de honestidade.
- Dada uma tendência que cai abaixo de 6000 por um ato, conferir que o contador recomeça.
- Dado um intervalo com grupos sobrepostos, conferir a saudade de um par que não aparece junto.
- Dado um fato retido que cita outro fato, conferir a referência após descartar outras cópias.
- Dadas duas fatias com participantes disjuntos, conferir o estado dos ausentes ao reunir o elenco.

### Verificar à mão

- Comparar a evolução dos traços e a lembrança do reencontro em uma cena de duas fatias (EVAL-02).

## WEB-02 — Cena e controles (sem IA)

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## WEB-03 — Inspetor e sessões

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## AI-02 — SOM via OpenRouter e fala livre do jogador

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## AI-03 — Modelo de texto via OpenRouter e encenação

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## AI-04 — Playground por premissa

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## EVAL-01 — Avaliação no site e painel de métricas

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## EVAL-02 — Cenas douradas

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## EVAL-03 — Rodada de validação com o maintainer

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_
