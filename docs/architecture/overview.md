# Arquitetura

**Arquitetura vigente do motor nativo.** Consulte o [ADR 0090](<adr/0090-native-gpu-engine.md>) e o [contrato da biblioteca](<../../ROADMAP.md#contrato-público-proposto>). A descrição a seguir corresponde ao protótipo disponível durante a migração.

> **v1 — 2026-11-09.** Como o código do AI Fantasy se organiza. O que o produto faz está em
> [`docs/product.md`](<../product.md>); as regras do motor, no
> [modelo de simulação](<simulation-model.md>). Decisões estruturais nos ADRs 0013–0021.

## 1. Visão em uma tela

```mermaid
flowchart LR
    subgraph NAV["Navegador"]
        UI["apps/web: playground, cena, inspetor, avaliação, sessões"]
        WK["Web Worker: packages/engine (núcleo puro)"]
    end
    subgraph SRV["Servidor local em 127.0.0.1 (apps/server)"]
        SOM["/api/som"]
        TXT["/api/text"]
        SES["/api/sessions"]
        AI["packages/ai: portas, prompts, validação, adaptadores"]
    end
    OR["OpenRouter"]
    DATA[("data/: campanhas e sessões, fora do git")]
    UI <-->|"entradas e eventos"| WK
    UI -->|"fala do jogador, premissa"| SOM
    UI -->|"pacote de encenação"| TXT
    UI -->|"salvar, carregar, replay"| SES
    SOM --> AI
    TXT --> AI
    AI -->|"HTTPS, chave do .env"| OR
    SES --> DATA
```

## 2. Pacotes e regras de dependência

O repositório é um monorepo TypeScript (workspaces do npm).

```text
ai-fantasy/
├── packages/
│   ├── engine/   núcleo puro e determinístico: domínio, presets, sorteio, regras, passo, replay
│   └── ai/       portas do SOM e do texto, prompts, validação, falas prontas (puro)
│                 + adaptadores do OpenRouter (só no servidor)
├── apps/
│   ├── server/   servidor local (Node 24): /api/som, /api/text, /api/sessions; guarda a chave
│   └── web/      site (React + Vite)
├── data/         campanhas e sessões gravadas (git-ignored)
└── docs/
```

| Pacote | Pode depender de | Não pode |
| --- | --- | --- |
| `packages/engine` | nada interno | I/O, DOM, APIs do Node, rede, relógio, `Math.random`, números quebrados no estado |
| `packages/ai` (parte pura) | `engine` (tipos e presets) | rede, DOM |
| `packages/ai` (adaptadores) | parte pura, `fetch` | ser importado pelo `web` |
| `apps/server` | `ai`, `engine` (tipos) | servir em outro endereço que não `127.0.0.1` |
| `apps/web` | `engine`, `ai` (parte pura) | chamar o OpenRouter, guardar a chave |

As regras são verificadas por lint (restrição de imports) e por um teste que falha se o motor
importar algo proibido.

## 3. O núcleo (`packages/engine`)

### 3.1 Módulos

| Módulo | Responsabilidade | Especificação |
| --- | --- | --- |
| `domain` | tipos, ids, aritmética em bp, versões | simulação §2 |
| `rng` | PRNG por stream, sorteio sem viés, registro, forçar caminho | simulação §15 |
| `time` | ticks, relógio, fases do dia, luz e alcance visual | simulação §2, §3.2 |
| `space` | grade, células cobertas e saídas, distância, linha de visão, audição, caminhos, movimento | simulação §3.1, §8.1, §8.2 |
| `presets` | catálogos e validação | [presets](<presets.md>) |
| `character` | camadas de status, traços, aptidões, associações | simulação §4, §5 |
| `context` | ameaça, presença, clima, horário | simulação §6 |
| `signals` | emissão, percepção e interpretação de sinais | simulação §7 |
| `acts` | catálogo, quem ouve, interpretação, avaliação, pedidos | [atos de conversa](<dialogue-acts.md>) |
| `decision` | utilidade, precedência de Maslow, escolha | simulação §10 |
| `turns` | vontade de agir, silêncio, interrupção, saída, fim | simulação §11 |
| `memory` | fatos, cópias, perspectiva, fidelidade, memórias marcantes | simulação §12 |
| `personality` | tendências e cristalização | simulação §13 |
| `generation` | elenco e laços a partir de presets | [presets](<presets.md>) |
| `scene` | criação da cena, o passo do motor, entradas e eventos | simulação §16 |
| `session` | hash, registro JSONL, replay e ramificação | simulação §15 |
| `continuity` | regras entre uma fatia e outra | simulação §14 |

### 3.2 API pública

O motor valida o setup, as entradas, a campanha e o registro por esquema. Os erros esperados
voltam como valor (`Result`).

```ts
// primeira fatia: elenco gerado (seed do elenco) e cena (seed da cena)
createScene(presets: Presets, setup: unknown): Result<SceneCreation, SceneError>; // estado do tick 0, sorteios e hash
// fatias seguintes: os mesmos personagens, com a história levada adiante
createSlice(presets: Presets, campaign: unknown, setup: unknown, sceneSeed: number): Result<SliceCreation, SceneError>;
step(state: SceneState, input?: EngineInput | null): Result<StepResult, StepError>;
endSlice(state: SceneState, gap: unknown): Result<CampaignState, ContinuityError>;
sceneHash(state: SceneState): string; // hash do estado dinâmico (tudo menos o mundo)

// sessão: o registro JSONL da seção 8
startSession(presets: Presets, setup: unknown): Result<Session, SceneError>;
startSliceSession(presets: Presets, campaign: unknown, setup: unknown, sceneSeed: number): Result<Session, SceneError>;
advanceSession(session: Session, input?: EngineInput | null): Result<SessionStep, StepError>;
recordAiCall(session: Session, role: "systemOne" | "textModel", call: object): Session;
serializeSessionLog(log: SessionLog): string;
parseSessionLog(text: string): Result<SessionLog, LogError>; // linha malformada: volta o número dela
replay(presets: Presets, log: SessionLog): Result<Session, ReplayError>; // hash conferido a cada passo
fork(presets: Presets, log: SessionLog, at: number): Result<Session, ReplayError>; // replay até o passo `at`

type TimeGap = { hours: number; together: number[][] }; // horas inteiras e grupos de ids

type EngineInput =
  | { kind: "PLAYER_ACT"; act: ActLabel }          // ato confirmado do jogador
  | { kind: "TAKE_TURN"; characterId: CharacterId } // o jogador toma a vez
  | { kind: "SET_CONTROL"; characterId: CharacterId; mode: "MANUAL" | "AUTO" } // só o personagem do jogador; NPCs são sempre AUTO
  | { kind: "FORCE_DRAW"; selector: DrawSelector; outcome: number }
  | { kind: "SET_DRAW_MODE"; mode: "NORMAL" | "MOST_LIKELY" };

interface StepResult {
  state: SceneState;
  events: EngineEvent[];   // ActResolved, SignalPerceived, StatusChanged, Silence, CharacterLeft, SceneEnded, RenderRequested
  draws: DrawRecord[];     // os sorteios do passo, em ordem (simulação §15)
  awaiting: { kind: "PLAYER_ACT"; characterId: CharacterId } | null;
  ended: boolean;
  hash: string;            // sceneHash do estado depois do passo
}

type StepError =
  | { code: "SCENE_ENDED" }
  | { code: "NOT_AWAITING" }                              // PLAYER_ACT sem o motor esperar o jogador
  | { code: "NOT_THE_PLAYER"; characterId: CharacterId } // TAKE_TURN ou SET_CONTROL de outro personagem
  | { code: "INVALID_ACT"; error: ActError };            // o ato do jogador não vale aqui
```

Os eventos levam só dados simbólicos (simulação §16, "Detalhes do passo"):

```ts
interface ActResolved {
  kind: "ActResolved"; tick: number; fact: FactId; author: CharacterId; label: ActLabel;
  band: OutcomeBand | null;  // a faixa de um pedido respondido
  ticks: number;             // o custo do ato
  interruption: boolean;
  listeners: { id: CharacterId; perspective: ActPerspective; tone: ToneId | null }[]; // o tom lido, só DIRECT
}
interface StatusChanged {    // um por personagem com deltas, em ordem de id
  kind: "StatusChanged"; tick: number; character: CharacterId; fact: FactId;
  cause: "ACT" | "IGNORED"; deltas: StateDelta[];
}
interface Silence { kind: "Silence"; tick: number; silentTicks: number }
interface CharacterLeft { kind: "CharacterLeft"; tick: number; character: CharacterId; cell: number }
interface SceneEnded { kind: "SceneEnded"; tick: number; reason: "ALONE" | "SILENCE" }
interface RenderRequested {  // um por ato de fala: o que o pacote de encenação (IA §5.1) precisa do motor
  kind: "RenderRequested"; tick: number; fact: FactId; speaker: CharacterId; label: ActLabel;
  band: OutcomeBand | null;
  listeners: { id: CharacterId; perspective: ActPerspective }[];
  knownFacts: { fact: FactId; perspective: Perspective; fidelity: Bp; offenders: CharacterId[] }[]; // até 12
}
```

O evento `SignalPerceived` (simulação §7, SOC-02) tem a forma:

```ts
interface SignalPerceived {
  kind: "SignalPerceived";
  tick: number;
  observer: CharacterId;   // quem notou
  emitter: CharacterId;    // de quem é o sinal
  signal: SignalId;        // tremor, blush…
  channel: "VISUAL" | "VOCAL";
  trueCause: SignalCauseId;        // a causa verdadeira, para o inspetor
  interpretedCause: SignalCauseId; // o que o observador leu; pode estar errado
}
```

`step` resolve um ponto de decisão por chamada, na ordem da simulação §16. Se o personagem do
jogador em `MANUAL` precisar agir, devolve `awaiting` e não avança mais até receber `PLAYER_ACT`
ou até o jogador passar o personagem para `AUTO` (o mundo espera): enquanto espera, as outras
entradas só mudam o estado. `SliceSetup` escolhe lugar, horário, clima, posições e estados do dia.
`participants` recebe os ids dos personagens da campanha, com o elenco inteiro como padrão.
`positions` e `dayStates` usam os ids como índices. `endSlice` aplica o intervalo e devolve o
documento que `campaignSchema` valida na reabertura. O documento inclui o estado persistente de
quem saiu ou ficou fora da fatia.

## 4. Pacote de IA (`packages/ai`)

- **Portas:** `SystemOnePort` (`decide`: uma chamada de até 16 perguntas) e `TextModelPort`
  (`renderLine`), assíncronas, com `Result` de falha tipada e o uso de cada chamada (modelo
  resolvido, tokens, custo e tempo). Sobre a porta, funções puras montam as chamadas
  (`buildPlayerLineCall`, `buildSceneCall`, `buildCharacterCalls`, `buildBondCalls`) e leem as
  respostas (`readPlayerLine` = montar, perguntar, validar e ler o ato candidato).
- **Parte pura:** construção das perguntas do SOM e do pacote de encenação, conversão de
  probabilidades para bp, validação das respostas, falas prontas por ato e tom, falsos
  determinísticos das duas portas.
- **Adaptadores:** cliente do OpenRouter para decisões e para chat, com tempo máximo, novas
  tentativas e telemetria. Só o servidor importa.

Contratos em [integração de IA](<ai-integration.md>).

## 5. Servidor local (`apps/server`)

| Rota | Faz |
| --- | --- |
| `POST /api/som/player-line` | lê a fala do jogador e devolve o ato provável com confiança |
| `POST /api/som/premise` | mapeia premissa e linhas de personagem para presets |
| `POST /api/text/render` | encena um ato resolvido e devolve fala e gesto, origem, tentativas, custo e a marca de teto |
| `GET /api/sessions/campaigns` | lista as campanhas gravadas e as fatias de cada uma |
| `GET`, `PUT /api/sessions/campaigns/:campaignId` | lê e grava a campanha (`campaign.json`) |
| `GET`, `PUT /api/sessions/campaigns/:campaignId/slices/:sliceId` | lê e grava uma fatia (JSONL) |
| `GET /api/village/campaigns/:campaignId` | lê o ponteiro e os resumos das revisões da vila |
| `PUT /api/village/campaigns/:campaignId/blocks/:digest` | envia um bloco canônico (JSON ou gzip) com digest e tamanho verificados |
| `POST /api/village/campaigns/:campaignId/revisions` | confirma uma revisão com `expectedRevision` e recibo idempotente |
| `GET /api/village/campaigns/:campaignId/revisions/:revision` | lê a cadeia completa de manifestos até a revisão |
| `GET /api/village/campaigns/:campaignId/blocks/:digest` | lê um bloco canônico |
| `GET /api/health` | `{ "status": "ok", "aiKeyConfigured": boolean }`: diz se há chave, sem revelá-la |
| `POST /api/evaluation/benchmark` | mede o passo na cena padrão de oito personagens e devolve a média e o p95 |

Escuta só em `127.0.0.1` (constante, não configurável) e só atende o próprio site (seção 10). Em
desenvolvimento, o Vite (`127.0.0.1:5173`) encaminha `/api` para o servidor; em uso normal, o
servidor entrega o site já compilado (`apps/web/dist`). `POST /api/som/player-line` existe desde
a AI-02 (seção 5.6); as outras rotas de IA chegam com as suas tarefas.

### 5.1 Sessões

Contrato da WEB-03 e da EVAL-01. Formatos, ids e gravação na seção 8.

| Pedido | Corpo | Resposta |
| --- | --- | --- |
| `GET /api/sessions/campaigns` | — | `200 { "campaigns": [{ "id": "…", "sliceIds": ["1", "2", "2-b"] }] }`, campanhas e fatias em ordem lexicográfica; só entram campanhas com `campaign.json` |
| `GET …/campaigns/:campaignId` | — | `200` com o `campaign.json` (`application/json; charset=utf-8`); `404` se não existe |
| `PUT …/campaigns/:campaignId` | `application/json`: objeto com `formatVersion` inteiro ≥ 1 | `204`; grava ou substitui a campanha; `409` se o arquivo continua em uso |
| `GET …/campaigns/:campaignId/slices/:sliceId` | — | `200` com os bytes gravados (`application/x-ndjson; charset=utf-8`); `404` se não existe |
| `PUT …/campaigns/:campaignId/slices/:sliceId` | `application/x-ndjson` (seção 8) | `204`; grava exatamente o que recebeu; `404` se a campanha não existe (ela é gravada antes das fatias); `409` se o arquivo continua em uso |

Id fora do padrão dá `400` antes de tocar no disco; corpo inválido, `400`; outro tipo de conteúdo,
`415`. Uma gravação cujo arquivo continua em uso depois de todas as novas tentativas (seção 8)
dá `409 SESSION_BUSY` e deixa o arquivo antigo como estava: o site pode tentar de novo. Não há
`DELETE` por enquanto.

### 5.2 Erros

Todo erro é JSON, `{ "error": { "code": "…", "message": "…" } }`, com o código estável para o site
e a mensagem em português para pessoas. A mensagem nunca repete o conteúdo do pedido.

| Status | `code` | Quando |
| --- | --- | --- |
| 400 | `INVALID_ID` | `campaignId` ou `sliceId` fora do padrão da seção 8 |
| 400 | `INVALID_BODY` | campanha, fatia ou fala do jogador inválida; JSON malformado ou vazio |
| 400 | `INVALID_STORAGE_BLOCK`, `INVALID_STORAGE_MANIFEST`, `INVALID_STORAGE_REQUEST`, `UNSUPPORTED_STORAGE_VERSION`, `STORAGE_BLOCK_UNCONFIRMED`, `STORAGE_MANIFEST_UNCONFIRMED`, `STORAGE_CLASS_REFUSED` | bloco, manifesto, classe ou pedido de armazenamento da vila inválido |
| 4xx | `REQUEST_REJECTED` | outro pedido recusado antes da rota (URL malformada, parâmetro longo demais…) |
| 400 | `MALFORMED_REQUEST` | o parser HTTP não entendeu o pedido (linha ou cabeçalho malformado) |
| 403 | `FORBIDDEN_HOST`, `FORBIDDEN_ORIGIN` | pedido de fora do site local (seção 10) |
| 404 | `NOT_FOUND` | rota, campanha, fatia, revisão ou bloco inexistente |
| 408 | `REQUEST_TIMEOUT` | o pedido demorou demais para chegar |
| 409 | `SESSION_BUSY` | o arquivo da sessão continuou em uso depois de todas as novas tentativas |
| 409 | `BLOCK_MISSING`, `REVISION_CONFLICT`, `IDEMPOTENCY_CONFLICT`, `STORAGE_BUSY`, `STORAGE_CORRUPT` | bloco ausente, revisão ou chave em conflito ou armazenamento da vila corrompido; o índice anterior é mantido |
| 413 | `BODY_TOO_LARGE` | corpo acima do limite da rota ou bloco descomprimido acima do limite de sessão (seção 5.3) |
| 415 | `UNSUPPORTED_MEDIA_TYPE` | tipo de conteúdo que a rota não aceita |
| 431 | `HEADERS_TOO_LARGE` | cabeçalhos acima do tamanho máximo do Node (16 KiB) |
| 500 | `INTERNAL_ERROR` | falha interna; a pilha vai para o log, nunca para a resposta |
| 503 | `AI_KEY_MISSING` | rota de IA sem `OPENROUTER_API_KEY`, fora do modo de teste; nada é chamado |

Os erros do parser HTTP (400, 408 e 431) são escritos direto na conexão, que é fechada em seguida;
uma conexão que o cliente derrubou fica como está. Duas respostas saem do próprio Node, antes do
Fastify, e por isso sem o corpo JSON: um pedido HTTP/1.1 sem o cabeçalho `Host` recebe
`400 Bad Request` vazio, e um cabeçalho `Expect` diferente de `100-continue` recebe
`417 Expectation Failed` vazio.

### 5.3 Configuração

Um módulo tipado (`apps/server/src/config.ts`, validado com Zod, [ADR 0021](<adr/0021-zod-for-schema-validation.md>))
lê o ambiente depois de carregar o `.env` da raiz; variáveis já definidas no ambiente vencem.
Valor vazio conta como ausente (vale o padrão). Valor inválido impede o servidor de subir: ele
imprime uma linha `Erro: … — Solução: …` por variável. O mesmo vale para uma porta que o servidor
não consegue usar: ocupada por outro programa (`EADDRINUSE`) ou recusada pelo sistema (`EACCES`,
como as faixas que o Hyper-V reserva no Windows). As variáveis de IA estão na
[integração de IA](<ai-integration.md>), seção 3; as do servidor são estas:

| Variável | Padrão | Aceita |
| --- | --- | --- |
| `PORT` | `4318` | inteiro de 0 a 65535 (0: o sistema escolhe uma porta livre) |
| `DATA_DIR` | `data/` na raiz do repositório | caminho; um relativo parte da raiz do repositório, nunca da pasta atual |
| `BODY_LIMIT_BYTES` | `1048576` (1 MiB) | inteiro maior que 0: corpo máximo de toda rota, menos as gravações de sessão e de blocos da vila |
| `SESSION_BODY_LIMIT_BYTES` | `33554432` (32 MiB) | inteiro maior que 0: corpo máximo de `PUT` de campanha e de fatia, de bloco da vila e da confirmação da vila; também limita o bloco descomprimido |
| `LOG_LEVEL` | `info` | `fatal`, `error`, `warn`, `info`, `debug`, `trace` ou `silent` |

### 5.4 Log

O log é o do Fastify (pino): uma linha JSON por evento no stdout, a partir de `LOG_LEVEL`. Entra
cada pedido (método, URL, host, status e tempo), as recusas 4xx só com o código do framework e as
falhas 500 com a pilha; nunca o corpo do pedido. `req.headers.authorization`,
`req.headers.cookie` e `req.headers['idempotency-key']` saem como `[Redacted]`, e a chave vive num invólucro `Secret` que vira
`[redacted]` em texto, em JSON e no `inspect` do Node: nem um log acidental da configuração a
revela. Nos testes, sem destino de log, o servidor fica em silêncio.

### 5.5 Ponto de extensão

`buildApp({ config, webDistDir, plugins, logger })` monta o app sem escutar (os testes usam
`inject`); `startServer` faz o mesmo e escuta em `127.0.0.1:<PORT>`. Os `plugins` são plugins do
Fastify registrados depois das rotas centrais, com `{ config }` nas opções: as rotas de IA (AI-02 e
AI-03), o modo de teste com portas falsas e as rotas de avaliação (EVAL-01) entram por aí, e a
proteção da seção 10, os limites e os erros em JSON valem para elas.

`main.ts` registra `aiRoutes()` (`apps/server/src/ai.ts`). A fonte das respostas sai da
configuração: com `AI_MODE=fake` (modo de teste), o adaptador de decisões roda sobre o transporte
falso de `test-mode.ts`, sem chave e sem rede; sem chave, as rotas de IA recusam com
`503 AI_KEY_MISSING`; com a chave, chamam o OpenRouter. Os testes passam `fetch`, timers e
relógio falsos a `aiRoutes`.

### 5.6 Leitura da fala do jogador

`POST /api/som/player-line` lê a fala com as 10 perguntas numa chamada
([integração de IA](<ai-integration.md>), seção 4). O corpo é `application/json` (outro tipo de
conteúdo: `415`), um objeto sem campos a mais:

| Campo | Aceita |
| --- | --- |
| `line` | texto de 1 a 1000 caracteres, não só espaços; vai ao modelo como foi digitado |
| `speaker` | nome de quem fala |
| `listeners`, `people` | listas de `{ id, name }` (id de personagem do motor), até 253 cada |
| `scene` | a cena em palavras |
| `knownFacts` | textos dos fatos que quem fala conhece (o modelo recebe os 12 primeiros) |
| `entities` | até 253 `{ description, topic }`, com `topic` no formato `Topic` do motor |
| `sessionId` | opcional, de 1 a 256 caracteres |

| Resposta | Quando |
| --- | --- |
| `200 { "outcome": "READ", "reading", "record" }` | a leitura passou na validação: `reading` tem `act`, `candidate` (o ato candidato; `null` com `OTHER`), `confidence` (bp), `needsConfirmation`, `gaps` (`TOPIC`, `DESTINATION`) e `answers` |
| `200 { "outcome": "MENU", "failure", "message", "record" }` | o SOM falhou, recusou, demorou ou respondeu fora das perguntas: nenhum ato; `message` diz o porquê em português e termina com "Escolha o ato no menu." |
| `400 INVALID_BODY` | corpo inválido; nada é chamado |
| `503 AI_KEY_MISSING` | sem a chave; nada é chamado |

- `MOVE` com um alvo já vem como `APPROACH`; sem alvo, vem com a lacuna `DESTINATION`, e a
  interface pede a célula no mapa.
- `record` é o registro da chamada ([integração de IA](<ai-integration.md>), seção 6), sem a
  chave.
- Uma leitura que falhou é `200` com `MENU`, não um erro HTTP: o servidor funcionou, e a falha do
  modelo é um resultado previsto, com caminho alternativo.
- O log leva só o resultado (`READ` ou `MENU`) e o tipo da falha: nunca a fala, as respostas ou a
  chave.

### 5.7 Playground por premissa

`POST /api/som/premise` recebe `{ premise, characterLines, castSeed }` em JSON. A premissa e as
linhas fornecidas precisam conter texto. Cada elenco admite até oito linhas e a seed pertence a
`0..2^32 − 1`. O servidor consulta o SOM na ordem cena, personagens e pares, com os lotes da
[integração de IA](<ai-integration.md>), seção 4.3.

| Resposta | Quando |
| --- | --- |
| `200 { outcome: "DRAFT", draft, records }` | o SOM respondeu dentro do contrato. `draft` contém os presets de cena, o elenco e as escolhas a revisar. |
| `200 { outcome: "MANUAL", message, records }` | algum lote falhou ou foi recusado. A ficha manual continua disponível. |
| `400 INVALID_BODY` | o pedido não passou pela validação. |
| `503 AI_KEY_MISSING` | a chave está ausente no modo OpenRouter. |

A interface abre a ficha comum com a proposta e roda a checagem do motor antes de permitir começar.
O usuário pode voltar e editar os campos. Ao começar, a premissa acompanha a apresentação da
cena e as chamadas do SOM entram no registro do worker no passo 0, com o papel `systemOne`.
A configuração que abre o estado do motor reúne apenas os presets e valores revisados.

### 5.8 Armazenamento em blocos da vila

As rotas `/api/village` gravam o arquivo histórico da vila em blocos canônicos
encadeados, com manifesto por revisão e índice atômico de ponteiro, revisões e
recibos. O limite de sessão vale para o corpo comprimido e para o bloco
descomprimido; o corpo é aceito em `application/json` canônico ou
`application/gzip`. A confirmação exige `expectedRevision` e o cabeçalho
`Idempotency-Key`; repetir chave e corpo devolve o recibo, e a mesma chave com
outro corpo, uma revisão atrasada ou um bloco ausente são conflitos 409
tipados que mantêm o índice anterior. Declarações `PROJECTION` e `PRESENTATION`
não entram na cadeia; projeção privada e cache de apresentação continuam em
camadas separadas. O contrato completo, a recuperação e a medição estão em
[armazenamento da vila](<../engineering/village-storage.md>) e no
[ADR 0045](<adr/0045-village-chunked-storage.md>).

## 6. Site (`apps/web`)

| Tela | Conteúdo |
| --- | --- |
| Playground | premissa e linhas de personagem → ficha montada pelo SOM → revisão e edição → começar; também criação manual |
| Cena | grade com os personagens, falas e gestos, entrada livre do jogador com a etiqueta "entendido como", controles (passo, automático, pausa, tomar a vez, modo de controle) |
| Inspetor | camadas de cada personagem, laços, percepção, vontades de agir, sorteios, efeitos, leitura do SOM e pacote enviado ao modelo de texto; seed, forçar caminho e modo "mais provável" |
| Avaliação | notas por fala e por cena, modo cego, painel de métricas |
| Sessões | campanhas, fatias, replay, ramificação, exportação da transcrição em Markdown |
| [Vila](<../engineering/village-observatory.md>) | criação e reabertura local, calendário de idades, pausa e cancelamento por revisão confirmada |

A aba Vila usa um worker próprio e as rotas locais de arquivo da vila. Os comandos
de campanha deixam a cena atual intacta ([ADR 0073](<adr/0073-village-observatory.md>)).

O motor roda num **Web Worker** para o modo automático não travar a interface. Texto vindo dos
modelos é exibido como texto (nunca como HTML).

### 6.1 Base do site (WEB-01)

Decisões da tarefa WEB-01, tomadas pelo orquestrador sob delegação do maintainer:

1. **Rotas por hash, sem biblioteca:** `#/playground` (padrão, também para `#` vazio), `#/scene`,
   `#/sessions`, `#/evaluation` e `#/village`. Um endereço desconhecido mostra "Página não encontrada". O
   roteador (`apps/web/src/app/routes.ts`) é uma tabela e um `useSyncExternalStore` sobre
   `hashchange`, de modo que o site construído funciona servido de qualquer pasta. A cena abre
   pela ficha (§6.2). Sessões usa o servidor local (§6.3). A tela de avaliação chega na EVAL-01.
2. **Estilo:** CSS puro com propriedades personalizadas, sem framework. O tema segue
   `prefers-color-scheme`; o seletor "Tema" (do sistema, claro, escuro) marca a raiz com
   `data-theme` e guarda a escolha em `localStorage` (`ai-fantasy.theme`). Todo acesso ao
   armazenamento fica em `try/catch`: com ele bloqueado, o tema vale só para a página. Um script
   mínimo no `<head>` do `index.html` aplica o tema guardado antes da primeira pintura, para a
   página não piscar no tema errado.
3. **Estado:** React (`useReducer` e `useState`), sem biblioteca de estado. O formulário do
   playground é um dado puro (`playground/model.ts`) mudado por um redutor com uma função por ação
   (`playground/reducer.ts`).
4. **Protocolo do worker** (`apps/web/src/engine/protocol.ts`), versionado (`v: 1`) e validado
   com Zod dos dois lados (ADR 0021):

   | Pedido | Resposta com valor |
   | --- | --- |
   | `{ v, id, kind: "generateCast", input, seeds }` | `{ v, id, ok: true, kind: "generateCast", cast }` (a vista do elenco: nomes, vontades dominantes, associações, laços com rótulo, rascunhos e gancho) |
   | `{ v, id, kind: "checkSetup", setup }` | `{ v, id, ok: true, kind: "checkSetup", review }` (personagens com célula e jogador, e o `hashState` dos personagens abertos) |

   Falha é valor: `{ v, id, ok: false, error: { code, problems } }`, com `code` entre
   `BAD_REQUEST` (envelope inválido; `id` nulo se não havia id válido), `CAST_REJECTED`,
   `SETUP_REJECTED` e `WORKER_FAILED` (o motor lançou, ou a resposta saiu do protocolo, ou o
   worker caiu), e cada problema com `path` e `message` em português. O cliente
   (`engine/client.ts`) dá a cada pedido um id e uma promessa que **nunca rejeita**. O worker
   (`engine/engine.worker.ts`) liga `self` ao manipulador (`engine/handler.ts`); sem
   `Worker` (testes de unidade), o mesmo manipulador responde no próprio processo. O worker mora
   em `apps/web`, então o motor continua sem efeitos colaterais (`sideEffects: false`).
5. **Seeds:** o site sorteia a seed do elenco e a da cena com `crypto.getRandomValues` (nunca o
   motor), mostra as duas e deixa editar ou sortear de novo. Mudar a seed do elenco recomeça as
   tentativas; mudar a da cena não muda o elenco.
6. **Acessibilidade:** todo campo tem rótulo visível ligado a ele; grupos em `fieldset` com
   `legend`; problemas num `role="alert"`; foco visível (`:focus-visible`); os testes acham
   elementos por papel e rótulo. Ao abrir a ficha, o foco vai para o título "Ficha da cena"; ao
   voltar, para o título do formulário. Campos numéricos (seeds e eixos) guardam o texto digitado:
   vazio ou inválido fica no campo, marcado com `aria-invalid` e a mensagem do intervalo, e só um
   inteiro no intervalo muda o valor. Nomes do catálogo com o marcador `B` ("medo de B", "traiu B
   com outra pessoa") aparecem com o nome da outra pessoa.
7. **Texto como texto:** nomes e descrições digitados, e tudo que vem do worker, são renderizados
   como texto do React; nada usa `dangerouslySetInnerHTML`.
8. **Ficha de revisão:** o playground manual vira uma **configuração de cena** (`SceneSetup`,
   `apps/web/src/playground/setup.ts`, versão 1): `presetsVersion`, `seeds`, a entrada do elenco
   (`CastInputData`, com `attempt` e os travados — inclusive os pares que a família acrescenta),
   `place`, `grid` (o lugar cujo gabarito a cena usa), `naturalTag`, `weather`, `startMinute`,
   `positions` (por id; `null` sorteia) e `player` (`null` só assiste). `checkSceneSetup` valida
   o esquema e a versão dos presets e roda `generateCast` e `openScene` do próprio motor; só uma
   configuração que passa chega à ficha. A WEB-02 começa a cena a partir dela.
9. **Travas no formulário** (presets §10.1, "Tentativas e travados"): "Sortear de novo" soma 1 à
   tentativa e mantém os personagens e laços travados. Mudar arquétipo, vontades ou associação de
   um personagem destrava o personagem; mudar o par, o arquétipo ou os acontecimentos de um laço
   destrava o laço; editar um eixo sorteado trava o laço com o valor editado (limitado a
   `0..10000`), e um aviso diz que os laços e o gancho gerados só se atualizam ao sortear de novo.
   Qualquer mudança nos laços ou a remoção de um personagem descarta as travas dos
   pares derivados. Uma geração que chega depois de o elenco mudar é descartada.

### 6.2 Cena e controles (WEB-02)

- **Abertura:** “Começar cena” entrega a ficha confirmada ao worker, que inicia uma sessão com
  `startSession`. A primeira vista traz a grade, as posições e os controles. O site mantém a cena
  aberta ao navegar entre telas. Sair da tela da cena pausa a reprodução.
- **Protocolo:** `startScene` troca a sessão ativa só depois da abertura bem-sucedida. `stepScene`
  recebe uma entrada validada do motor ou `null` e usa `advanceSession`. Cada resposta entrega os
  dados de apresentação usados pela tela; a sessão completa fica no worker. Um ato recusado
  preserva a sessão e a vez do jogador.
- **Controles:** “Dar um passo” executa um ponto de decisão. O automático agenda o próximo
  somente depois da resposta anterior, com velocidade ajustável. Ao aguardar o jogador, a cena
  pausa e habilita o menu. “Tomar a vez” envia `TAKE_TURN` no modo manual. O modo do personagem
  muda pela entrada `SET_CONTROL`, que resolve um ponto de decisão do motor.
- **Menu:** o jogador escolhe ato, tom, alvo, tópico, intensidade e volume. Os campos de pedido,
  oferta e deslocamento aparecem quando o ato exige objeto ou célula. A lista oferece pessoas
  presentes, grupo e atos sem destinatário conforme o ato. Uma resposta usa o tópico e o autor
  da obrigação escolhida. A validação do motor determina se o ato segue.
- **Transcrição:** a interface renderiza `ActResolved` com as falas prontas de `packages/ai` pelo
  id do fato; atos silenciosos deixam sua ação ou gesto. `CharacterLeft` registra a saída e o
  personagem sai da próxima vista da grade. Nomes, falas e gestos são dados de apresentação.

### 6.3 Inspetor, replay e continuidade (WEB-03)

- O inspetor consulta o ponto de decisão do worker quando aberto. Mostra o corpo, as
  emoções, as vontades, os traços, os laços, a percepção e os mesmos escores que as regras de
  turnos usam. A tabela registra o valor natural e o resultado aplicado de cada sorteio do
  passo, indicando quando houve força ou modo mais provável. A leitura do SOM e o pacote de
  encenação aparecem quando o registro da fatia os contém.
- Aplicar `FORCE_DRAW` ou `SET_DRAW_MODE` envia a entrada para o motor. O motor
  resolve a decisão e registra a entrada, respeitando a espera pelo jogador. Reabrir com novas
  seeds salva a fatia atual. Na continuação, a seed do elenco acompanha a campanha.
- Sessões usa `/api/sessions`. A campanha é criada antes da primeira fatia. O
  worker serializa a sessão em JSONL com a apresentação versionada e entrega os bytes ao
  servidor. As campanhas recebem ids próprios. Uma ramificação ganha o sufixo `-b-` seguido
  de um identificador para preservar a origem. A transcrição visível pode sair em Markdown.
- O worker valida a gravação pelo motor. “Carregar” reabre no último passo
  conferido. “Reproduzir” abre no passo zero e avança conferindo o hash de cada entrada.
  Voltar ou saltar usa `fork` no registro original. Ramificar salva um novo arquivo com o
  prefixo até o passo escolhido, incluindo a apresentação correspondente.
- No replay, as falas vêm da apresentação salva e dos registros de encenação. Ao voltar a
  jogar, o worker recupera a premissa, o elenco, as falas anteriores e o custo até o passo aberto.
- Ao continuar, o site primeiro salva a fatia atual. O usuário escolhe horas inteiras, grupos
  que passaram o intervalo juntos e a abertura da próxima fatia. O worker aplica
  `endSlice` e abre com `startSliceSession`. O elenco inteiro pode voltar mesmo que alguém
  tenha saído na fatia anterior.

## 7. Fluxo de um turno

1. O motor chega a um ponto de decisão. Se o sorteado é o jogador em `MANUAL`, devolve
   `awaiting`.
2. O jogador escreve ou abre o menu de atos. A fala livre vai para `/api/som/player-line` com o
   contexto da decisão atual fornecido pelo worker.
3. A leitura completa com confiança ≥ 7000 bp segue direto. Dúvida ou lacuna abre a etiqueta
   de confirmação. O menu continua disponível para corrigir o ato ou lidar com uma falha.
4. O site entrega `PLAYER_ACT` ao motor; o motor resolve o ato, avança os ticks e decide os
   próximos atos dos NPCs até precisar do jogador de novo.
5. A fala livre aplicada com o mesmo rótulo aparece como foi escrita. Para os demais
   `RenderRequested`, o site pede a fala a `/api/text/render` e a mostra quando chega. O worker
   monta o pacote com o estado do falante no ponto de decisão. Enquanto a fala chega, a cena
   espera. O worker registra a apresentação junto do fato e libera o próximo passo.
6. Entradas, sorteios e chamadas das IAs entram no registro da sessão. A leitura do SOM fica
   associada à decisão aguardada e pode ser ligada ao ato que o motor aceitou.

## 8. Dados e persistência

| Coisa | Formato | Onde |
| --- | --- | --- |
| Campanha | JSON: elenco, fatos e contadores persistentes após o intervalo | `data/campaigns/<campaignId>/campaign.json` |
| Fatia | JSONL: cabeçalho (versões, seeds, cena) + entradas, sorteios, eventos e chamadas de IA | `data/campaigns/<campaignId>/slices/<sliceId>.jsonl` |
| Arquivo histórico da vila | Blocos canônicos gzip, manifesto por revisão e índice atômico | `data/village/campaigns/<campaignId>/blocks/`, `revisions/` e `index.json` |
| Avaliações | objeto JSON no cabeçalho de apresentação, fora do hash do motor | no registro da fatia |
| Presets | dados tipados versionados | `packages/engine/src/presets/` |

`data/` é a pasta `DATA_DIR` (seção 5.3), fora do git. Todo formato tem `formatVersion`, inteiro
≥ 1: no objeto da campanha e na primeira linha (o cabeçalho) da fatia.

- **Ids** (`campaignId` e `sliceId`): `^[a-z0-9][a-z0-9-]{0,63}$`, isto é, de 1 a 64 caracteres
  entre `a-z`, `0-9` e `-`, começando por letra ou número. As fatias se chamam `1`, `2`… e, numa
  ramificação, `2-b`. Sem ponto, barra ou contrabarra, um id nunca sai da sua pasta; um id
  inválido é recusado antes de tocar no disco e, por defesa em profundidade, todo caminho montado
  ainda precisa ficar dentro de `DATA_DIR`. Os nomes de dispositivo que o Windows reserva (`con`,
  `prn`, `aux`, `nul`, `com0` a `com9`, `lpt0` a `lpt9`) também não valem como id: muitas
  ferramentas não abrem esses arquivos, com ou sem extensão (`nul.jsonl`).
- **Fatia em JSONL:** texto UTF-8 que termina com `\n`, um objeto JSON por linha. O servidor grava
  e devolve os bytes recebidos, sem reescrever nada (`\r\n` e espaços incluídos).
- **Linhas da fatia** (motor, `packages/engine/src/session/`, SOC-05), cada uma com `kind`:
  - `header`, a primeira: `formatVersion` (1), `engineVersion`, `presetsVersion`, o `setup` da cena
    (seeds incluídas), `worldHash` (o hash do mundo: presets, cena, privacidade, jogador, seed do
    elenco, número da fatia e id inicial de fato) e `hash` (o do estado do tick 0). A WEB-03
    também pode incluir `presentation` com `formatVersion: 1`, identidade do elenco, premissa
    e transcrição indexada por passo. O motor preserva a apresentação no formato e calcula os
    hashes a partir do estado simbólico. O site valida os campos antes de exibir.
  - `draw` com `step` 0: os sorteios da criação da cena, logo depois do cabeçalho;
  - `step`: o passo `n` (1, 2, 3…), a entrada dele (ou `null`) e o hash do estado depois dele;
    seguem os `draw` e os `event` desse passo, na ordem em que aconteceram;
  - `ai`: uma chamada a um modelo (`role`: `systemOne` ou `textModel`), gravada depois dos `step`
    passos já dados, com o pedido sem a chave, a resposta crua, a leitura, a validação, o tempo e
    o custo, como o servidor os montou. O replay nunca a lê: a resposta já virou entrada.

  A leitura confere cada linha por esquema e a ordem (passos seguidos; os `draw`, `event` e `ai`
  de um passo vêm depois da linha dele); a primeira linha que não confere é recusada com o seu
  número.
- **Campanha:** `endSlice` devolve `formatVersion: 1`, `castSeed`, `nextSlice`, `nextFact`,
  `characters` e `facts`. A continuidade carrega o elenco e suas escolhas simbólicas.
  A WEB-03 guarda a apresentação na fatia e atualiza o campo `state` da campanha ao salvar
  uma continuação. O servidor regrava o objeto recebido como JSON com
  2 espaços de indentação e `\n` no fim; os campos ficam como vieram.
- **Cabeçalho de continuação:** `startSliceSession` registra o setup
  `{ kind: "CONTINUATION", campaign, slice, sceneSeed }`. O motor valida esses dados e refaz
  a abertura e os passos sem consultar o registro da fatia anterior.
- **Escrita atômica:** primeiro um arquivo temporário na mesma pasta (`.<nome>.<uuid>.tmp`, criado
  com exclusividade e gravado em disco), depois `rename`; quem lê vê o arquivo antigo ou o novo,
  nunca a metade. Qualquer falha apaga o temporário (um arquivo que já existia nesse caminho nunca
  é tocado).
- **Arquivo em uso:** no Windows, o `rename` sobre um arquivo aberto por outro leitor falha por um
  instante (`EPERM`, `EACCES` ou `EBUSY`). O servidor tenta de novo depois de 10, 20, 40, 80, 160,
  320, 640 e 1000 ms (cerca de 2,3 s ao todo); se o arquivo continua em uso, a gravação volta como
  `busy` (`409 SESSION_BUSY`) e o arquivo antigo fica. As leituras e gravações de um mesmo arquivo
  entram numa fila, uma por vez, então um leitor do próprio servidor nunca segura o arquivo durante
  o `rename` (as novas tentativas ficam para outros programas, como um antivírus); arquivos
  diferentes andam ao mesmo tempo.
- **Listagem:** campanhas e fatias em ordem lexicográfica, comparando caracteres (`"1"`, `"10"`,
  `"2"`); entradas que não seguem o padrão (temporários, outros arquivos) ficam de fora.
- **Referência histórica:** [`eval/legacy/manifest.json`](<../../eval/legacy/manifest.json>)
  congela formatos, versões, hashes, sementes, os oito fluxos, comandos tipados, cópias privadas e
  recibos da modalidade de conversa. O leitor atual recusa versão desconhecida antes de alterar o
  arquivo; a conferência sem rede está em [referência legada](<../engineering/legacy-reference.md>).
- **Cópia e recuperação local (ENT-01)** seguem o
  [ADR 0078](<adr/0078-local-campaign-recovery.md>). Com o servidor parado, o
  [utilitário](<../../scripts/recovery.ts>) confere a conversa e a vila com seus
  próprios leitores. A mídia versionada contém arquivos de campanha, inventário e
  provas de continuidade. Uma migração ou restauração sempre usa uma pasta nova.
  O [procedimento](<../engineering/campaign-recovery.md>) descreve os controles
  e os limites de cada perfil.

## 9. Determinismo e fronteiras

- O estado autoritativo vive no motor. Dentro da fatia, `step` é a única operação que o altera.
- Saídas de IA são **entradas** registradas, nunca estado direto.
- Texto livre (premissa, falas, nomes) fica no registro de apresentação, fora do hash.
- O replay reconstrói o estado a partir do registro e confere o hash a cada passo: recusa um
  registro de outra versão do motor ou dos presets, cria a cena de novo pelo `setup` (conferindo
  o `worldHash` e o hash do tick 0) e dá cada entrada em ordem; a primeira diferença volta com o
  número do passo.
- Ramificar (fork) num passo `k` é o replay do registro até `k`, seguido de entradas novas; não
  há fotografia do estado, e o registro original não muda.

## 10. Segurança

- Chave do OpenRouter só no servidor, lida do `.env` para um invólucro `Secret` (seção 5.4); nunca
  em logs, respostas ou no git.
- Servidor só em `127.0.0.1`; limites de tamanho nos pedidos (seção 5.3).
- **Só o site local usa o servidor.** Escutar em `127.0.0.1` não basta: uma página de outro site
  aberta no mesmo navegador ainda consegue mandar pedidos para ele, e as rotas de IA gastam a
  chave. Por isso:
  - o cabeçalho `Host` precisa ser `127.0.0.1:<porta>` ou `localhost:<porta>` (a porta em que o
    pedido chegou) ou `127.0.0.1:5173`/`localhost:5173` (o Vite em desenvolvimento); senão,
    `403 FORBIDDEN_HOST`. Isso barra o *DNS rebinding*, em que um domínio estranho passa a
    resolver para `127.0.0.1`;
  - um pedido que pode mudar estado (todo método menos `GET`, `HEAD` e `OPTIONS`) e traz o
    cabeçalho `Origin` só passa se a origem for `http://` de um desses hosts; senão,
    `403 FORBIDDEN_ORIGIN`. Sem `Origin` (uma ferramenta local, não um navegador), passa;
  - não há CORS: nenhuma resposta traz `Access-Control-Allow-*`, então o navegador impede outros
    sites de ler as respostas.
- Respostas de modelos são dados não confiáveis: validadas por esquema e exibidas como texto.
- Política de vulnerabilidades em [`SECURITY.md`](<../../SECURITY.md>).

## 11. Desempenho

Orçamento: um passo do motor com 8 personagens em até **16 ms** numa máquina de desenvolvimento
comum. Um benchmark do motor roda a cada PR que toca `packages/engine` (`npm run bench`;
[estratégia de testes](<../engineering/testing-strategy.md>), seção 11). Se o orçamento estourar de
forma consistente, a tarefa condicional de WebAssembly (PERF-01) entra no roadmap (D-18).
