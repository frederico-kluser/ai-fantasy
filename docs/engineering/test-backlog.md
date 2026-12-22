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

- **B** given a player chooses a blocked cell when checking a movement act then the worker refuses it.
- **B** given a player selects an answer to an owed act when sending it then its original topic is kept.
- **C** given a full map when resizing then the terrain and exit remain accessible by scrolling.

### Verificar à mão

- Navegar entre telas durante a reprodução, voltar à cena e conferir a transcrição e a pausa.

## WEB-03 — Inspetor e sessões

### Automatizar depois

- **B** given a recorded world from different presets when loading then the old scene stays active.
- **B** given a campaign with a saved continuation when choosing a second continuation then both files survive.
- **B** given a draw that cannot yield the requested outcome then the inspector keeps the natural draw.
- **C** given a group selected across a 72-hour gap then the continued cast keeps the grouped relationship.

### Verificar à mão

- Abrir no navegador uma gravação com leituras do SOM e encenação, conferir as chamadas no
  inspetor e baixar a transcrição em Markdown.

## AI-02 — SOM via OpenRouter e fala livre do jogador

### Automatizar depois

- **A** given 429 three times when calling then the failure is `HTTP_RETRIES_EXHAUSTED` with 3 attempts — `postJson` (`packages/ai/src/openrouter/transport.ts`)
- **A** given 400, 401, 402, 403, 404 or 413 when calling then the failure is `HTTP_TERMINAL` with the status and no new attempt — `postJson`
- **A** given an error with `error_type` `refusal` or `content_policy_violation`, in a 2xx or a 4xx, when calling then the failure is `REFUSED` — `postJson`
- **A** given a 2xx whose body is not a JSON object when calling then the failure is `INVALID_RESPONSE` — `postJson`
- **A** given a fetch that rejects without the deadline when calling then the failure is `NETWORK`, with the key redacted, the message clipped to 500 characters and no new attempt — `postJson`
- **A** given the deadline firing during the wait before a new attempt when calling then the failure is `TIMEOUT` and no request leaves after it — `postJson`
- **A** given a 200 without `usage` or `model` when calling then the failure is `INVALID_RESPONSE` naming the paths — `readReply` (`decisions.ts`)
- **A** given a SOM timeout, a refusal or a network failure when posting a line then the answer is `MENU` with the message of that failure and no reading — `apps/server/src/routes/som.ts`
- **A** given any reading or failure when posting then the log holds the outcome and the failure kind, never the line or the answers — `apps/server/src/routes/som.ts`
- **B** given a `Retry-After` of 3 seconds when waiting for a new attempt then the wait is 3000 ms, above the 500 ms base — `postJson`
- **B** given a call without `sessionId` or a `noul` without rubrics when building the body then the body has no `session_id` and the question no `criteria` — `decisionsBody`
- **B** given a `score` without `probabilities` or with keys that are not level indexes when converting then only the numeric keys move — `neutralAnswers`
- **B** given a failed call when recording then the record has the failure, the status and the attempts, with model, cost and tokens `null` — `recordOf`
- **B** given 401, 402 or 403 from the gateway when posting then the message names the key, the credit or the permission and ends with the menu — `menuMessage`
- **B** given a reading with act `OTHER` when posting then `candidate` is `null` and `needsConfirmation` is true — `readAnswer`
- **B** given a line of 1001 characters, a blank line, an unknown field, 254 listeners, a `sessionId` of 257 characters or a topic without its reference when posting then it is 400 `INVALID_BODY` and no call — `playerLineInput` (`som-input.ts`)
- **B** given a line with spaces around it when posting then the model receives it as typed — `playerLineInput`
- **B** given `text/plain` when posting a line then it is 415 — `somRoutes`
- **B** given catalogs that fail to load when registering the AI routes then the server does not start and says `Erro: … — Solução: …` — `defaultPresets` (`apps/server/src/ai.ts`)
- **C** given the test mode and a call that is not a player line when calling then the fake answers 400 — `testModeFetch` (`apps/server/src/test-mode.ts`)
- **C** given the test mode and no listener when posting then the target is `NOBODY` — `testModeFetch`
- **A** (parte 2) given an engine rejection of a confident candidate when applying then the
  original reading stays in the log and the act menu lets the player correct the label.
- **A** (parte 2) given a malformed JSON response or a failed connection when reading then the
  menu opens and the fallback is recorded with its reason.
- **B** (parte 2) given multiple rejected or abandoned readings of the same turn then each
  reading keeps its own id and only the selected reading links to the applied act.
- **B** (parte 2) given a `TOPIC` gap when the tag shows then the player picks the topic — `apps/web/src/scene/player-input/`
- **B** (parte 2) given the built site when searching its files then neither the key nor the decisions URL is in them — `apps/web/dist`

### Verificar à mão

- Rodar `npm run smoke:live` com a chave depois de mudar um prompt, o `PROMPT_VERSION` ou o modelo do SOM, e comparar com a tabela da [integração de IA](<../architecture/ai-integration.md>), seção 8.1.
- Regravar as gravações de contrato com `npm run smoke:live -- --record`, rodar `npx prettier --write packages/ai/test/recordings` e conferir que o teste de contrato passa e que nenhum arquivo tem a chave.
- (parte 2) Escrever falas no site com a chave real e conferir a etiqueta "entendido como", a correção e o menu de atos quando o SOM falha.

## AI-03 — Modelo de texto via OpenRouter e encenação

### Automatizar depois

- Conferir as faixas de descrição de estado em 2999, 3000, 6999 e 7000 bp.
- Conferir o pacote de uma cópia com versão falsa e de quem vê apenas um fragmento do ato.
- Conferir que pedidos simultâneos da mesma conversa compartilham o teto e o resultado em cache.
- Conferir as alternativas ao receber erro de rede, timeout e exposição de dois nomes inéditos.
- Conferir se o build do navegador exclui o adaptador de chat e o endereço do OpenRouter.

### Verificar à mão

- Rodar `npm run smoke:live -- --text-only` com `AI_TEXT_MODEL` por modelo para comparar
  validade, latência, custo e exemplos com as mesmas cenas.
- Usar a rubrica da avaliação para conferir referências não sustentadas pelas memórias do falante.

## AI-04 — Playground por premissa

### Automatizar depois

- **A** given a graph with incompatible bonds across batches when reviewing then the shared
  sheet exposes the cast error and the user can edit the offending bonds.
- **B** given eight named characters when mapping then 15 calls are made in order, with no
  call above 16 questions.
- **B** given a blank line or a ninth character when posting then the request is rejected with
  `400 INVALID_BODY` before the adapter runs.
- **B** given a confident `OTHER` place when mapping then the fallback place is highlighted.
- **C** given a request in flight when leaving the page then the response cannot replace a later
  playground draft.

### Verificar à mão

- Ler uma premissa fictícia sem linhas de personagem e outra com nomes e relações explícitas.
  Conferir se a quantidade, a direção dos laços e as escolhas destacadas aparecem na ficha.

## EVAL-01 — Avaliação no site e painel de métricas

### Automatizar depois

- **B** given a rated slice when forking before a spoken act then ratings for later acts and the
  whole-scene rubric are dropped from the fork.
- **B** given a campaign with an invalid saved slice when selecting it then the panel reports
  the read error in place of a partial aggregate.
- **C** given a new rating written while viewing a saved campaign when saving then the campaign
  aggregate picks up the updated observation.

### Verificar à mão

- Medir o passo do motor pelo painel e comparar as duas medidas com `npm run bench`.
- Exportar as métricas de uma campanha e conferir o relatório sem textos das falas nem comentários.

## EVAL-02 — Cenas douradas

### Automatizar depois

- **B** given a truncated golden scene script when loading then the error identifies the failing fixture.

### Verificar à mão

- Rever a diferença entre a ameaça com o pai distante e próximo e como ela aparece nas falas.
- Rever as lembranças e o tom do reencontro após 72 horas junto das notas da rodada EVAL-03.

## EVAL-03 — Rodada de validação com o maintainer

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## BASE-02 — Preservar a referência das conversas

### Automatizar depois

- **B** given a recording with `formatVersion: 2` when opening then the reader refuses with `FORMAT_VERSION` without reading the body or writing the file.
- **B** given a golden transcript with a missing header or out-of-order steps when reading then it fails with `MALFORMED_LINE`.
- **B** given an inventory file with a changed `sha256` when verifying then the report carries `INVENTORY_HASH`.
- **B** given a supported recording with an altered step hash when verifying then the report carries `HASH_MISMATCH` with the step, expected and actual.
- **C** given a receipt whose reader or case disagrees with the manifest when reading then the verification reports `RECEIPT_MISMATCH`.

### Verificar à mão

- Conferir que uma regra nova não foi acomodada reescrevendo `eval/legacy`: ela exige versão, caso e recibo novos.

## BASE-03 — Definir o protocolo de medição antes de otimizar

### Automatizar depois

- **B** given a budget sheet with duplicate row ids when parsing then the sheet is refused.
- **B** given a report with a repeated attempt or a different unit when reconciling then the report is refused.
- **C** given a report with no started attempts and only not-started items when reconciling then the completion rate is zero and the report is valid.
- **C** given a reserve whose freeze date equals its opening when validating then the reserve is refused.

### Verificar à mão

- Revisar a ordem de datas de uma futura reserva de VIL-03 e o hash do plano antes da abertura.
- Conferir que o relatório do piloto inclui censura, falhas e cobertura e não usa p95 só entre sucessos.

## HIS-02 — Harmonizar observações sem misturar sociedades

### Automatizar depois

- **A** given a raw observation whose unit differs from its variable mask when applying the mask then it is refused with `UNIT_MISMATCH` — `applyObservationMask` (`scripts/eval/history-convert.ts`)
- **A** given an observation outside the period list of its mask when applying the mask then it is refused with `PERIOD_OUTSIDE_MASK` — `applyObservationMask`
- **A** given an absence type not allowed by its source mask when applying the mask then it is refused with `ABSENCE_NOT_ALLOWED` — `applyObservationMask`
- **A** given a group with a source from another scale block when validating the manifest then it is refused — `validateHarmonizationManifest` (`scripts/eval/history-validate.ts`)
- **A** given a derivative listed outside its group's variables when validating the manifest then it is refused — `validateHarmonizationManifest`
- **B** given two names of the same region pointing to different canonicals when validating the manifest then it is refused — `validateHarmonizationManifest`
- **B** given a money conversion without a documented deflator when converting then it is refused with `NO_DEFLATOR` — `convertMoney` (`scripts/eval/history-convert.ts`)
- **C** given an example observation not marked synthetic when validating the manifest then it is refused — `validateHarmonizationManifest`
- **C** given the open age band above 79 when harmonizing then it maps to `80+` and keeps the original band — `canonicalAgeBand`

### Verificar à mão

- Reabrir termos e versões de Pop-72, IBGE, RAIS, IPUMS, HMD, UCDP e Seshat no ponto de uso antes de baixar qualquer agregado real.
- Conferir que o manifesto e os exemplos de `eval/history` não contêm microdados, valores reais ou deflator inventado apresentado como histórico.

## BASE-05 — Isolar o núcleo de toda inferência narrativa

### Automatizar depois

- **B** given a session log with a `cache`, `prose` or `narration` entry kind when loading then it is refused with `MALFORMED_LINE` — `parseSessionLog` (`packages/engine/src/session/log.ts`)
- **C** given a simulation source importing a `reading` or `narration` module relative to the engine when scanning then the forbidden dependency is reported — `findForbiddenDependencies` (`scripts/eval/independence-scan.ts`)
- **C** given a manifest whose case seeds differ from the frozen scene when running the control then the case is refused — `runSceneControl` (`scripts/eval/independence-control.ts`)

### Verificar à mão

- Conferir que VIL-05 e RET-05 liguem a agenda real e o próximo sorteio à mesma assinatura de `scripts/eval/independence-signature.ts`, sem incluir prosa ou cache.

## RET-00 — Verificar a existência e a distribuição dos passados em domínios pequenos

### Automatizar depois

- **B** given the published R14 sampling table when repeating 16,384 trials per method with the fixed seed then acceptance and empirical TV match the published frequencies — decade sampler (future RET-01/integration).
- **B** given three or more adjacent asset windows when joining then boundary states propagate as sets and any incompatible holder stops the join — `joinAssetWindows` (future RET-01).
- **C** given an unknown holder or window version when joining then the request is a contract error instead of an impossibility — `joinAssetWindows`.
- **C** given a short reflection schedule when running the direct rejection sampler then its empirical acceptance matches the exact 0.013206 per attempt and the ten-person simultaneous value — reflection sampler (future integration).
- **B** given a bridge budget equal to the explored state count when exhausting the impossible margins then the result is still proved-impossible, not inconclusive — `attemptBridge30`.
- **C** given an artifact or contract version unknown to the reader when checking then the file is refused rather than read permissively — oracle artifacts.

### Verificar à mão

- Conferir que as massas, contagens e condicionais de `eval/reconstruction/oracle/` continuam iguais às publicadas em R14 e E3 antes de aceitar uma mudança de oráculo.
- Revisar com quem implementar APR-01 o contrato de âncoras, classes, suporte e proveniência antes de montar o conjunto de treino.
- Confirmar que os hashes de `manifest.json` correspondem aos JSON versionados e que nenhum artefato contém prosa histórica, segredo ou fração de intervalo.

## TEM-01 — Criar identidade persistente e calendário civil

### Automatizar depois

- **B** given a date lookup naming an unknown calendar version when resolving then it is `UNKNOWN_CALENDAR_VERSION` — `instantOfDate` (`packages/engine/src/village/calendar.ts`)
- **B** given a reform that suppresses the last days of a year when a birthday's nominal day falls there and no later day remains then `NEXT_VALID_DAY` returns the last existing day of the year with `suppressed` true — `birthdayInYear` (`packages/engine/src/village/events.ts`)
- **B** given a month shorter than the nominal day in its year when observing a birthday then `NEXT_VALID_DAY` moves it to the first existing day after the nominal one — `birthdayInYear`
- **B** given a birthday ledger with two residents and years when processing them in another order then the claims stay sorted by resident and year — `processBirthday` (`packages/engine/src/village/events.ts`)
- **B** given a resident registration with a family but no ordinal, or an ordinal but no family, when registering then it is `INVALID_BIRTH_KEY` — `registerResident` (`packages/engine/src/village/ids.ts`)
- **B** given a persisted registry with an invalid counter, epoch date, calendar version or collection when parsing then it is `INVALID_IDENTITY_REGISTRY` — `parseIdentityRegistry` (`packages/engine/src/village/schema.ts`)
- **B** given a due date at the start of the contracting day when scheduling then it is accepted and not `BEFORE_CONTRACT` — `contractDeadline` (`packages/engine/src/village/events.ts`)
- **C** given a counter at the last safe integer when allocating another identity then it is `IDENTITY_EXHAUSTED` — `allocateVillageFact` / `registerHousehold` (`packages/engine/src/village/ids.ts`)
- **C** given two hand-built overlapping versions when resolving a date without a version then it is `AMBIGUOUS_DATE` — `instantOfDate` (`packages/engine/src/village/calendar.ts`)
- **C** given two deadlines processed in reverse id order when reading the ledger then the ids stay sorted ascending — `processDeadline` (`packages/engine/src/village/events.ts`)

### Verificar à mão

- Conferir em revisão que uma regra de aniversário suprimido nova entra em versão nova do calendário e não altera a tabela de uma versão já registrada.
- Conferir que nenhum nome, rótulo de idade ou outro dado de apresentação foi adicionado ao registro de identidades.

## TEM-02 — Separar sorteios por propósito e entidade

### Automatizar depois

- **B** given a uniform bound whose first word is rejected when drawing then it retries with the next attempt and records the accepted word — `drawVillage` (`packages/engine/src/village/draws.ts`)
- **B** given a weighted draw whose total weight is 2^31 when drawing then the weight total is accepted at the boundary — `drawVillage`
- **B** given receipts claimed out of address order when reading the ledger then they are sorted by the canonical address order — `claimDraw` (`packages/engine/src/village/draws.ts`)
- **B** given a different key at an address already claimed when claiming then it is `DRAW_CONFLICT` — `claimDraw`
- **B** given a different rejection limit at an address already claimed when claiming then it is `DRAW_CONFLICT` — `claimDraw`
- **C** given an unknown domain name when encoding an address then it is `INVALID_ADDRESS` — `encodeDrawAddress` (`packages/engine/src/village/draws.ts`)
- **C** given a key word above u32 when drawing then it is `INVALID_KEY` — `drawVillage`
- **C** given weighted specs with the same total but different weights when claiming again then it is `DRAW_CONFLICT` — `claimDraw`
- **C** given the maximum position when claiming and then needing another draw in the same occasion then the next address is null and a new cause is required — `claimDraw`

### Verificar à mão

- Conferir em revisão que um propósito novo recebe código estável no catálogo da regra e não renumera os existentes.
- Conferir que nenhuma leitura, inspeção, ramificação ou proposta descartada chama `drawVillage` ou `claimDraw` fora de um domínio isolado.
- Medir custo e independência estatística por domínio numa avaliação posterior; os vetores provam a implementação, não a qualidade da distribuição social.

## TEM-03 — Ordenar, cancelar e reagendar eventos

### Automatizar depois

- **B** given an event scheduled in the future with a cause when the earlier instant is processed then the child keeps wave 0, its cause and the original second — `runInstant` (`packages/engine/src/village/schedule-run.ts`)
- **B** given a rule that cancels a pending event of a later phase when the instant is processed then the cancelled event is not processed — `runInstant`
- **B** given a rule that reschedules a pending event of a later phase to the current instant then the new revision runs in the next wave — `runInstant`
- **B** given two events in the same instant, wave and phase when one rule reschedules the other before its turn then the taken entry completes and the new revision waits for the next wave — `runInstant`
- **B** given an event cancelled twice and then a new schedule with the same id when scheduling then the new schedule is `EVENT_EXISTS` — `scheduleEvent` (`packages/engine/src/village/schedule.ts`)
- **B** given a rescheduled event whose new instant is full when rescheduling then it is `EVENT_LIMIT` and the old entry stays pending — `rescheduleEvent`
- **B** given a cancelled event when rescheduling then it is `EVENT_CANCELLED` with the cancelled revision — `rescheduleEvent`
- **B** given an event at the maximum revision when rescheduling then it is `REVISION_EXHAUSTED` — `rescheduleEvent`
- **B** given a run targeting an instant while an earlier event is pending then it is `EARLIER_EVENT_PENDING` — `runInstant`
- **B** given a rule that schedules a new event with an id already consumed in the instant then it is `EVENT_EXISTS` — `runInstant`
- **C** given invalid id, instant, phase or revision values when scheduling, rescheduling or cancelling then the matching `INVALID_*` code is returned — `scheduleEvent` / `rescheduleEvent` / `cancelEvent`
- **C** given an unknown event when cancelling then it is `UNKNOWN_EVENT`; a stale cancel after reschedule returns `STALE` without modifying the agenda — `cancelEvent`
- **C** given a cascade that schedules a future child and then fails on the current instant then the future child is not published — `runInstant`
- **C** given a run with no entries at the target instant but future events pending then it succeeds with the same agenda and no processed entries — `runInstant`
- **C** given the default limits when a rule proposes more than 65,536 entries at one instant or more than 256 children per event then the matching limit error is returned — `runInstant`

### Verificar à mão

- Conferir em revisão que uma regra nova não usa o id de um evento já processado como novo evento e que a autoridade de identidade de TEM-01 registra o fato antes do processamento.
- Revisar a tabela de comparação de estruturas e repetir `node scripts/eval/village-schedule.ts` antes de trocar a lista canônica por heap ou grade em VIL-03.

## TEM-04 — Resolver disputas no mesmo instante

### Automatizar depois

- **B** given duplicate entries with the same id and content in one batch when resolving then they are deduplicated before any phase or draw and processed once — `classifyEntries` (`packages/engine/src/village/transaction-entries.ts`)
- **B** given two different contents for an unseen operation id in one batch when resolving then both receive a `CONFLICT` receipt and neither applies an effect — `classifyEntries`
- **B** given a stored conflict receipt when resubmitting the same conflicting content then the receipt is replayed without a new receipt, effect or draw — `classifyEntries`
- **B** given a refused claim resubmitted with the same id and content then the refusal receipt is replayed and no draw is consumed — `classifyEntries` / `runClaims`
- **B** given a request with deadline before the instant or right zero when collecting then it is refused with `DEADLINE_PASSED` or `NO_RIGHT` and no draw — `eligibilityConflict` (`packages/engine/src/village/transaction-arbitration.ts`)
- **B** given a self transfer, unknown resource, invalid interval or quantity above capacity when collecting then it is refused without any effect — `eligibilityConflict`
- **B** given a transfer whose credit would overflow or a shock whose sum would overflow then the claim is refused or the transaction fails with `AMOUNT_OVERFLOW` — `applyTransferLine` (`transaction-apply.ts`) / `applyShocks` (`transaction-phases.ts`)
- **B** given two non-overlapping reservations of the same exclusive resource inside one operation then both intervals are accepted and neither blocks the other — `applyReserveLine` (`transaction-apply.ts`)
- **B** given a contract without balance and a later contract that credits the debtor in the same instant then the first stays `OVERDUE` — `settleContracts` (`transaction-phases.ts`)
- **B** given effect or reservation counters at the profile limit then the transaction is `EFFECT_EXHAUSTED` or `RESERVATION_EXHAUSTED` — `runTransaction` (`transactions.ts`)
- **B** given an invalid foundation (duplicate account or resource, negative balance, zero capacity or invalid draw key) then it is `INVALID_FOUNDATION` — `createTransactionState` (`transactions.ts`)
- **B** given an instant before the last closed instant then it is `PAST_INSTANT` and the state is unchanged — `runTransaction`
- **B** given a batch with no fresh entries at a later instant then `state.instant` advances with no receipt, effect or draw — `runTransaction`
- **B** given a component with several tie groups then draw positions advance inside the component's single named address prefix — `orderComponent` (`transaction-arbitration.ts`)
- **C** given malformed entries (non-integer id, empty lines, unknown line kind or missing cause field) when normalizing then it is `INVALID_INPUT` with field and index — `normalizeEntries` (`transaction-entries.ts`)
- **C** given a draw failure in a later component then effects and draws of earlier components are not published — `claimTieBreak` (`packages/engine/src/village/transaction-arbitration.ts`)
- **C** given a large tied component when arbitrating then the copy and draw cost is measured before VIL-03 chooses an index — `orderComponent` / `applyOrdered`

### Verificar à mão

- Conferir em revisão que regras econômicas novas que produzem choques, contratos, direitos e espera passam entradas tipadas e não escrevem saldo, reserva ou efeito por fora do redutor.
- Conferir que uma nova tentativa de uma operação recusada usa um `operationId` novo e que nenhum chamador reenvia o mesmo id com conteúdo diferente esperando efeito.
- Medir em VIL-03 a cópia do rascunho por pedido, a conferência de capacidade por linha e o custo de lotes com muitos empatados; repetir a inversão da ordem de entrada.
- Ao ligar TEM-05 (`runInstant` e ondas) e ARQ-01/ARQ-02 (estado persistido), conferir que cada instante chama o redutor uma vez por fase declarada, que o estado tem efeitos densos e que um recibo repetido não duplica efeito nem sorteio.

## ARQ-01 — Versionar fatos, evidências e registros privados

### Automatizar depois

- **B** given participants, causes, fields and readers in reverse order when consolidating then the canonical archive is identical — `consolidateArchiveFact` (`packages/engine/src/village/archive-core.ts`)
- **B** given a stored archive with non-sequential fact or news ids, or counters different from the collection lengths, when parsing then it is `INVALID_ARCHIVE` — `parseVillageArchive` (`archive-schema.ts`)
- **B** given duplicate causes, participants, readers or attributes when consolidating then the matching duplicate error refuses the record without changing the archive — `consolidateArchiveFact` / `recordArchiveNews`
- **B** given a first-hand copy with perspective `TOLD` or a copy received before its parent, or adding a claim absent from the parent, when recording then it is `INVALID_NEWS` — `recordArchiveNews`
- **B** given a fact or field whose occurrence, consolidation or visibility time is before its cause or its own occurrence, when consolidating then it is refused as `INVALID_FACT`/`INVALID_FIELD` — `consolidateArchiveFact`
- **B** given a fact caused by a hidden fact and by a visible fact when projecting then only the visible cause alias appears and no hidden count or reference leaks — `projectVillageArchive` (`archive-projection.ts`)
- **B** given a projection request with an invalid observer or instant when reading then it is `INVALID_READ` — `projectVillageArchive`
- **B** given out-of-order diagnostics or a diagnostic referencing a future fact or news when parsing then it is `INVALID_DIAGNOSTIC` or `FUTURE_REFERENCE` — `checkVillageArchive` (`archive-check.ts`) / `recordArchiveDiagnostic` (`archive-core.ts`)
- **C** given an archive with facts whose id starts above zero or news whose parent points past the copy when parsing then the first failing reference is named — `checkVillageArchive`
- **C** given two projections of the same revision with the same observer, cut and permissions when comparing then facts, fields, claims, aliases and null references are identical — `projectVillageArchive`
- **C** given a large archive when projecting for several observers then cost is measured before VIL-03 chooses an incremental index — `projectVillageArchive`

### Verificar à mão

- Conferir em revisão que regras novas usam o vocabulário fechado ou o estendem com versão, sem guardar prosa no arquivo ou em campo de fato.
- Conferir que ARQ-02/ARQ-03 preservam o leitor da versão e a última revisão íntegra; nenhuma projeção, inspeção ou exportação altera o arquivo.
- Conferir caso espelhado em que um campo oculto muda sem mudar os campos autorizados: as duas projeções do observador parcial continuam idênticas e nenhum id ou contagem oculta aparece.
- Medir em VIL-03 o custo de cópia do arquivo e da projeção conforme a campanha cresce, antes de trocar a leitura completa por índice incremental.

## TEM-05 — Avançar até um instante sem varrer segundos vazios

### Automatizar depois

- **C** given a counter with RISE and FALL thresholds on the same second when advancing then all crossings are reported in canonical order — `advanceVillage` (`packages/engine/src/village/advance-run.ts`)
- **C** given a counter that returns below a RISE threshold after a crossing when advancing then the same threshold fires again — `integrateCounters` (`packages/engine/src/village/advance-counters.ts`)
- **C** given a counter with scale above one and a FALL threshold when advancing then the crossing uses the `d × (h + 1) − 1` boundary — `integrateCounters`
- **C** given clamping at min or max when advancing then the remainder resets and no threshold beyond the bound fires — `integrateCounters`
- **C** given rate zero and a threshold already on the far side when advancing then no wake occurs — `nextThresholdWake`
- **C** given a threshold crossing beyond the u32 horizon when advancing then it is ignored and the state stays valid — `nextThresholdWake`
- **C** given a counter product outside the safe integer range when advancing then `COUNTER_OVERFLOW` identifies the counter and field — `integrateCounter`
- **C** given an invalid counter (duplicate thresholds, out-of-bound level, remainder ≥ scale) when creating or advancing then it is `INVALID_COUNTER` — `createPassiveCounter` / `normalizeAdvanceState`
- **C** given a rule counter replacement with a new id or changed thresholds when advancing then the replacement is validated and sorted — `mergeCounterUpdates`
- **C** given a rule with an invalid counter when advancing then it is `INVALID_COUNTER` with the instant and no transaction is published — `processEvents`
- **C** given a rule that schedules an invalid action or exceeds the agenda limits when advancing then it is `SCHEDULE_ERROR` and the state stays intact — `advanceVillage`
- **C** given a rule that returns a transaction with a future cause when advancing then it is `TRANSACTION_ERROR` and the state stays intact — `advanceVillage`
- **C** given an event at the target and a threshold at the same instant when advancing then both close once and the outcome is `REACHED` — `runAdvance`
- **C** given an event and a threshold on the same instant when reading the next wake then it lists both the entry and the counter ids — `nextWakeOf` (`advance-state.ts`)
- **C** given a transaction instant different from the state instant or a pending entry at or before the instant when creating or advancing then it is `INVALID_STATE` — `createVillageAdvanceState` / `normalizeAdvanceState`
- **C** given a target equal to the closed instant when advancing then no event is consumed and the outcome is `REACHED` or `IDLE` — `advanceVillage`
- **C** given a threshold crossing on the same instant as a reservation release when advancing then the record carries both the effects and the crossing — `closeWithoutEvents`
- **C** given a rule that changes the counter level directly across its threshold when advancing then no crossing is reported until the next integration — `processEvents`
- **C** given two counters whose thresholds cross on the same instant when advancing then the crossing list follows counter id and threshold order — `integrateCounters`
- **C** given lowered `scheduleLimits` when advancing then `runInstant` honors them — `advanceVillage`
- **C** given a partition boundary before the next event when advancing then the future entry stays pending and is processed once by the next advance — `advanceVillage`

### Verificar à mão

- Conferir em revisão que toda regra nova que dependa de arredondamento por passo local ou troca de taxa a cada passo registra o evento de agenda correspondente; o salto não pode atravessá-lo.
- Repetir `node scripts/eval/village-advance.ts` antes de trocar o laço de saltos por índice, heap ou grade em VIL-03, comparando com a referência de passos curtos.
- Medir em VIL-03 o número de chamadas ao redutor por instante fechado, inclusive despertares só de limiar, e o custo dos contadores em campanhas longas.
- Ao ligar ARQ-01/ARQ-02, conferir que o estado fechado persiste e restaura agenda, transação, contadores com `remainder`, pausa e `nextWake` sem alterar a continuação.

## ARQ-02 — Criar pontos de restauração e replay incremental

### Automatizar depois

- **B** given a log with no segments when restoring a checkpoint at position zero then it is accepted and the state is the signed initial state — `restoreVillageCheckpoint` (`packages/engine/src/village/checkpoint-restore.ts`)
- **B** given a restore target inside a page or before the checkpoint position when requesting it then it is `INVALID_TARGET` — `restoreVillageCheckpoint`
- **B** given a manifest without confirmation or with a changed confirmation when parsing or restoring then it is `MANIFEST_UNCONFIRMED` and no state is published — `parseVillageManifest` / `checkVillageManifest`
- **B** given a manifest whose root, segment range or checkpoint reference no longer matches the chain when checking then it is `INVALID_MANIFEST` with the field — `checkVillageManifest`
- **B** given a missing middle page when inspecting or restoring then the missing sequence is named and the last intact root is kept — `inspectVillageLog` / `restoreVillageCheckpoint`
- **B** given a checkpoint from another campaign or with other component versions when restoring then it is `CHECKPOINT_UNCONFIRMED` or `VERSION_MISMATCH` — `restoreVillageCheckpoint`
- **B** given a checkpoint that is not listed by the manifest or whose signature was changed when restoring then it is `CHECKPOINT_UNCONFIRMED` — `restoreVillageCheckpoint`
- **B** given a checkpoint with an unsorted agenda, transaction collection or counter list when checking then it is `INVALID_CHECKPOINT` — `checkVillageCheckpoint`
- **B** given a log page with another version, wrong sequence/first/last/previous or a changed digest when parsing or inspecting then the first page failure is named — `parseVillageLogSegment` / `inspectVillageLog`
- **B** given an external checkpoint with `formatVersion`, `agenda` or `versions` missing when parsing then it is `INCOMPLETE_CHECKPOINT` with the missing field — `parseVillageCheckpoint`
- **B** given a checkpoint, segment or manifest with an unknown component version in `versions` when checking then it is `VERSION_MISMATCH` — `checkVillageCheckpoint` / `checkVillageManifest`
- **B** given a corrupted decisions list that still passes the digest when restoring then the first divergent decision, outcome or history field is reported and the last intact page stays readable — `restoreVillageCheckpoint`
- **B** given an advance that fails while recording when recording the page then it is `RECORDING_FAILED` and no record is returned — `recordVillageAdvance`
- **C** given a page with more than 64 records when sealing or parsing then it is `INVALID_LOG_SEGMENT` — `sealVillageLogSegment` / `parseVillageLogSegment`
- **C** given a canonical checkpoint, page or manifest when encoding and decoding it twice then the text is identical and key order in the source object does not change the signature — `encodeVillageCheckpoint` / `decodeVillageCheckpoint` / `villageCheckpointSignature`
- **C** given a checkpoint at the origin and an empty manifest when replaying then the target is zero, no page is read and the state equals the initial state — `replayVillageHistory`
- **C** given a restore that fails after one or more valid pages when comparing last intact then the prefix root is the last fully verified page, never a partial page — `restoreVillageCheckpoint`
- **C** given two different campaigns or checkpoints that share a page digest when inspecting then the manifest campaign and checkpoint references are still checked separately — `checkVillageManifest` / `inspectVillageLog`
- **C** given an invalid initial state in `replayVillageHistory` when reading it then it is `INVALID_CHECKPOINT` with the advance diagnosis and no page is read — `replayVillageHistory`
- **C** given a restore whose suffix is empty when requesting the checkpoint position then no rule is executed and the position/archive return from the checkpoint — `restoreVillageCheckpoint`

### Verificar à mão

- Conferir em revisão que o instantâneo guarda agenda lógica, cancelamentos, contadores com `remainder`, reservas, sorteios, versões, pausa e a fronteira do arquivo, e que uma omissão de agenda ou versão é recusada antes de qualquer efeito.
- Comparar a leitura integral com a retomada do dia 15 e com a retomada pausada usando `node scripts/eval/village-checkpoints.ts`; repetir depois de qualquer mudança em avanço, agenda, transações, sorteios ou ARQ-01.
- Verificar que uma cópia com a última página truncada mantém legível o manifesto confirmado e a última raiz íntegra, e que uma versão desconhecida em qualquer documento é recusada sem leitura parcial.
- Medir em VIL-03 o custo de leitura do sufixo contra o da leitura integral, o tamanho das páginas e o custo de uma foto em uma campanha longa antes de escolher a cadência dos instantâneos.
- Conferir que leitura, inspeção, exportação ou restauração não consome sorteio, não altera agenda e não grava sobre o manifesto confirmado.

## ARQ-03 — Persistir campanhas longas sem um único envio gigante

### Automatizar depois

- **B** given a stored block whose gzip decompresses to a changed canonical block when read then it is `STORAGE_CORRUPT` and the old revision stays readable — `readBlock` (`apps/server/src/village-block-repository.ts`)
- **B** given a corrupted index or manifest on disk when reading the head or a revision then it is `STORAGE_CORRUPT` and no partial manifest — `readIndex` / `readRevisionChain`
- **B** given a block with `payloadBytes` different from its payload or non-canonical JSON when uploaded then it is 400 and no file is written — `parseCanonicalBlock` / `parseVillageStorageBlock`
- **B** given two concurrent uploads of the same digest with different compression levels then one stored file and one duplicate — `putBlock`
- **B** given a publication with an old `expectedRevision` and missing blocks when checking then the typed conflict names the revision before the missing block — `lookupVillageStoragePublication` / server
- **C** given a malformed or overly long `Idempotency-Key` when publishing then it is 400 and nothing is written — `storageIdempotencyKeySchema`
- **C** given a block with an unknown storage class or unsupported version through a real request then it is 400 typed and no file — `villageRoutes`
- **C** given a revision chain with a missing previous manifest when reading a later revision then it is `STORAGE_CORRUPT` and the last complete revision remains in the index — `readRevisionChain`
- **C** given ARQ-04 branches when sharing prefixes then the branch key keeps indexes and receipts apart without duplicating immutable blocks — ARQ-04
- **C** given a 50-year synthetic campaign when measuring chunks then bytes per year and read time are reported before VIL-03 freezes limits — VIL-03

### Verificar à mão

- Conferir que só `HISTORY` entra em manifesto, ponteiro e recibo; projeção privada e cache de apresentação não têm rota nem arquivo na cadeia.
- Conferir que `Idempotency-Key` e o corpo do bloco nunca aparecem no log, inclusive em `LOG_LEVEL=trace`; o cabeçalho deve estar redigido.
- Conferir que o limite de sessão vale para o corpo comprimido e para o bloco descomprimido e que um único corpo de 32 MiB + 1 é 413 antes de tocar no disco.
- Repetir `node scripts/eval/village-storage.ts` e comparar os bytes de pedido, descomprimidos e armazenados com dados repetidos e variáveis antes de mudar o codec.
- Medir em VIL-03 o custo de verificar a cadeia inteira na leitura de uma revisão e o custo de recomprimir blocos antes de fixar cadência, tamanho e retenção.

## LAR-01 — Criar pessoas, domicílios e locais funcionais

### Automatizar depois

- **A** given the parent graph with a longer cycle or a duplicated bond when parsing then it is refused with the bond that fails first — `kinshipOrderFailure` / `kinshipCycleFailure` (`packages/engine/src/village/foundation-check.ts`)
- **B** given a household home that is not a `HOME` place when checking then it is `INVALID_HOUSEHOLD` with the household-home bond — `householdFailure` (`foundation-check.ts`)
- **B** given two households sharing one home when checking then the residence capacity counts both — `residenceBondFailure` (`foundation-check.ts`)
- **B** given unsorted or duplicated allowed, offers, knownBy, occupancy, kinship, residences or ownerships when checking then the matching `INVALID_*`, `DUPLICATE_*` or `*_CONFLICT` error names the place or bond — `foundation-check.ts`
- **B** given a resident present at a place whose entry list omits them when checking then the foundation keeps presence and access separate; the refusal belongs to the movement rule — `foundation-check.ts` / LAR-02
- **B** given an occupancy whose `from` is positive or whose `until` is not positive when checking then it is `INVALID_OCCUPANCY` with the occupancy bond — `occupancyEntryFailure` (`foundation-check.ts`)
- **B** given a calendar epoch different from the identity epoch when parsing then it is `INVALID_FOUNDATION` — `foundationBasicsFailure` (`foundation-check.ts`)
- **B** given a resident moving to their current household when moving then the same foundation and bond are returned — `moveResidence` (`foundation-move.ts`)
- **B** given a resident with no residence when moving then it is `NO_RESIDENCE` — `moveResidence` (`foundation-move.ts`)
- **B** given an unknown resident or household when moving then the typed error names the residence bond and the original foundation stays intact — `moveTargetFailure` (`foundation-move.ts`)
- **B** given a move between two households that share one home when the home is full then the resident count stays the same and the move is accepted — `moveCapacityFailure` (`foundation-move.ts`)
- **B** given a household absent from the household records or an identity absent from the place records when parsing then the document is `INVALID_FOUNDATION` — `householdsFailure` / `placesFailure` (`foundation-check.ts`)
- **C** given a presentation field inside a place, household or identity when parsing then the strict schema refuses it — `villageFoundationSchema` (`foundation-schema.ts`)
- **C** given a resident with no residence at all when querying then `residenceOfResident` returns `null` and presence stays independent — `foundation-query.ts`
- **C** given an unknown resident or place when querying presence, ownership, entry or offer knowledge then the query returns empty or `null` without throwing — `foundation-query.ts`
- **C** given overlapping occupancy intervals after the foundation instant when LAR-02 adds movement then capacity is checked at each instant, not only at instant zero — LAR-02
- **C** given a market offer, inheritance or co-ownership when reaching the foundation schema then it remains absent until its owning task; extending the vocabulary requires a schema version — `foundation-types.ts`

### Verificar à mão

- Conferir em revisão que presença, residência, propriedade e acesso continuam em campos separados; nenhuma tarefa deve derivar uma dessas relações das outras sem regra explícita e ADR.
- Conferir que a fundação não guarda nomes, descrições ou rótulos e que `two-families.json` continua sintético e versionado.
- Repetir `node scripts/eval/village-foundation.ts` depois de qualquer mudança no esquema e comparar as contagens, a ocupação e a mudança de residência com a observação registrada.
- Ao ligar LAR-02, LAR-04, LAR-05 e VID-01, conferir que elas consomem o registro de identidades e os vínculos sem recriar pessoas nem confundir endereço com posse.

## LAR-04 — Escriturar estoques, moeda e compromissos financeiros

### Automatizar depois

- **A** given an operation key already applied when another content with the same key arrives then it is CONFLICT and balances, obligation and receipts of the operation stay — `classifyOrders` (`packages/engine/src/village/ledger-orders.ts`)
- **A** given the same batch with duplicate identical orders when applied then one receipt and one effect are produced — `normalizeLedgerOrders` / `classifyOrders`
- **A** given a refused order when it is presented again then the same refusal receipt returns; a new operation id can apply — `runLedgerOrders`
- **A** given two different contents for a new operation id in one batch then both receive CONFLICT and nothing applies — `classifyFresh`
- **A** given an operation id above u32 or a non-positive amount or quantity when normalizing then INVALID_INPUT aborts with the previous state — `normalizeLedgerOrder` (`ledger-normalize.ts`)
- **A** given a past instant, a non-array order list or an exhausted counter when running a batch then the typed error keeps the previous state — `runLedgerOrders` / `boundFailure`
- **B** given an unknown account, resource, obligation or reservation when applying the matching order then REFUSED names the id — `ledger-apply.ts`
- **B** given a self transfer or a self loan when applying then SELF_TRANSFER is refused — `applyTransfer` / `loanConflict`
- **B** given a loan in a GOODS resource or with an invalid, nonexistent, before-contract or reused due date then RESOURCE_NOT_CURRENCY, INVALID_DEADLINE or DUPLICATE_DEADLINE is refused — `loanConflict`
- **B** given a payment above the outstanding amount or after the obligation is settled then OVERPAYMENT or OBLIGATION_SETTLED is refused — `paymentConflict`
- **B** given a reserve above the free amount or a release above the reservation then INSUFFICIENT_FREE or EXCESS_RELEASE is refused and no reservation changes implicitly — `applyReserve` / `applyRelease`
- **B** given a loss, transfer, loan or payment above the free amount with an active reservation then INSUFFICIENT_FREE carries the reserved quantity — `sourceConflict` (`ledger-conflicts.ts`)
- **B** given a destination or a production credit that would leave the safe integer range then AMOUNT_OVERFLOW is refused — `creditConflict`
- **B** given a goods transfer and a reservation when applying then both entries use the same resource and the free quantities update — `applyTransfer` / `applyReserve`
- **B** given a partial release when applying then the remaining reservation quantity is kept; a full release removes the reservation — `applyRelease`
- **C** given more than one currency when reporting then each resource closes separately and each obligation is denominated in its own currency — `resourceLedger` / `ledgerReport` (`ledger-query.ts`)
- **C** given a calendar reform after a loan when checking the obligation then the due instant remains the contracted one — `contractDeadline` / `checkVillageLedger`
- **C** given an unknown account, obligation or holder when querying then the query returns null, empty or zero without throwing — `ledger-query.ts`
- **C** given a handcrafted ledger with unsorted records, an orphan entry, a missing receipt, a wrong balance or an invalid deadline when checking then checkVillageLedger refuses the field — `ledger-check*.ts`
- **C** given JSON with an unknown version, extra field or malformed record when parsing a ledger or opening then the typed error is returned — `ledger-schema.ts`
- **C** given a ledger with applied, refused and conflict receipts when round-tripping JSON then parse preserves all receipts — `parseVillageLedger`
- **C** given a conflict receipt presented again with the same content then the previous conflict receipt is replayed — `classifyStored`

### Verificar à mão

- Conferir em revisão que toda alteração de saldo, reserva, obrigação ou perda gera lançamento com origem, destino e operação, e que nenhum recurso nasce sem origem.
- Repetir a prova de mesa (150, 0 e dívida 130; pagamento 60; reaplicação; chave com 50) contra um registro só de totais para confirmar que a segunda baixa seria invisível.
- Repetir `node scripts/eval/village-ledgers.ts` depois de qualquer mudança no esquema e comparar valores, vencimento e hashes dos recibos com a observação registrada.
- Conferir que mercado, herança, juros, mora e renegociação continuam ausentes; ao ligar ECO-04 e ECO-06, verificar a conversão explícita das propostas arbitradas por TEM-04 em ordens do livro.

## VID-01 — Representar infância, maturidade e envelhecimento

### Automatizar depois

- **A** given a birthday on a suppressed date and an open encounter when life advances inside and after the encounter then both the birthday and the transition carry the observed date once — `lifeCalendarEvents` / `advanceLife` (`packages/engine/src/village/life-events.ts`, `life-state.ts`)
- **A** given two residents with the same birthday and transition instant when listing events then the order is resident id, birthday before transition and year or step — `compareLifeEvents` (`life-events.ts`)
- **A** given an encounter that begins or ends exactly at the birthday second when life advances twice then the transition is still recorded once — `advanceLife` (`life-state.ts`)
- **A** given a calendar reform that suppresses the birthday of a stage threshold when advancing then the transition uses the next valid day and is not repeated — `transitionAtStep` (`life-timeline.ts`)
- **A** given a state with a missing, duplicated or out-of-order transition when checking or parsing then it is `INVALID_LIFE_STATE` — `checkVillageLifeState` (`life-check.ts`)
- **A** given an unknown profile, an unsupported format version or an extra presentation field when parsing then the typed error is returned without partial state — `parseVillageLifeState` (`life-schema.ts`)
- **A** given a birth interval with an odd span or endpoints at safe-integer limits when seeding then the midpoint is exact or INVALID_BIRTH names the interval — `birthMidpoint` (`life-birth.ts`)
- **A** given a founder without `bornAt` and an exact seed or a known birth with a mismatched instant when creating then it is `INVALID_BIRTH` — `canonicalBirth` (`life-birth.ts`)
- **A** given an undated founder without a position or with a position whose care does not match the capabilities when creating then it is MISSING_POSITION or INVALID_POSITION — `createVillageLifeState` (`life-state.ts`)
- **A** given a state whose calendar epoch differs from the identity registry when creating then it is `INVALID_LIFE_SEED` — `createVillageLifeState`
- **A** given an invalid identity registry, duplicate seed or seed resident absent from the registry when creating then the typed seed error names the resident — `seedRecords` / `createVillageLifeState`
- **A** given a query before the closed instant, an inverted range, a non-integer instant or a birth in the future when reading then it is PAST_INSTANT, INVALID_RANGE, INVALID_INSTANT or TIME_ERROR — `lifeCalendarEvents` / `lifeAgeAt`
- **A** given a resident whose age exceeds the last age step when advancing then the last position persists with no extra transition — `stepIndexAtAge` / `advanceLife`
- **A** given a very long advance split at arbitrary seconds when comparing with one continuous advance then transitions, positions and hash match — `advanceLife`
- **A** given any state when hashing it then no name, description or age band is part of the canonical value — `hashState` over the life state
- **B** given an approximate interval when recreating the state or parsing its JSON then the same imputation and transition instants are reproduced — `createVillageLifeState` / `parseVillageLifeState`
- **B** given an approximate interval after many advances when listing events then every birthday and transition remains `APPROXIMATE` — `lifeCalendarEvents`
- **B** given an unknown founder when advancing for decades then the declared position and empty transitions remain — `advanceLife`
- **C** given care capabilities exactly at 3000, 8000, 7000 or 10000 when computing care then the boundary returns the documented level — `careDependencyOf` (`life-profile.ts`)
- **C** given a malformed capability above 10000 or a negative step when parsing then the strict schema refuses it — `villageLifeStateSchema` (`life-schema.ts`)
- **C** given a legacy `CharacterIdentity` with a different name, description or age band when presenting and hashing a life state then the causal state is identical — legacy presentation boundary (`character/state.ts`)
- **C** given the lifecycle test with a population of 300 residents and 50 years when measuring advance cost then the cost is recorded before VIL-03 chooses an index — `advanceLife`

### Verificar à mão

- Conferir em revisão que regras futuras leem `position` do estado e não recalculam etapa, cuidado ou capacidades a partir da idade ou de uma faixa de apresentação.
- Conferir que nenhum campo de apresentação, clínica ou de órgão entrou no estado e que um estado com `ageBand` é recusado pelo esquema estrito.
- Repetir `node scripts/eval/village-life.ts` depois de qualquer mudança no perfil de idade e comparar o hash e as transições com o relatório de VID-01.
- Conferir que abrir uma campanha histórica continua usando o formato legado, sem converter a faixa em data e sem alterar o hash causal.

## VID-04 — Representar parentesco e predisposições herdadas

### Automatizar depois

- **B** given a suppressed civil birthday when a parental role begins on the next valid day then adulthood starts on that day — `parentAgeFailure` (`packages/engine/src/village/family-graph.ts`)
- **B** given a birth during a campaign when VID-05 extends the family then existing receipts and previous care assignments stay unchanged — integração de VID-05 com `VillageFamily`
- **B** given a deceased carer when VID-06 closes the assignment then the child keeps the earlier care history and known parents — integração de VID-06 com `recordFamilyEvents`

### Verificar à mão

- Repetir `node scripts/eval/village-family.ts` após mudar o perfil de idade ou de variação e confrontar os recibos e o hash com o relatório da VID-04.

## LAR-02 — Simular saídas, encontros e retorno a casa

### Automatizar depois

- **A** given a visits document with unsorted stays, moves, meetings or attention when parsing then `INVALID_VISITS` or `INVALID_MEETING` names the list and the state is not normalized silently — `orderFailure`/`meetingBasicFailure` (`packages/engine/src/village/visits-check.ts`)
- **A** given the same event id in a stay and a move or meeting when checking then `EVENT_EXISTS` names the event — `eventIdsFailure` (`visits-check.ts`)
- **A** given a state whose move destination stay starts before `arriveAt` or whose origin presence continues after `departAt` then `NO_DESTINATION_STAY` or `NOT_AT_ORIGIN` names the move — `moveEndpointFailure` (`visits-check.ts`)
- **A** given a stay inside the unavailability interval of a move when checking then `AGENDA_CONFLICT` refuses the state — `transitStayFailure` (`visits-check.ts`)
- **A** given a move to a place absent from the destination entry list when planning then `ENTRY_DENIED` names the destination and the state is unchanged — `moveTargetFailure` (`visits-check.ts`)
- **A** given an invalid or unknown meeting id when recording memories then `UNKNOWN_MEETING` is returned and the archive is unchanged — `recordMeetingMemories` (`visits-memory.ts`)
- **A** given an archive operation failure when recording a meeting then `ARCHIVE_ERROR` carries the nested archive diagnosis and no state is published — `visits-memory.ts`
- **B** given a move with `unavailableSeconds` zero when querying presence then the resident changes place at the same instant without an absence interval — `moveEndpointFailure` (`visits-check.ts`)
- **B** given adjacent stays of one resident at the same place when covering a meeting then `presenceCovers` joins the intervals and accepts the meeting — `presenceCovers` (`visits-query.ts`)
- **B** given a meeting with empty attention or duplicated attention when planning then `INVALID_MEETING` names `attention` — `attentionValid` (`visits-check.ts`)
- **B** given a meeting request at a place authorized for each resident individually but not for all together when planning then `NO_COMMON_PLACE` names the requested place — `meetingPlaceFailure` (`visits-meeting-check.ts`)
- **B** given `commonMeetingOptions` with an unknown resident or an invalid window when querying then it returns an empty list — `commonMeetingOptions` (`visits-query.ts`)
- **B** given a stay overlapping the foundation initial occupancy of the same resident when planning then `AGENDA_CONFLICT` keeps the initial occupancy — `presenceOverlapFailure` (`visits-check.ts`)
- **B** given a place whose capacity is reached only inside a later part of the candidate interval when planning then `CAPACITY_EXCEEDED` reports the capacity and the count — `capacityFailure` (`visits-check.ts`)
- **B** given the same plan with moves and meetings inserted in reverse order when comparing then the canonical state and presence index are identical — `sortVisits` (`visits-common.ts`)
- **C** given a meeting recorded twice when calling `recordMeetingMemories` again then the archive receives a second occurrence; the caller keeps one recording per meeting — `recordMeetingMemories` (`visits-memory.ts`)
- **C** given `recordMeetingMemories` for a meeting whose attention includes a resident that left before the meeting when the state is somehow malformed then `NOT_PRESENT` refuses the state before creating a fact — `recordMeetingMemories` (`visits-memory.ts`)

### Verificar à mão

- Conferir que uma estadia nunca deriva autorização de residência, propriedade ou conhecimento de oferta e que `attention` continua explícita em todo encontro.
- Repetir `node scripts/eval/village-visits.ts` depois de mudar fundação, agenda ou encontros e comparar a recusa da porta fechada, a ausência em trânsito, os destinatários das lembranças e as interseções de lugar e horário com a observação registrada.
- Conferir que a projeção de um residente que saiu antes do segredo não contém o fato nem a notícia, enquanto os participantes contêm os dois.

## LAR-03 — Conectar o motor de conversas ao calendário

### Automatizar depois

- **A** given an urgency at the exact instant of the decision when advancing then no tick executes, all planned ticks are canceled and the body remainder is zero — `applyUrgency` / `runTicks` (`packages/engine/src/village/encounter-run.ts`)
- **A** given an urgency during the last pending tick when advancing then the earlier ticks stay applied, the last tick is canceled and the body remainder counts only its elapsed seconds — `runTicks` (`encounter-run.ts`)
- **A** given an urgency during a silence tick when advancing then the silence is interrupted and the next decision starts at the urgency instant — `runTicks` / `decideSilence` (`encounter-run.ts`, `encounter.ts`)
- **A** given an event exactly at the next decision instant when advancing then it stays in `remaining` and is applied by the next advance — `passTickEvents` / `advanceEncounter` (`encounter-run.ts`, `encounter-advance.ts`)
- **A** given an external event after an interruption when the next decision and advance run then the same event is applied once and never interrupts the new act — `freshEvents` / `advanceEncounter` (`encounter-support.ts`)
- **A** given an arrival at the same instant as an urgency when advancing then the arrival is still recorded once after the interruption — `sameInstantAfter` (`encounter-run.ts`)
- **A** given two different event contents with the same id when advancing then the second content is `EVENT_CONFLICT` and the archive keeps the first fact — `freshEvents` (`encounter-support.ts`)
- **A** given a `FRAGMENT` or `SEEN` listener when recording the act then its private copy keeps its perspective and the archive fact carries the author, the hearer and the listener count — `recordEncounterAct` (`encounter-archive.ts`)
- **A** given an archive operation failure during a decision or a tick when advancing then `ARCHIVE_ERROR` is returned and no continuation is published — `decideAct` / `recordExits` (`encounter.ts`, `encounter-run.ts`)
- **A** given a scene whose character ids are unsorted, not starting at zero, at a non-zero tick or with an awaited player when opening then `INVALID_CAST` or `INVALID_ENCOUNTER` leaves the input untouched — `validateScene` / `openEncounter` (`encounter.ts`)
- **A** given a visits state with an invalid meeting or foundation when projecting then `VISITS_ERROR` carries the nested LAR-02 error — `checkedMeeting` (`encounter-projection.ts`)
- **A** given an invalid extra field or a duplicated conflict in external raw events when parsing then `INVALID_EVENT` names the path and no event is applied — `parseEncounterExternalEvents` (`encounter-schema.ts`)
- **B** given two interruptions on the same encounter when advancing then the body remainders add without repeating a tick and `executedTicks` stays exact — `applyUrgency` / `finalize` (`encounter-run.ts`)
- **B** given a `CHARGE` event when projecting the archive for another resident then the payment stays private to the charged resident — `recordEncounterExternal` (`encounter-archive.ts`)
- **B** given a silent decision when projecting the archive then every attention resident reads the observation and no observer does — `recordEncounterSilence` (`encounter-archive.ts`)
- **B** given a departing character when projecting the archive then the exit fact is readable by the leaving resident and the attention — `recordEncounterExit` (`encounter-archive.ts`)
- **B** given a `SET_CONTROL` to `AUTO` while the player is awaited when deciding then the engine chooses the act at the same instant and no silence is emitted — `decideEncounter` / `beginStep` (`encounter.ts`, `scene/step.ts`)
- **B** given an invalid player act when deciding then `STEP_ERROR` carries `INVALID_ACT` and the continuation keeps its pending ticks — `decideEncounter` (`encounter.ts`)
- **B** given a forced draw sequence when the encounter advances without external events then the draws and the step hash match the legacy `step` for every act and silence — `parityRuns` / `advanceTicks` (`encounter-run.ts`, `scene/ticks.ts`)
- **B** given a cast overflow with a second meeting for the ninth resident when projecting both then the same resident appears in each cast and neither projection truncates the attention — `projectEncounterParticipants` (`encounter-projection.ts`)
- **C** given a stored continuation with an inconsistent `pending` or `nextInstant` when checking then `INVALID_ENCOUNTER` names the field — `checkEncounter` (`encounter.ts`)
- **C** given a JSON round trip of a continuation with applied events and facts when advancing again then the result is identical and no duplicate event or fact is added — `advanceEncounter` / `JSON` round trip (`encounter-advance.ts`)
- **C** given two encounters at different places when one is interrupted then the other keeps its own instant, pending ticks and archive — `openEncounter` / `advanceEncounter` (`encounter.ts`, `encounter-advance.ts`)
- **C** given a settlement rule at the same instant as an interruption when the village advances then the rule is processed once and the encounter does not alter the village balance — `villageDeadline` in the eval case (`scripts/eval/village-encounters.ts`)
- **C** given a long speech with a non-interrupting arrival in the middle when advancing then the arrival fact precedes the tick completion and no listener is added to the already emitted act — `passTickEvents` / `applyTick` (`encounter-run.ts`)

### Verificar à mão

- Conferir em revisão que presença, atenção e acesso continuam separados na projeção: o nono residente não é descartado, não vira ouvinte e pode atender a outro encontro.
- Repetir `node scripts/eval/village-encounters.ts` depois de mudar fundação, visitas, arquivo ou passos legados e comparar os ouvintes da emissão, a interrupção de 15 s em 7 s, a paridade e o vencimento em 25.207 s com a observação registrada.
- Conferir que um ato emitido antes da chegada do terceiro não aparece na projeção nem nas cópias privadas do entrante, enquanto o ouvinte da emissão continua vendo o fato.
- Conferir que o relógio interno da cena legada continua em ticks de cinco segundos e que o evento externo usa o instante absoluto da vila; o resto corporal guardado não desloca a agenda nem o vencimento.
- Conferir que nenhum estado de encontro é persistido em arquivo, rota ou campanha nesta etapa e que o adaptador não chama modelo, relógio, rede nem sorteio fora do motor.

## ARQ-04 — Abrir ramos independentes da mesma campanha

- Medir clonagem e cópia integral no mesmo corte longo e nas duas populações do piloto.
- Ensaiar falta de espaço e interrupção do processo entre a verificação e a renomeação.
- No navegador, alternar a consulta de dois observadores em ramos com a mesma chave de choque.
- Em ENT-01, restaurar um ramo a partir de cópia em outro volume e preservar a pasta de origem.

## LAR-05 — Separar propriedade, uso, posse e moradia

### Automatizar depois

- **A** given a move to a house with no title among the movers and no DWELLING use right for the principal when moving then MOVE_NOT_AUTHORIZED names the target chain and the state stays — `moveAuthorizationFailure` (`packages/engine/src/village/housing-occupancy.ts`)
- **A** given a dependent who is not a direct child or currently lives elsewhere when moving then INVALID_DEPENDENT refuses without effect — `moveDependentsFailure` / `moverOccupancy`
- **A** given unsorted or repeated dependents or a move to the current house when moving then INVALID_INPUT keeps the state — `moveDependentsFailure` / `moverOccupancy`
- **A** given a grant with empty, repeated or non-contract end causes, a self grant or a scope invalid for the kind when granting then INVALID_INPUT creates no right — `grantIdentityFailure` / `grantPeriodFailure` / `grantCausesFailure` (`housing-rights.ts`)
- **A** given a fact id already used by a transition when recording a notice then FACT_EXISTS keeps the state — `noticeInputFailure`
- **A** given an unknown transition or right as notice subject or a malformed learned instant when recording then UNKNOWN_TRANSITION, UNKNOWN_RIGHT or INVALID_INPUT leaves the rights intact — `noticeInputFailure`
- **A** given a handcrafted housing state with a right ending by a fact outside transitions, two creators of the same right, or a transition whose residents list does not match its rights when checking then a typed INVALID_HOUSING or INVALID_RIGHT names the field — `checkHousingTransitions` / `checkHousingEndReferences` (`housing-check-records.ts`)
- **A** given a handcrafted state with one resident occupying two places or with two occupancy rights starting over capacity when checking then OCCUPANCY_CONFLICT or CAPACITY_EXCEEDED carries the chain — `checkVillageHousing` (`housing-check.ts`)
- **A** given a transition or notice list out of fact order or a notice reusing a transition fact in a handcrafted state when parsing then INVALID_HOUSING refuses the document — `checkHousingNotices` / `parseVillageHousing`
- **B** given two households sharing one home when opening or transferring then title exclusivity and occupancy capacity still hold across households — `checkVillageHousing`
- **B** given a principal moving with a direct child while the other parent stays when moving then only the listed movers move and the other parent keeps occupancy — `moveWithDependents`
- **B** given a resident leaving voluntarily while a child stays when exiting then the child keeps occupancy and the alternatives update — `exitHousing` / `housingSituation`
- **B** given a move whose effective date is exactly a title transfer date when moving then authorization reads the title holder active at that instant — `moveAuthorizationFailure`
- **B** given a sale that ends a POSSESSION right whose contract allows TRANSFER when selling then only that possession ends and occupancy stays — `endingRequestFailure` / `applyTransfer`
- **B** given a sale of an empty house without a title holder when transferring then TRANSFER_NOT_AUTHORIZED carries an empty chain and no title is created — `transferHousingTitle`
- **B** given an eviction of an occupant who also holds a USE right at the house when the holder evicts then only occupancy ends and the use persists — `evictResident`
- **B** given a notice learned before the effective date of a right when recording it then the learned date is kept and validity is unchanged — `recordHousingNotice` / `rightsAt`
- **B** given a cost for the workshop or unordered costs in the opening when opening housing then INVALID_HOUSING_OPENING keeps the foundation untouched — `checkHousingOpening`
- **C** given a place with title, use, possession and occupancy rights when an error names the chain then the order is kind (title, use, possession, occupancy) and id — `chainIdsOf` / `rightsChainOfPlace`
- **C** given a state after every transition kind when serializing and parsing then ids, ends, notices and order are preserved — `parseVillageHousing`
- **C** given queries with unknown resident, place, right, transition or an inverted period then null or empty lists are returned without throwing — `housing-query.ts`
- **C** given ARQ-04 persistence and snapshot restore when reading the housing registry then ids, transitions and notices are preserved by version — future ARQ-04 integration

### Verificar à mão

- Conferir em revisão que nenhuma operação encerra direito fora de `endCauses` e que uma transferência nunca encerra um direito `OCCUPANCY`; a cadeia do erro deve listar título, uso, posse e ocupação na ordem declarada.
- Conferir que vender, expulsar, sair ou mudar não remove nenhum morador do registro de identidades e que a situação do expulso continua observável com alternativas de capacidade livre.
- Repetir `node scripts/eval/village-housing.ts` depois de qualquer mudança no esquema, na fundação ou nas regras e comparar a cadeia da recusa, o titular, os ocupantes, as alternativas e as contagens de período com a observação registrada.
- Conferir que notícias em datas diferentes da data de efeito não alteram titularidade nem vigência, e que custos declarados não geram pagamento, dívida ou mudança no livro de LAR-04.
- Conferir que convite é um `USE` `DWELLING` e que mudança de moradia não concede entrada (`allowed`) nem presença (LAR-02); ao ligar LAR-06 e LAR-07, verificar a autorização do destino e a ligação explícita com a renda.

## LAR-06 — Disputar tempo entre jornada, descanso e lazer

### Automatizar se a integração exigir

- **B** given a resident with two jobs at the same score when their priorities change then the lower fact id breaks the tie until a preference changes — `allocateVillageDay`
- **B** given alternating urgent arrivals when the queue stays open then the trace distinguishes an emergency from uninterrupted eligible waiting — `runRoutineQueue`
- **C** given a rest crossing a calendar reform when clipping prior stays then the day still closes in village seconds — `allocateVillageDay`

### Verificar à mão

- Integrar a leitura de fome e fadiga com VID-02 e medir quais escolhas passam a mudar durante o dia.
- Comparar reservas com e sem compromisso de um bloco quando o turno for cancelado ou perder acesso depois da concessão.
- Revisar com LAR-07 a distinção entre saldo disponível, renda por turno e obrigações vencidas.

## PSI-01 — Separar a história da memória dos moradores

### Automatizar depois

- **B** given two simultaneous receipts with conflicting claims when reading then both versions keep their delivery order — `indexVillageEpisodes` (`packages/engine/src/village/episodes.ts`)
- **B** given a series of fifty years of receipts when rebuilding an index after a checkpoint then each resident keeps exactly the same summaries as in the continuous run — `indexVillageEpisodes` (`episodes.ts`)
- **C** given different importance inputs for siblings who witnessed the same act when reading after a year then their fading follows their own half-lives — `indexVillageEpisodes` (`episodes.ts`)

## PSI-02 — Revisar crenças, rumores e correções

### Automatizar depois

- **B** given two opposite updates with different days of retention when the latest version fades first then the superseded account does not return — `indexVillageClaims` (`packages/engine/src/village/claims.ts`)
- **B** given a teller who forgot a citation before the next encounter when passing the message then its attributed source remains unknown — `indexVillageClaims` (`claims.ts`)
- **C** given a family with different arrival times and interrupted work when replaying the 96 E1 combinations then only delivered corrections change beliefs while payment order remains fixed — integração com LAR-07.

## LAR-07 — Demonstrar o primeiro mês de autonomia

### Automatizar se a integração exigir

- **B** given the same household after renegotiation when reopening its ledger then the original due date survives the amendment — ECO-06 and `runMonth` (`scripts/eval/village-first-month.ts`)
- **C** given several independent foundations when a month elapses then the report separates gift frequencies by foundation and shock block — independent frequency study after VIL-07

## VID-02 — Integrar sono, alimentação, água e higiene

### Automatizar se a integração exigir

- **B** given two residents sharing the last ration when both request it at once then the household admits exactly one use.
- **B** given a birthday during sleep when the next task starts then its eligibility uses the updated position.
- **C** given an encounter during a personal interval when the clock returns to the village then only residual seconds reach the household counters.

### Verificar à mão

- Comparar o perfil 1 com uma amostra nova antes de alterar as taxas ou as quantidades de alívio.
- Integrar a assistência de VID-03 e conferir a origem dos minutos prestados antes de admitir consumo assistido.
- Conferir em PSI-03 que um alívio pontual não equivale à satisfação sustentada de uma necessidade.

## VID-03 — Modelar saúde funcional, lesões e recuperação

### Automatizar se a integração exigir

- **B** given an overnight schedule when daily support changes then only attendance in the new day can count toward its demand.
- **B** given a new helper link after moving house when earlier appointments are replayed then completed attendance stays with its original participants.
- **C** given a symptom observed in a group when news reaches another resident then the signal retains its source without acquiring a cause.

### Verificar à mão

- Comparar o teto de atendimento com mais dependentes e blocos desiguais antes de ampliar o cenário fechado.
- Verificar com VID-05 o replanejamento quando surge um dependente no mesmo dia.
- Verificar com VID-06 o cancelamento dos compromissos de um cuidador ausente sem apagar quem depende dele.

## PSI-03 — Fazer emoções e estresse persistirem pelo tempo certo

### Automatizar depois

- **B** given all ten catalogue entries when a campaign changes baselines under stress then their private causes expire independently — `advanceVillageEmotions` (`packages/engine/src/village/emotions.ts`)
- **B** given mixed body interruptions over a full year when comparing all activity boundaries then every weighted age equals the per-second reference — `advanceVillageEmotions` (`emotions.ts`)
- **C** given multiple residents simultaneously reporting tension when the observer leaves or loses access then the next opportunity follows the visibility policy — integração com os consumidores da projeção.

## PSI-04 — Formar traços a partir da infância e da convivência

### Automatizar depois

- **B** given years of alternating signals at both scale limits when changing caregivers then every actual step links to a fresh interval — `formVillageTraits` (`packages/engine/src/village/formation.ts`)
- **B** given siblings with an imputed birthday when a civil calendar changes then only the observed eighteenth anniversary ends the caregiver adjustment — `formVillageTraits` (`formation.ts`)
- **C** given a long private history when rebuilding fifty years then compare the cost per authorized receipt against an indexed projection of that same cut — `formVillageTraits` (`formation.ts`)

## ECO-01 — Distinguir lotes de bens únicos

### Automatizar na integração

- **B** given two generations of heirs when an estate is disputed then the same tool stays under custody until each assignment becomes effective — ECO-07 and ECO-08
- **C** given a damaged and an expired lot when a market quotes both then price changes preserve the physical quantities and condition — ECO-04

### Verificar à mão

- Conferir a contabilidade por titular em ECO-09 depois de introduzir oficinas com cotistas.

## VID-06 — Encerrar a vida e cancelar compromissos futuros

### Automatizar na integração

- **B** given two generations of dependents when the same household loses two caregivers then the new allocation names each uncovered minute — VID-07
- **B** given a disputed inheritance when a creditor also owns the dwelling then succession retains the separate roles and outstanding balance — ECO-08
- **C** given a finer time grid when two hazards exchange priority then the report identifies the first displaced event — revisão dos parâmetros de R09

## VID-05 — Acompanhar fertilidade, gestação, nascimento e cuidado

### Automatizar quando o coordenador exigir

- **B** given a second plan with a managed group move when a new caregiver joins the child then earlier absences remain attributable to the original interval.
- **B** given an unassigned dwelling when a later vacancy becomes available then a new right does not alter the initial shortage.
- **C** given independent opportunities across several generations when reconciling annual totals then the directed cases remain outside frequency estimates.

## ECO-02 — Converter trabalho e recursos em produção

### Automatizar na integração

- **B** given a workshop with several deferred wages when the till is empty then only enforceable claims enter payroll — ECO-03
- **B** given a partially processed lot when a second owner purchases it then the earlier work cannot be claimed twice — ECO-04
- **C** given a rotation of crops when one season closes then natural balances reconcile before renewal — ECO-09

### Verificar à mão

- Verificar a reconciliação da produção por recurso e por titular ao longo de dez anos em ECO-09.

## MEN-01 — Limitar o raciocínio sobre a mente alheia

### Automatizar na integração

- **B** given a private hypothesis with no new clue when extending a plan then no additional observation or real draw is consumed — coberto em [MEN-03](<../../packages/engine/src/village/outcomes.test.ts>) e [MEN-06](<../../scripts/eval/village-plans.test.ts>)
- **B** given repeated disclosures from a single teller when evaluating success then the private frequency remains separated from the rate of success — MEN-04
- **C** given several competing hypotheses when stress reduces the available search then the observed baseline and opportunity set survive — coberto em [MEN-03](<../../packages/engine/src/village/outcomes.test.ts>) e [MEN-04](<../../packages/engine/src/village/risk.test.ts>)

### Verificar à mão

- Medir no conjunto reservado a proporção de blefes suspeitos e alarmes falsos por familiaridade e acesso a pistas.

## PSI-08 — Reflexão privada e ruminação

### Automatizar na integração

- **B** given a private concern when a competing life project offers a different goal then only an authorized choice can redirect the plan — MEN-02
- **B** given an overlapping conversation when the resident has reserved a private minute then require a free interval before allocating another action — DIL-01
- **C** given a fifty-year clock when restoring long histories then measure receipt verification and the share of resident-days censored by the cap — VIL-07

### Verificar à mão

- Comparar por causa os retornos, a perda de tempo livre e a concentração de pedidos adiados após a meia-noite em rotinas realistas. Preservar o controle sintético de dez retornos ao boato.

## VID-07 — Fechamento e retomada entre gerações

### Automatizar na integração

- **B** given a pregnant traveller when a child is born in transit then the regional book preserves both identities — migração regional.
- **B** given several inherited care obligations when the estate is split then each pending responsibility retains its history — ECO-08.
- **C** given an autonomous population when a generation replaces its founders then annual exposures match every residence and interruption — VIL-07.

## ECO-04 — Formar preços em mercados locais

### Automatizar na integração

- **B** given competing plans for wages and grain when both settle at a day boundary then the coordinator closes the prior commitments once before opening another round — ECO-03 and `runVillageMarket`
- **B** given a household whose representative moves when a new market opens then eligibility follows the latest authorized household revision — LAR-05 and ECO-05
- **C** given a full year with days of missing quotes when aggregating prices then the series preserves days with zero trades separately — ECO-09

## ECO-03 — Contratar pessoas e remunerar trabalho

### Automatizar na integração

- **B** given an outstanding wage when the worker dies then the estate reconciles that work exactly once — VID-06 and ECO-07
- **B** given arrears from a previous payday when cash arrives then collections preserve the original service and payment ids — ECO-05 and ECO-09
- **C** given several linked units when profits are distributed then wages and household transfers are counted separately — ECO-09

### Verificar à mão

- Confirmar os saldos por conta e recurso na reconciliação anual com remuneração atrasada.

## PSI-05 — Atribuir valor pessoal a pessoas, coisas e ideais

### Automatizar na integração

- **B** given a shared rented home when purchase becomes affordable then shelter stays credited once and privacy can change — PSI-06 e ECO-05
- **B** given a joint walk when the partner declines then the social benefit is unavailable and the time cost is recomputed — PSI-07
- **C** given two promises linked to one option when a plan breaks both then each independent obligation has its own receipt — MEN-02 e DIL-01

## VIL-01 — Fundar uma população por parâmetros explícitos

### Automatizar na integração

- **B** given two namesakes when selecting one in the inspector then the selected resident and private view share the same id — OBSERV-01
- **B** given a newborn on a restored branch when comparing scenarios then the whole family stays in its founding evaluation block — VIL-03
- **C** given several household sizes when comparing a half century then the peak and person-seconds reconcile across annual checkpoints — VIL-05

## PSI-06 — Transformar necessidades em desejos de moradia e posses

### Automatizar na integração

- **B** given an expiring credit line when executing a previously affordable purchase then check the credit at the actual contracting instant — ECO-05
- **C** given a long personal history when restoring daily goals then measure receipt reconstruction and deferred project latency — VIL-07

### Verificar à mão

- Comparar por morador as mudanças de prioridade ao longo da infância e de transições de moradia sem atribuir prestígio a riqueza não percebida.

## PSI-07 — Dar preferências, amizades e custo ao lazer

### Automatizar na integração

- **B** given two proposed tickets on one household account when the family can authorize only one then the adopted draft pays once for its named participant — ECO-05
- **B** given a pending activity when a new emergency preempts it then the coordinator withholds the completion receipt and revises the draft — MEN-02
- **C** given many years of hobbies when replaying from a verified cutoff then accumulated practice, partial minutes and current tastes match a full replay — VIL-07

## OBSERV-01 — Criar e acompanhar uma vila no navegador

### Automatizar na integração

- **B** given a restored campaign with a private branch when switching scope then no projection from the original leaks into the panel — OBSERV-02
- **B** given a cancellation during an economic transfer when recovering then the latest atomic balance matches the visible date — VIL-04
- **C** given a screen reader at high magnification when a long campaign runs then manual navigation keeps the selected heading in view — OBSERV-03

## VIL-02 — Contatos e compromissos ativos

### Automatizar na integração

- **B** given a busy year when all families fill a square then rebuilding the index contributes a separately reported cost per decision — VIL-03
- **B** given a saved campaign when restoring after a cancelled debt then the first reminder matches the uninterrupted branch — VIL-04
- **C** given an inspector on another resident when refreshing the village then a private source cannot change its perspective or the active schedule — OBSERV-02

## ECO-05 — Disputar orçamento entre moradia, consumo e lazer

### Automatizar na integração

- **B** given a successor in another dwelling when a household splits then each benefit and each remaining installment follow the confirmed rights — ECO-07
- **B** given generated households sharing a supplier when a year closes then delivered servings and payments match the stock and cash of each holder — VIL-03
- **C** given ten annual reports when two creditor balances are swapped then reconciliation detects both mismatches even if aggregate currency is unchanged — ECO-09

## MEN-02 — Organizar projetos de vida e objetivos conflitantes

### Automatizar na integração

- **B** given two residents sharing a cap when both adopt a draft then the household authorizes only commitments it can fund — ECO-05
- **C** given a long series of partial services when replaying many years then compare every interruption, remaining fraction and review against the full diary — VIL-07

### Verificar à mão

- Comparar uma vocação adiada por uma obrigação de cuidado e uma pausa por escolha livre. Verificar se o motivo perceptível e o custo de esperar ficam claros ao leitor.

## ENT-01 — Cópia e recuperação de campanhas

### Automatizar na integração

- **B** given a campaign with a newer calendar profile when a compatible reader is added then both media retain their original draw receipts — VIL-04
- **B** given an interrupted copy on a disposable volume when the machine restarts then an operator can distinguish unconfirmed files from a recoverable campaign — ENT-04

### Verificar à mão

- Restaurar em outro volume local e verificar as permissões de acesso com a conta de uso real antes de mudar o `DATA_DIR`. Trabalhar apenas com campanhas sintéticas.

## VIL-03 — Medir o piloto de um ano e congelar orçamento

### Automatizar na integração

- **B** given a thriving generation when opening a decade-old revision then compare its agenda and next draw after migration — VIL-05
- **B** given an unavailable reader when advancing through a crisis then retain all settlements and measurements — VIL-05
- **C** given separately reserved foundations when estimating restore tails then keep the full denominator of 59 independent attempts — VIL-07

### Verificar à mão

- Comparar o mesmo perfil em SSD interno identificado e em equipamento portátil. Registrar pressão de memória, cache, alimentação e versão do navegador.

## DIL-01 — Resolver o significado de uma conversa sem palavras

### Automatizar na integração

- **B** given a promise understood by both parties when a receipt is delivered twice then each relationship accrues trust at most once — coberto em [DIL-02](<../../packages/engine/src/village/relationships.test.ts>)
- **B** given the same financial terms in two meetings when the loan is renegotiated then only the matched revision changes the obligation — ECO-06
- **C** given a signed agreement and a silent observer when rendering an account years later then the narration stays within the witness's remembered fields — OBSERV-02

## MEN-03 — Imaginar futuros com conhecimento incompleto

### Automatizar na integração

- **B** given equal expected values with different losses when adding risk tolerance then the two terminal distributions remain distinct — coberto em [MEN-04](<../../packages/engine/src/village/risk.test.ts>)
- **B** given an interrupted real plan when a new personal receipt discredits the next step then release its commitments before changing the goal — coberto em [MEN-06](<../../packages/engine/src/village/plans.test.ts>)
- **C** given held-out action sequences when deeper planning is available then compare regret, abandoned proposals and time with the short recipe — [controle sintético de MEN-06](<../evaluation/2026-12-22-men-06-village-plans.md>) e reserva em VIL-07

## MEN-04 — Ponderar ganho, risco, coragem e estresse

### Automatizar na integração

- **B** given a moral objection and an unavailable act when an emergency increases the stakes then only the eligible comparison can change — coberto em [MEN-05](<../../packages/engine/src/village/principles.test.ts>)
- **B** given a disappointed proposal with a personal receipt when the same plan is retried then experience increases once and the next occasion has a fresh draw address — coberto em [MEN-06](<../../packages/engine/src/village/plans.test.ts>)
- **C** given a change of task or technique when recalling personal trials then only outcomes from comparable attempts enter the new estimate — [técnicas separadas em MEN-07](<../../packages/engine/src/village/skills.test.ts>) e ligação com as previsões de produção em TEC-01
- **C** given held-out mission outcomes when comparing private forecasts and confidence then report calibration by exposure and context — VIL-07

### Verificar à mão

- Conferir se o leitor identifica o custo de esperar, o risco para um bem
  e o ganho do dependente sem consultar o diagnóstico de outra pessoa.

## ECO-06 — Ligar promessas financeiras a crédito e inadimplência

### Automatizar na integração

- **B** given a rescheduled installment and an active pledge when the debtor dies then the estate retains the latest rights, the original obligation and the dated arrears — ECO-07 e ECO-08
- **B** given an outstanding debt and a new household representative when a revision arrives then only the authorized signatory may grant it — POD-01
- **C** given a taxable fee partially forgiven when collecting public revenue then only the declared tax base enters the treasury once — POD-03

### Verificar à mão

- Conferir a diferença entre atraso, notícia de pagamento e baixa efetiva
  na perspectiva de um vizinho sem acesso ao livro do credor.

## MEN-06 — Montar e revisar planos por ações conhecidas

### Automatizar na integração

- **B** given partially observed tuition when the apprentice recognizes only one prerequisite then no other step is learned privately — coberto em [MEN-07](<../../packages/engine/src/village/skills.test.ts>)
- **C** given competing learned routes when a tool changes lawful owner then the current rights decide admission without revealing the alternative route — ECO-07
- **C** given held-out testimony and personal trials when comparing planning depth then report opportunity loss, interruptions and elapsed cost by exposure — VIL-07

### Verificar à mão

- Conferir se uma pessoa identifica o custo pago, a reserva devolvida
  e a razão do último abandono sem consultar o estado de outra pessoa.

## MEN-05 — Permitir ruptura excepcional de princípios

### Automatizar na integração

- **B** given a rejected repair when meeting again after a long absence then the listener controls renewed contact independently of the author's remorse — coberto em [DIL-02](<../../packages/engine/src/village/relationships.test.ts>)
- **B** given an accepted proposal of compensation when a later payment settles the debt then neither trust nor forgiveness is automatic and settlement has one effect — compensação pessoal coberta em [DIL-02](<../../packages/engine/src/village/relationships.test.ts>), crédito em ECO-06
- **C** given independent held-out promises across cohorts when varying the durable conviction change then compare future violation rates at equivalent opportunities — VIL-07

### Verificar à mão

- Comparar um pedido de reparação recusado e uma resposta ainda
  desconhecida sem consultar o histórico privado do interlocutor.

## DIL-02 — Sustentar confiança, conflito e reparação no tempo

### Automatizar na integração

- **B** given otherwise identical histories when a late reminder lacks personal support then a present choice and its alternatives remain unchanged — DIL-03
- **B** given a renegotiated loan and a personal promise when only one bears the repayment reference then only that obligation can close — ECO-06
- **C** given different contact histories across cohorts when a custom favors reconciliation then the injured party still controls consent — controle bilateral coberto em [CUL-01](<../../packages/engine/src/village/customs.test.ts>), comparação entre coortes em VIL-04

### Verificar à mão

- Comparar recusa, perdão e quitação após um reencontro sem consultar o
  diagnóstico privado do autor ou a versão de outra testemunha.

## MEN-07 — Transmitir estratégias e conhecimentos entre gerações

### Automatizar na integração

- **B** given a visible customary gesture when the learner complies under pressure then no private endorsement follows from technical mastery — coberto em [CUL-01](<../../packages/engine/src/village/customs.test.ts>)
- **B** given a successful sample when a household sells its next production then book the new output and charge the recipe once — TEC-01
- **C** given a remnant workshop record after migration when one resident regains access then measure recovery by exposure and practice — VIL-04

### Verificar à mão

- Conferir se um leitor consegue distinguir o que a pessoa viu,
  o que entendeu e o que repetiu, sem ler a avaliação privada do mestre.

## CUL-01 — Transmitir e contestar costumes

- **B** given a contested obligation when a delegate loses office then the right to enforce and the memory of a threat remain distinct — POD-01
- **C** given several changes of caregivers when a couple discusses forming a household then social approval still cannot substitute for either person's consent — CUL-02
- **C** given two cohorts with different exposures when one gesture disappears then compare retention by opportunity and practice without imposing a frequency target — VIL-04
