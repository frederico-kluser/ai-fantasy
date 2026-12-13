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

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

## SOC-06 — Personalidade que muda e continuidade entre fatias

### Automatizar depois

_(a preencher pela tarefa)_

### Verificar à mão

_(a preencher pela tarefa)_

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
- **A** (parte 2) given a reading with act confidence 6500 when rendering the input then the confirmation tag appears — `apps/web/src/scene/player-input/`
- **A** (parte 2) E2E flow 3: given a confident fake reading when sending then the act goes straight to the engine; given a doubtful one then the tag appears and the player corrects it — `e2e/`
- **A** (parte 2) given a `MENU` answer when sending then the act menu opens with the message and no act reaches the engine — `apps/web/src/scene/player-input/`
- **A** (parte 2) given a `DESTINATION` gap when sending then the interface asks for the cell on the map before the act goes to the engine — `apps/web/src/scene/player-input/`
- **A** (parte 2) given a line read when the turn is recorded then the call record, the reading and any correction go to the session record — registro da sessão
- **B** (parte 2) given a `TOPIC` gap when the tag shows then the player picks the topic — `apps/web/src/scene/player-input/`
- **B** (parte 2) given `503 AI_KEY_MISSING` when sending then the interface says to set the key and offers the menu — `apps/web/src/scene/player-input/`
- **B** (parte 2) given the built site when searching its files then neither the key nor the decisions URL is in them — `apps/web/dist`

### Verificar à mão

- Rodar `npm run smoke:live` com a chave depois de mudar um prompt, o `PROMPT_VERSION` ou o modelo do SOM, e comparar com a tabela da [integração de IA](<../architecture/ai-integration.md>), seção 8.1.
- Regravar as gravações de contrato com `npm run smoke:live -- --record`, rodar `npx prettier --write packages/ai/test/recordings` e conferir que o teste de contrato passa e que nenhum arquivo tem a chave.
- (parte 2) Escrever falas no site com a chave real e conferir a etiqueta "entendido como", a correção e o menu de atos quando o SOM falha.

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
