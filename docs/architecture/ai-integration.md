# Integração de IA: SOM e modelo de texto

> **Especificação v1 — 2026-11-09.** Como o produto usa as duas IAs (D-19, D-20, D-21). Os
> fatos sobre o OpenRouter foram conferidos no catálogo público em 2026-11-09; preços e
> parâmetros mudam, então confira de novo antes de mudar a configuração.

## 1. Papéis e fronteira

| | SOM (System One Model) | Modelo de texto |
| --- | --- | --- |
| Faz | Converte texto livre (fala do jogador, premissa, linha de personagem) em labels, presets e valores, com probabilidades. | Encena um ato **já resolvido** como fala e gesto, com voz, sotaque e o enredo da premissa. |
| Nunca faz | Decidir o resultado de um ato, escrever texto, mudar estado. | Decidir o que acontece, inventar fatos, mudar laços ou status. |
| Saída | Decisões tipadas (`noul`, `choice`, `score`) — nunca prosa. | JSON `{fala, gesto}`. |
| Entra no estado? | Só depois de virar ato ou preset validado (e confirmado, se houver dúvida). | Nunca. Fica no registro de apresentação. |

**O motor decide tudo** (ADR [0016](<adr/0016-engine-decides-models-translate.md>)). Uma
resposta inválida, recusada ou lenta nunca trava a simulação: há caminho alternativo para tudo.

## 2. Onde roda

```text
Navegador (apps/web)  --HTTP-->  Servidor local 127.0.0.1 (apps/server)  --HTTPS-->  OpenRouter
                                  lê OPENROUTER_API_KEY do .env
```

- O navegador **nunca** fala com o OpenRouter nem vê a chave.
- O servidor escuta só em `127.0.0.1` e expõe `/api/som/*` e `/api/text/*`.
- A chave fica em `.env` (fora do git; há `.env.example` sem valor).
- Não há IA local por enquanto (D-19).

## 3. Modelos e configuração

| Papel | Modelo padrão | Rota | Catálogo conferido em 2026-12-17 |
| --- | --- | --- | --- |
| SOM | `google/gemini-decision-2` | `POST https://openrouter.ai/api/v1/decisions` | [Gemini Decision 2](<https://openrouter.ai/google/gemini-decision-2>) |
| Texto | `deepseek/deepseek-v4.1-flash-1214` | `POST https://openrouter.ai/api/v1/chat/completions` | [DeepSeek V4.1 Flash 1214](<https://openrouter.ai/deepseek/deepseek-v4.1-flash-1214>) |

A D-35 fixa a versão de cada modelo para a rodada. A rota estável de decisões usa o mesmo
formato de perguntas e respostas de julgamento do alpha. [Guia de migração do OpenRouter](<https://openrouter.ai/blog/announcements/decisions-api-v1/#moving-from-the-alpha-routes>)

Alternativas já existentes no catálogo, para troca por configuração: `perplexity/pplx-decider-v1.2`
(o padrão de decisões recomendado pela skill `som-agent-skill` do maintainer) e `liquid/d1`
(família LiquidAI do d1-2B, ponte natural para o futuro local).

Configuração no servidor: variáveis de ambiente lidas por um módulo tipado
(`apps/server/src/config.ts`, validado com Zod, [ADR 0021](<adr/0021-zod-for-schema-validation.md>)).
Valor vazio conta como ausente e vale o padrão; valor inválido impede o servidor de subir, com uma
linha `Erro: … — Solução: …` por variável. As variáveis do próprio servidor (porta, pasta de dados,
limites e log) estão na [arquitetura](<overview.md>), seção 5.3.

| Variável | Padrão | Aceita | No código | Uso |
| --- | --- | --- | --- | --- |
| `OPENROUTER_API_KEY` | — (obrigatória para IA) | qualquer texto | `aiApiKey` (`Secret`) | chave da conta |
| `AI_SOM_MODEL` | `google/gemini-decision-2` | id sem espaços | `systemOneModel` | modelo de decisões |
| `AI_TEXT_MODEL` | `deepseek/deepseek-v4.1-flash-1214` | id sem espaços | `textModel` | modelo de texto |
| `AI_TEXT_TEMPERATURE` | `0.8` | número de 0 a 2 | `textTemperature` | variedade das falas |
| `AI_TEXT_REASONING_EFFORT` | desligado (vazio) | `low`, `medium` ou `high` | `textReasoningEffort` | esforço de raciocínio, quando o modelo aceitar |
| `AI_TIMEOUT_MS` | `15000` | inteiro de 1 a 2147483647 | `aiTimeoutMs` | tempo máximo por chamada |
| `AI_BUDGET_USD_PER_CONVERSATION` | sem teto (vazio) | número maior que 0 | `aiBudgetUsdPerConversation` | limiar de gasto observado (D-23, D-34) |
| `AI_MODE` | `openrouter` | `openrouter` ou `fake` | `aiMode` | `fake` é o modo de teste: as rotas de IA respondem dentro do processo, sem chave e sem rede (seção 8) |

Números aceitam só dígitos com ponto decimal (`0.8`), sem sinal, espaço ou expoente. O teto de
`AI_TIMEOUT_MS` é o maior atraso que um timer do Node aceita (2³¹ − 1 ms); acima disso o timer
dispararia na hora. A chave fica num invólucro `Secret`: só `reveal()` devolve o valor, e texto,
JSON e `inspect` mostram `[redacted]`. `GET /api/health` diz se há chave (`aiKeyConfigured`), nunca
qual é.

Ids de modelo só existem na configuração; o código usa nomes de papel (seção 9).

## 4. SOM: contrato

### 4.1 Pedido

```json
{
  "model": "google/gemini-decision-2",
  "state": { "...contexto compacto em JSON...": "..." },
  "questions": {
    "act": { "type": "choice", "instructions": "...", "criteria": { "GREET": "...", "OTHER": "..." } },
    "intensity": { "type": "score", "instructions": "...", "criteria": ["...", "..."] },
    "isFalse": { "type": "noul", "instructions": "..." }
  },
  "session_id": "<id da sessão>"
}
```

- Cabeçalho `Authorization: Bearer <chave>`, JSON UTF-8.
- No máximo **16 perguntas por chamada** (regra do projeto); acima disso, várias chamadas.
- Uma pergunta atômica por decisão. `choice` não exaustivo leva `OTHER` ou `NONE`.
- `score` usa régua de 2 a 10 com situações concretas: 9 níveis, do mais baixo ao mais alto.
- Não usar `box`.
- O texto do usuário vai no `state` como está. As instruções ficam **em inglês**: na medição da
  AI-02 (seção 8.1), inglês e português leram o mesmo ato nas 5 falas, e o inglês teve confiança
  média um pouco maior e custo um pouco menor.

### 4.2 Resposta e conversão

- `noul` devolve uma probabilidade 0..1 para a proposição. Se houver um campo `confidence`, o
  esquema verifica seu intervalo [0, 1]. A conversão usa a probabilidade `noul`. `choice`
  devolve uma opção com distribuição e `confidence`, e `score`, a média ponderada com
  distribuição.
- Conversão para o motor, feita em `packages/ai` (o motor só recebe inteiros): probabilidade em
  bp = `clamp(Math.round(p × 10000), 0, 10000)`; intensidade =
  `clamp(Math.round((score − 2) × 1250), 0, 10000)`; `noul` vira `true` com probabilidade
  ≥ 5000 bp.
- **Confiança da leitura** = a menor entre a maior probabilidade de `act` e a maior de `target`.
- **Validação fechada:** número não finito, distribuição incoerente, opção inexistente ou HTTP 200
  com `error` = falha. Falha nunca vira ato: a interface cai para o menu de atos.

Detalhes fixados na AI-01 (`packages/ai/src/answers.ts` e `convert.ts`):

- **Forma neutra da porta.** A `SystemOnePort` devolve as respostas na forma do fio, com uma
  diferença: o `score` já vem na régua do projeto, de 2 a 10. O fio devolve o índice do nível
  (0..8) e o adaptador (AI-02) soma 2 ao `score` e às chaves de `probabilities` antes de
  devolver. Assim, `intensidade = clamp(Math.round((score − 2) × 1250), 0, 10000)`; a entrada é
  limitada à faixa antes de multiplicar (2 → 0, 7,3 → 6625, 10 → 10000).
- **Validação fechada, pergunta por pergunta**, contra as perguntas enviadas: resposta que não é
  objeto, pergunta sem resposta, resposta a pergunta não feita, campo desconhecido, `type`
  trocado, `noul`, `confidence` ou probabilidade fora de [0, 1], `score` fora de [2, 10], número
  não finito e opção (ou chave de `probabilities`) que não foi oferecida = falha. A primeira falha
  encontrada vai para o registro com o código e a pergunta.
- **Distribuição coerente** (decisão do orquestrador na revisão da AI-01; `choice` e `score`): o fio
  pode listar só parte das opções, então a soma das probabilidades listadas, arredondada para bp,
  tem de ser maior que 0 e no máximo 10200 (1,02); a massa que falta é das opções não listadas.
  Num `choice`, a opção escolhida tem de estar listada com a maior probabilidade (empate vale).
  Num `score`, que é média ponderada e não um nível, vale só a regra da soma. Fora disso, a
  distribuição é incoerente = falha. A AI-02 conferiu a regra com gravações reais (seção 8.1):
  nas 90 respostas `choice` e `score` gravadas, toda distribuição listou todas as opções
  oferecidas (zeros incluídos) e somou 1, e todo `choice` escolheu a opção mais provável. A
  tolerância para listas parciais nunca foi usada; a regra fica como está.
- **Maior probabilidade** de uma pergunta (`top`): a maior das `probabilities`; sem
  distribuição, a `confidence`; sem as duas, 0 (cai na confirmação).
- **Fala do jogador → ato candidato** (`reading.ts`), pelas regras da
  [seção 11 dos atos](<dialogue-acts.md>): `NOBODY` ⇒ `targets = []`; `GROUP` ⇒ `"GROUP"`;
  `MOVE` com um alvo ⇒ `APPROACH`, sem alvo (ou com `GROUP`) ⇒ lacuna `DESTINATION`; `object` só
  em `REQUEST` e `OFFER` e diferente de `NONE`; `blamed` só com `isFalse` e diferente de `NONE` e de `OTHER` (alguém fora da lista conta
  como sem culpado);
  ato sem fala ⇒ tópico `NONE`; `SMALL_TALK` dispensa referência; os outros tipos exigem um
  `topicRef` do mesmo tipo, senão o tópico fica `NONE` com a lacuna `TOPIC`. Com `OTHER` não há
  candidato. Confirmação: confiança abaixo de 7000 bp, `OTHER` ou qualquer lacuna. A validação
  do candidato contra a cena é do motor (SOC-01).

Detalhes fixados na AI-02 (adaptador em `packages/ai/src/openrouter/`, só o servidor o importa):

- **Fio.** A resposta é `{ model, answers, usage: { input_tokens, output_tokens, cost }, id,
  provider }`. Zod confere o envelope. Um formato inválido resulta em `INVALID_RESPONSE`.
  `model` é o id resolvido e `usage.cost` vem em dólares. O pedido envia `session_id` quando
  há sessão. Em `noul`, `criteria` é opcional.
- **Chaves das perguntas.** O adaptador usa aliases de 1 a 64 caracteres ASCII compatíveis
  com a rota de decisões, como `c0_archetype` para `c0.archetype` e `p0_1_bond` para
  `p0_1.bond`. O rascunho recebe respostas pelos ids internos. O registro guarda o pedido e a
  resposta do provedor, inclusive o custo de uma resposta rejeitada por chave desconhecida.
- **`score` no fio.** Vem como índice do nível (0..8), com `legend` (eco dos níveis enviados) e
  `probabilities` por índice. O adaptador soma 2 ao `score` e às chaves numéricas e tira `legend`.
- **Tempo máximo.** `AI_TIMEOUT_MS` vale para a chamada inteira, com as novas tentativas e as
  esperas; estourou, a falha é `TIMEOUT`.
- **Novas tentativas.** Só em 429 e 5xx, no máximo 2, com espera de `500 ms × 2^(n−1)` ou o
  `Retry-After` em segundos, o que for maior. Falha de rede não é tentada de novo: uma conexão
  que trava já cai no tempo máximo.
- **Erros no corpo.** Qualquer campo `error` em HTTP 2xx é `INVALID_RESPONSE`; um corpo 2xx
  precisa ser um objeto JSON. `error_type` `refusal` ou `content_policy_violation` encerra a
  chamada como `REFUSED` com qualquer status HTTP.
- **A chave** só viaja no cabeçalho `Authorization`. O transporte substitui ocorrências por
  `[redacted]` no corpo JSON decodificado, no corpo de texto e em mensagens de falha de rede.
- **A rota do servidor** (`POST /api/som/player-line`) está na
  [arquitetura](<overview.md>), seção 5.6.

### 4.3 Conjuntos de perguntas

| Uso | Perguntas | Onde está a lista |
| --- | --- | --- |
| Fala do jogador → ato | `act`, `tone`, `target`, `topicType`, `topicRef`, `object`, `intensity`, `volume`, `isFalse`, `blamed` (as 10 sempre numa chamada) | [atos de conversa](<dialogue-acts.md>), seção 11 |
| Premissa → cena | lugar, tags naturais, clima, fase do dia, jogador presente, número de personagens | [presets](<presets.md>), seção 10 |
| Linha de personagem → presets | arquétipo, faixa etária, duas vontades dominantes, estado do dia, associação, registro de fala (7 por personagem; 2 personagens por chamada) | idem |
| Par de personagens → laço | arquétipo de laço com direção, até 2 acontecimentos com quem fez cada um (5 por par; 3 pares por chamada) | idem |

O `state` leva só o necessário: o texto, os presentes (id e nome), a cena em palavras e, para a
fala do jogador, os fatos que o personagem do jogador conhece (no máximo 12, os mais salientes).

Chaves e lotes fixados na AI-01 (`packages/ai/src/prompts/`):

- **Fala do jogador** (uma chamada, 10 perguntas): as opções de `target` e `blamed` são
  `char_<id>` (por id crescente, rubrica = nome), mais `GROUP` e `NOBODY` em `target` e `NONE` e
  `OTHER` em `blamed`, para nenhuma pergunta ficar com menos de 2 opções numa cena de estranhos; as de `topicRef`, `ref_1…ref_n` na ordem das
  entidades salientes recebidas. A rubrica de cada referência mostra o tipo e a descrição.
  O `state` leva `line`, `speaker`, `present`, `scene`, `knownFacts` (os 12 primeiros) e
  `topics` com tipo e descrição por referência.
- **Cena:** `place`, `naturalTag`, `weather`, `dayPhase`, `playerPresent` e, sem linhas de
  personagem, `characterCount` (`"2"`…`"8"`).
- **Personagens:** `c<i>.archetype`, `c<i>.ageBand`, `c<i>.drive1`, `c<i>.drive2`,
  `c<i>.dayState`, `c<i>.association` (`fear_<tag>`, `attachment_<tag>` ou `NONE`) e
  `c<i>.register` (`FORMAL`, `COLLOQUIAL`, `RUSTIC`, `CULTURED`, `ARCHAIC`); `i` é a posição da
  linha, a partir de 0.
- **Laços:** todo par de personagens com linha, `p<a>_<b>` com `a < b`: `bond` (os não
  direcionais pelo id; os direcionais como `<id>.ab`, A = primeiro, e `<id>.ba`, A = segundo),
  `event1`, `event1By` (`FIRST`/`SECOND`), `event2` e `event2By`.
- Instruções em inglês (medido na AI-02, seção 8.1); as rubricas das opções são os nomes dos
  catálogos (pt-BR).

A rota de premissa confere as respostas de cada lote antes de mapear a ficha. Ao ler `bond.ba`, o
segundo personagem ocupa o lado A do arquétipo. `FIRST` e `SECOND` continuam se referindo à
ordem das linhas do par para determinar quem fez cada acontecimento. Na ficha, todo campo abaixo
de 7000 bp aparece entre as escolhas a revisar.

### 4.4 Confirmação (D-20)

Se a confiança da leitura de `act` ou de `target` ficar abaixo de **7000 bp**, ou se `act` for
`OTHER`, a interface mostra a etiqueta "entendido como: provocar · brincalhão · Otávio ·
intensidade 6", que o jogador aceita ou corrige. A leitura completa segue direto a partir do
limiar. Se falta tópico, a confirmação leva ao menu de atos. Um `MOVE` sem alvo pede a célula no
mapa. Falhas oferecem o menu e a cena continua esperando o jogador.

O worker prepara o contexto de quem está na vez. Os alvos possíveis são quem ouviria um grito
direto na grade, pois a leitura ainda precisa classificar o volume. O motor decide a audiência
efetiva depois. O contexto inclui até 12 fatos pela importância, com os mais recentes primeiro
nos empates e os ofensores da versão que o personagem lembra.

### 4.5 Erros

| Situação | Conduta |
| --- | --- |
| 400 / 422 | pedido inválido: falha terminal; corrigir o código |
| 401 / 402 / 403 | chave, crédito ou permissão: falha terminal; avisar na interface |
| 404 / 413 | modelo, rota ou tamanho: falha terminal |
| 429 / 5xx | até 2 novas tentativas com espera crescente e `Retry-After` |
| tempo esgotado | falha; a interface oferece o menu de atos |
| falha de rede | falha (`NETWORK`), sem nova tentativa; a interface oferece o menu de atos |
| HTTP 2xx com `error` | falha (`INVALID_RESPONSE`, ou `REFUSED` se for recusa) |
| sem chave | a rota responde `503 AI_KEY_MISSING` e não chama nada |

## 5. Modelo de texto: contrato

### 5.1 Pacote de encenação

O motor emite `RenderRequested` com um pacote montado por uma função pura em `packages/ai`:

| Campo | Conteúdo |
| --- | --- |
| `premise` | a premissa digitada pelo usuário (o enredo) |
| `scene` | lugar, horário e clima em palavras |
| `speaker` | nome, faixa etária, arquétipo e registro de fala, traços marcantes em palavras, as 3 emoções e necessidades mais fortes em palavras, sinais visíveis |
| `listeners` | nomes, como o falante vê cada um agora e o laço resumido em palavras |
| `act` | ato, tom, intensidade em palavras, tópico descrito, volume, faixa de resultado se for resposta, marca de mentira |
| `knownFacts` | até 12 cópias detalhadas do falante, com prioridade para a referência em discussão e com o grau de lembrança de cada uma |
| `recentLines` | as últimas 8 falas encenadas, com quem falou |
| `rules` | 1 a 3 frases; nada de números ou mecânica; não narrar pensamentos alheios; pt-BR no registro do personagem; só citar fatos de `knownFacts` |

Números de estado **nunca** vão no pacote: tudo é convertido em palavras por faixas.

A encenação lê o autor e o cenário no ponto de decisão do ato. As intensidades de emoções,
necessidades, laços e ato viram `leve` abaixo de 3000 bp, `moderada` de 3000 até 6999 bp e
`forte` a partir de 7000 bp. Traços marcantes são os de magnitude ≥ 5000 bp. As memórias com
fidelidade ≥ 5000 bp viram `lembra bem`; as outras, `lembra vagamente`. Os empates seguem a
ordem dos catálogos. O pacote respeita a versão dos ofensores da cópia. Um tópico sobre um fato
que o autor não conhece aparece como pergunta sobre um acontecimento, sem detalhes. As falas
recentes incluem até oito linhas cujos fatos o autor conhece com cópia `DIRECT`.

### 5.2 Pedido e saída

- Mensagem de sistema: o modelo é o ator do personagem, encena o ato dado e segue as regras.
- Mensagem do usuário: o pacote em JSON.
- `response_format` com esquema JSON estrito e `provider.require_parameters` ativo:

```json
{ "fala": "texto, até 400 caracteres", "gesto": "texto, até 120 caracteres, pode ser vazio" }
```

Tamanhos contados em caracteres (pontos de código), depois de tirar os espaços das pontas. A
`fala` pode ser vazia quando há `gesto` (atos sem fala); as duas vazias são recusadas.

### 5.3 Validação e caminho alternativo

1. Esquema e tamanho.
2. Sem números de mecânica nem palavras do motor (`bp`, `tick`, nomes de eixos com valores).
3. Só nomes de presentes ou de pessoas que estão nos fatos conhecidos.
4. Nomes próprios ou acontecimentos que não estão nos fatos conhecidos → marcados como possível
   fato inventado (a avaliação confere; ver [avaliação](<../engineering/evaluation.md>)).
5. Falhou: uma nova tentativa com instrução reforçada; falhou de novo, ou o modelo recusou, ou
   estourou o tempo: **fala de modelo pronto** (template por ato e tom, em `packages/ai`), marcada
   como alternativa no registro.

Regras testáveis da AI-01 (`packages/ai/src/line.ts`) para os passos 2 e 3, com os limites
conhecidos:

- **Mecânica:** qualquer algarismo (de qualquer escrita), o sinal `%` e as palavras `bp`, `tick`
  e `ticks` (sem distinguir maiúsculas) recusam a fala. O modelo escreve números por extenso
  ("três moedas"); "300 anos" com algarismos cai na fala pronta, um falso positivo aceito.
- **Nomes desconhecidos:** uma palavra que começa com maiúscula é tratada como nome, salvo se
  abre frase, se está toda em maiúsculas (grito), se está entre as exceções ou se é uma palavra de
  um dos nomes conhecidos enviados no pedido ("Maria Clara" deixa passar "Clara").
  - **Abre frase:** início do texto; depois de `.`, `!`, `?`, `…` ou `:`, ignorando espaços, aspas,
    parênteses e travessões; ou logo depois de uma aspa ou travessão que abre fala citada (`"`, `“`,
    `«`, `—`, `–`), mesmo após vírgula. O ponto de `Sr.`, `Sra.`, `Dr.` e `Dra.` não fecha frase.
  - **Exceções (pt-BR):** `Senhor`, `Senhora`, `Sr`, `Sra`, `Dona`, `Dom`, `Seu`, `Doutor`,
    `Doutora`, `Dr`, `Dra`, `Mestre`, `Vossa`, `Mercê`, `Excelência`, `Majestade`, `Alteza`,
    `Padre`, `Frei`, `Irmã`, `Madre`, `Deus`, `Jesus`, `Cristo`, `Nossa`, `Santo`, `Santa`, `São`,
    `Virgem`, `Natal`, `Páscoa`, `Carnaval`.
  - **Nomes conhecidos:** quem chama (AI-03) inclui em `knownNames` os presentes, as pessoas dos
    fatos conhecidos e os nomes próprios da premissa e da cena (lugares, povos, instituições).
  - **Limites:** um nome escrito em minúscula, que abre frase ou que vem logo depois de uma aspa
    reta `"` passa; nomes com maiúscula fora dos nomes conhecidos são recusados (falso positivo que
    leva à fala pronta).
- **Falas prontas** (`packages/ai/src/prompts/fallback-data.ts`): pelo menos uma por ato e tom
  (20 × 6), em pt-BR; atos sem fala só têm gesto. O único marcador é o vocativo `, {alvo}`,
  trocado pelo nome do alvo ou removido quando não há um. A escolha é determinística: quem chama
  passa um índice inteiro e vale o template na posição `índice mod quantidade`; nada de `Math.random`. Toda
  fala pronta passa na validação acima.

### 5.4 Cache, demora e custo

- Cache pela soma do pacote, do modelo e da versão do prompt; guardado na sessão.
- O mundo espera (D-11): enquanto a fala não chega, a interface mostra que o personagem vai
  falar; nada avança.
- O custo de cada chamada (`usage`) entra no registro; ao passar do teto da conversa, a sessão
  continua só com falas de modelo pronto e avisa o usuário.
- **Sem filtro de conteúdo próprio** (D-22). Recusas do modelo ou do provedor viram caminho
  alternativo e ficam marcadas.

A rota local `POST /api/text/render` valida o pedido e devolve fala, gesto, origem e medição.
Uma validação rejeitada pode gerar uma segunda chamada com instrução reforçada. Uma recusa,
um erro de transporte ou um timeout leva à fala pronta. Cada tentativa registra os dados de
uso que chegaram no corpo, inclusive quando a fala veio inválida. O servidor serializa
pedidos da mesma conversa e confere o custo conhecido antes de cada tentativa. A cobrança de
uma chamada só é conhecida depois que ela termina. Atingido o teto, o resultado avisa a
interface e as próximas falas usam os modelos prontos. Um acerto no cache tem custo novo zero.

## 6. Registro e replay

Toda chamada grava no registro da sessão: papel, modelo resolvido, pedido (sem a chave),
resposta bruta, resultado interpretado, validação, tempo e custo. O replay **usa o que foi
gravado** e nunca chama os modelos.

O registro de uma chamada é o `ModelCallRecord` (`packages/ai/src/record.ts`), que o adaptador
entrega em toda chamada, com falha ou não: `role`, `model` (o pedido), `modelResolved`,
`promptVersion`, `request` (o corpo enviado, sem a chave), `response` (o corpo bruto, sem a
chave; `null` sem resposta), `status`, `attempts`, `latencyMs`, `costUsd`, `inputTokens`,
`outputTokens` e `failure`. A rota da fala do jogador devolve o registro junto com a leitura ou a
falha.

| Entrada `systemOne` | Quando é gravada | Dados de apresentação |
| --- | --- | --- |
| `PLAYER_LINE_READ` | a resposta chega à decisão que originou o pedido, inclusive em falhas | `readingId`, texto original, `response` com leitura ou motivo para usar o menu e `record` da chamada, quando disponível |
| `PLAYER_LINE_APPLIED` | o motor aceita o ato associado a uma leitura | `readingId`, `mode` (`DIRECT`, `CONFIRMED`, `CORRECTED` ou `MENU`), rótulo aplicado e id do fato |

A avaliação conta as tentativas pelo primeiro tipo. `record.costUsd` entra uma vez no teto da
conversa, inclusive na retomada de uma gravação. Quando o ato conserva a leitura, a fala original
aparece na transcrição e pode compor o contexto das falas seguintes, sem nova chamada ao modelo.
Uma correção é encenada a partir do rótulo aceito. O replay recupera a fala original pelo vínculo
entre os dois registros.

O worker compara a geração da sessão, o passo e o jogador aguardado antes de gravar a leitura ou
aplicar o ato. A geração muda a cada troca de sessão e ao abrir o replay. Somente o ato validado
entra no passo e no hash.

Ao começar uma cena pela ficha por premissa, as chamadas que montaram a ficha são registradas no
passo 0. A premissa é texto de apresentação, disponível para a encenação ao longo da fatia. O
custo informado nessas chamadas entra no total usado pelo teto de conversa desde a primeira fala.

Na encenação, a entrada `ai` traz `call.kind = "TEXT_RENDER"` e o id do fato resolvido.
`line` guarda a fala e o gesto exibidos, `package` o pacote de encenação, `attempts` as
chamadas realmente feitas e `validation` o problema de saída de cada uma, se houver.
`outcome`, `reason`, `cached` e `budgetExceeded` registram o caminho aplicado.
`displayLatencyMs` mede do retorno do passo até montar a linha na interface. O replay
encontra a encenação gravada pelo id do fato.

`possibleInventedFact` sinaliza uma referência explícita a um episódio anterior (por exemplo,
`de novo` ou `ontem`) quando os fatos conhecidos estão vazios. A validação preserva o registro
de nomes desconhecidos que reprovou. A rubrica humana confere se houve invenção de fato.

## 7. Prompts versionados

Prompts, conjuntos de perguntas e falas prontas vivem em `packages/ai/src/prompts/`. O SOM usa
`PROMPT_VERSION` e o modelo de texto usa `TEXT_PROMPT_VERSION`, ambos em `AAAA-MM-DD.n`. Mudar um
prompt exige rodar de novo as cenas douradas ([avaliação](<../engineering/evaluation.md>)) e anotar o
resultado no PR.

## 8. Testes

- **Falsos determinísticos** das duas portas para todos os testes de unidade, integração e E2E.
- **Modo de teste do servidor** (`AI_MODE=fake`): o adaptador de decisões roda sobre um
  transporte falso (`apps/server/src/test-mode.ts`), sem chave e sem rede. Toda fala vira um
  cumprimento caloroso ao primeiro ouvinte, sobre amenidades; a fala que termina em `?` sai
  duvidosa (5500 bp, com a etiqueta) e as outras, confiantes (9000 bp, direto ao motor). Para
  premissas, o teste usa um interior social em noite de chuva com 6000 bp de confiança no clima.
  O adaptador de chat recebe uma fala e um gesto fixos de `apps/server/src/text-fake.ts`.
- **Gravações** de respostas reais (sem a chave e sem cabeçalhos) como fixtures de contrato, em
  `packages/ai/test/recordings/`: o teste de contrato passa cada resposta pelo adaptador e pela
  validação fechada.
- **Teste ao vivo** só por comando explícito (`npm run smoke:live`, exige a chave); nunca no CI.
  `npm run smoke:live -- --record` regrava as gravações (rode o Prettier nelas depois).
  `npm run smoke:live -- --text-only` encena os exemplos com o modelo de texto configurado.
- Nenhum teste de PR depende de rede.

### 8.1 Medição da AI-02 (2026-12-13)

`npm run smoke:live` com `typesafe/jev-1.14` (resolvido como `typesafe/jev-1.14-20261014`), numa
taverna com Otávio e Bento ouvindo e Cora ausente. Cada fala foi lida duas vezes: com as
instruções em inglês dos prompts e com as mesmas instruções traduzidas para o português.

| Fala | Ato (en / pt) | Confiança em bp (en / pt) |
| --- | --- | --- |
| "Bom dia, Otávio! Dormiu bem?" | `GREET` / `GREET` | 7000 / 7100 |
| "Bento, me empresta três moedas? Pago amanhã sem falta." | `REQUEST` / `REQUEST` | 9700 / 9800 |
| "Foi a Cora que pegou as moedas do Bento, eu vi com estes olhos!" | `ACCUSE` / `ACCUSE`, mentira culpando Cora | 4600 / 4600 |
| "Saia já daqui, Otávio, ou vai se arrepender!" | `THREATEN` / `THREATEN` | 6900 / 5700 |
| "Vou até a janela ver se ainda chove." | `MOVE` / `MOVE`, lacuna `DESTINATION` | 5300 / 4400 |

| Língua | Ato certo | Alvo certo | Confiança média | Tempo médio | Tokens (entrada / saída) | Custo por chamada |
| --- | --- | --- | --- | --- | --- | --- |
| inglês | 5/5 | 5/5 | 6700 bp | 252 ms | 1930 / 684 | US$ 0,000081 |
| português | 5/5 | 5/5 | 6320 bp | 208 ms | 1978 / 684 | US$ 0,000083 |

As duas línguas leram o mesmo ato nas 5 falas, e uma rodada anterior deu o mesmo quadro.
O inglês fica: confiança média um pouco maior e menos tokens. Cinco falas são uma indicação, não
uma prova; a métrica "Leitura do SOM" da [avaliação](<../engineering/evaluation.md>) mede com as
falas das cenas. Só a primeira fala seguiria direto; nas outras, a confiança baixa (um alvo
ambíguo, como a acusação feita a Bento ou ao grupo, ou atos vizinhos, como `THREATEN` e
`REQUEST`) ou uma lacuna fazem a etiqueta de confirmação aparecer.

### 8.2 Medição da AI-03 (2026-12-17)

O smoke encenou o cumprimento e a provocação de Lia para Bento numa taverna. Os mesmos dois
pacotes foram enviados a cada um dos três modelos da D-32, com temperatura 0,8 e esquema
JSON estrito. O custo e o tempo abaixo são por ato, somando as tentativas.

| Rodada | Modelo | Falas válidas | Tempo por ato | Custo observado por ato |
| --- | --- | --- | --- | --- |
| Inicial, raciocínio desligado, 512 tokens | `xiaomi/mimo-v2.6-pro` | 2/2 | 2796–2830 ms | US$ 0,000245–0,000265 |
| Inicial, raciocínio desligado, 512 tokens | `xiaomi/mimo-v2.6-flash` | 2/2 | 1141–1432 ms | US$ 0,000204–0,000208 |
| Inicial, raciocínio desligado, 512 tokens | `liquid/lfm-3-1.7b` | 0/2 | 27–68 ms | uso ausente nas duas respostas com erro HTTP terminal |
| Final, raciocínio `low`, 1536 tokens | `xiaomi/mimo-v2.6-pro` | 2/2 | 4025–7778 ms | US$ 0,000173–0,000475 |
| Final, raciocínio `low`, 1536 tokens | `xiaomi/mimo-v2.6-flash` | 2/2 | 1726–3128 ms | US$ 0,000084–0,000351 |
| Final, raciocínio `low`, 1536 tokens | `liquid/lfm-3-1.7b` | 0/2 | 10110–10166 ms | US$ 0,000650–0,000680 |

No ensaio intermediário com `low` e 512 tokens, Pro devolveu uma fala válida e Flash duas. O LFM3
devolveu HTTP 200 incompleto em ambas as cenas. Na rodada final, cada tentativa do LFM3 atingiu
o limite de tokens (`finish_reason: length`), e o site recebeu as falas prontas.

| Exemplo do cumprimento na rodada final | Fala | Gesto |
| --- | --- | --- |
| Pro | “Bento! Olha só quem tá aqui...” | “Levanta-se da cadeira e abre os braços para Bento, com um sorriso cansado.” |
| Flash | “Bento! Olha só quem apareceu. Que susto, meu amigo...” | “Lia se levanta da cadeira com um sorriso aberto e estende os dois braços para o abraço.” |
| Alternativa do LFM3 | “Olá, Bento! Como você está?” | “acena com carinho” |

A validade nesta tabela significa que a fala passou no contrato de saída. Na primeira
rodada, o Pro acrescentou a ideia de abandono passado a uma provocação, e a rodada final ainda
teve alusões a episódios anteriores. A rubrica com o maintainer avalia essas falas em conjunto
com o histórico. O Pro era o padrão desta comparação, conforme a D-32. A D-35 registra o
modelo selecionado para a rodada seguinte.

## 9. Nomes no código

- Papéis, não modelos: `systemOne` (SOM) e `textModel`.
- Nomes de modelos e de seus fabricantes (`jev`, `mimo`, `deepseek`, `liquid`…) nunca aparecem em
  identificadores, arquivos ou rotas; ids de modelo só na configuração.
- O adaptador do gateway pode se chamar `openrouter` (`packages/ai/src/openrouter/`): ele é a
  integração de transporte, não um modelo, e trocar de modelo não mexe nele.

## 10. Futuro: modelos locais

Quando o offline voltar, a porta `textModel` ganha um adaptador para o LFM3-1.7B e a porta
`systemOne` para o d1 da LiquidAI, servidos localmente. As portas, o pacote de encenação e as
perguntas não mudam; só o adaptador.
