# Independência da simulação em relação à narração

> **BASE-05 · 2026-12-18.** Fixa a fronteira entre o núcleo de simulação e toda inferência
> narrativa, o controle pré-registrado em
> [`eval/independence/manifest.json`](<../../eval/independence/manifest.json>) e a comparação
> única de saída e volta. O contrato observável está em
> [contrato da vila](<../architecture/village.md>); a referência congelada das conversas, em
> [referência legada](<legacy-reference.md>); as decisões, em
> [D-36 a D-43](<../planning/decisions.md>) e no
> [ADR 0033](<../architecture/adr/0033-village-and-world.md>). Este controle não altera o
> motor, a interface, as portas de IA nem as campanhas publicadas, e não mede a vila, que
> ainda não está implementada.

## 1. Fronteira e mapa de importações

O núcleo de simulação é o código que decide a trajetória: estado canônico, regras, sorteios,
agenda e recibos. A leitura, a prosa, o cache e os modelos ficam fora desse caminho. O mapa
abaixo é executável em [`scripts/eval/independence-scan.ts`](<../../scripts/eval/independence-scan.ts>)
e tem uma verificação estática e uma de execução.

| Origem | O que existe nesta etapa | Pode alimentar o ciclo de simulação? | Verificação |
| --- | --- | --- | --- |
| Núcleo | `packages/engine/src/`: estado, regras, sorteios, `session/` e `continuity/` | Só entradas tipadas do contrato | `findForbiddenDependencies(readSimulationSources)`: a produção do motor importa apenas `zod` como pacote externo e módulos internos; nada de `@ai-fantasy/ai`, adaptadores OpenRouter, `@ai-fantasy/server`, `@ai-fantasy/web`, Node built-ins, React, Fastify ou módulos de narração, apresentação, cache, prosa, legenda ou leitura. |
| Portas de IA | `packages/ai/src/ports.ts` (`SystemOnePort` e `TextModelPort`), perguntas, validação, encenação e falsos; adaptadores em `packages/ai/src/openrouter/` | Não. O motor não importa nem recebe os tipos das portas; os adaptadores ficam no servidor | `scripts/boundaries.ts`, o scanner de BASE-05 e o contador zero do adaptador-armadilha desta tarefa |
| Entrada textual histórica | Fala livre e premissa lidas pelo SOM; o modelo de texto encena um ato já resolvido (`packages/ai`, `apps/web`, `apps/server`) | Não na modalidade `vila`; continua na modalidade de conversa sob D-19, D-20, D-21 e ADR 0016 | Preservada; nenhum arquivo de `packages/ai`, `apps/*` ou `packages/engine` foi alterado em BASE-05 |
| Prosa, apresentação e cache | `presentation` do cabeçalho da sessão, entradas `ai` gravadas e o cache de encenação do servidor | Não. Ficam no arquivo e fora do hash, do estado e dos sorteios | `decorateLog` altera prosa, cache e chamadas gravadas e o replay repete o recibo congelado; `parseSessionLog` recusa entradas desconhecidas |
| Campanhas publicadas | `eval/legacy/`, `eval/scenes/`, `eval/golden/` e `eval/social/` | Referência congelada, nunca insumo do ciclo novo | `npm run eval:legacy` e `verifyLegacyReference` continuam verdes; os arquivos não foram reescritos |

### 1.1 Entradas da sessão, da campanha e do motor

- **Cabeçalho da sessão.** `setup` é a entrada causal tipada (sementes, elenco, lugar,
  clima, minuto, posições e jogador). `presentation` é preservado pelo replay, fica fora do
  hash e não é lido pela simulação. O formato não aceita campos de cache, prosa ou narração no
  estado.
- **Entradas do registro.** Só `step` é causal, e o seu `input` passa por `engineInputSchema`
  antes de chegar ao motor. `draw` e `event` são recibos do passo, não entradas reaplicadas.
  `ai` é chamada de modelo gravada depois do passo; o motor nunca a lê de volta. O parser
  recusa `cache`, `prose`, `narration`, `caption` e `legenda` como tipos de entrada.
- **Entradas do motor.** São exatamente cinco: `PLAYER_ACT`, `TAKE_TURN`, `SET_CONTROL`,
  `FORCE_DRAW` e `SET_DRAW_MODE`. O esquema é estrito: um campo extra, como uma legenda ao
  lado de um ato, ou um tipo desconhecido, como `CAPTION`, é recusado. O `step` é a operação
  tipada interna; as portas externas — o protocolo do site e o leitor de registros — validam
  antes. O mapa executável está em `campaignInputMap()` e o teste confere que só `step` é
  causal.
- **Entradas de campanha.** `campaignSchema` (personagens, fatos e contadores),
  `sliceSetupSchema`, `timeGapSchema` e `sceneSeed` são dados tipados de `endSlice`,
  `createSlice`, `startSliceSession` e `openContinuation`. Não há campo de apresentação,
  cache ou modelo nesses documentos. A modalidade de conversa continua com o mesmo
  contrato; BASE-05 não a migra nem a redefine.

## 2. Controle pré-registrado

O manifesto em [`eval/independence/manifest.json`](<../../eval/independence/manifest.json>)
foi fixado antes da coleta. Ele preserva as versões de referência (`engineVersion` `0.12.0`,
`presetsVersion` `0.1.0`, formatos `1`, oito fluxos e tick de 5 s), as sementes e as entradas
dos dois casos, os controles e as métricas. Nenhum dado novo da vila foi medido.

| Caso | Entrada fixada | O que exercita | Esperado |
| --- | --- | --- | --- |
| `manual` | Gravação manual congelada em `packages/engine/test/replay/fixtures/three-characters.session.jsonl`, sementes 11/23, recibo de `eval/legacy/receipts/manual.json` | Reprodução de uma gravação histórica com chamadas `ai` registradas, adaptador-armadilha, narradores falsos alternados, ausência ou imposição de chave de provedor e, depois, prosa, cache e chamadas de narrador acrescentados | O recibo congelado repete exatamente antes e depois da decoração, com zero chamadas de modelo |
| `scene-05` | Cena `05-tres-dias-fora` em `eval/scenes/` (sementes 11/23; próxima semente 66) e transcrição congelada em `eval/golden/` | Criação programada, evolução, fim da fatia, reabertura da campanha e reprodução da volta | Hashes de mundo, hashes iniciais, passos e hashes finais iguais aos do ouro; a saída e a volta têm a mesma assinatura |

Controles fixados no manifesto:

- **Adaptador que falha se consultado.** As duas portas de IA usadas no controle são
  adaptadores-armadilha: qualquer chamada registra o pedido e lança erro. O contador tem de
  ficar em zero em criação, evolução, reprodução e escrita. O teste também consulta o
  adaptador diretamente para provar que ele acusa a chamada.
- **Narrador falso alternado.** Dois narradores falsos são trocados a cada passo do replay e
  do avanço; nenhum deles pode receber pedido. A troca não é entrada do motor.
- **Legenda como ação.** Um ato com campo `caption` extra, um tipo `CAPTION` e um registro
  com esse tipo de entrada são recusados pelo esquema, pelo parser e pelo leitor legado.
- **Chave de provedor.** O controle roda com `OPENROUTER_API_KEY` ausente e com um valor de
  teste imposto no ambiente, tanto no avanço quanto na reexecução. O motor não lê o ambiente
  e as duas trajetórias coincidem. A chave de teste não é um segredo e não é chamada.
- **Observador passivo.** O leitor recebe apenas a assinatura imutável em cadências fixas
  (frequências 1, 2 e 3). Ele é exercitado ausente, ativo e em falha; a falha é registrada no
  relatório do controle e não altera a trajetória. O observador não recebe estado mutável
  nem escreve na agenda.
- **Métricas.** Zero chamadas de modelo em criação, evolução, reprodução e escrita; igualdade
  exata de hashes, agenda lógica e próximo sorteio; gravações históricas aceitas; dependência
  proibida detectada.

## 3. A mesma comparação para a saída e a volta

A assinatura é a mesma nos dois sentidos e está em
[`scripts/eval/independence-signature.ts`](<../../scripts/eval/independence-signature.ts>):

```text
TrajectorySignature = {
  hashes: string[],   // hash do tick 0 e de cada passo, na ordem
  agenda: string,     // agenda lógica canônica (canonicalize)
  nextDraw: string    // estado canônico dos próximos sorteios
}
```

- **Hashes.** O hash inicial e o hash depois de cada passo, conferidos pelo replay.
- **Agenda lógica.** Na modalidade de conversa atual, o slice e o tick, o vencimento de cada
  obrigação pendente (`tick + OBLIGATION_TTL_TICKS`) e o `dueSlice` de cada compromisso
  ativo, ordenados por id. É a agenda observável do que já existe; o calendário civil e a
  agenda de eventos da vila ainda não existem.
- **Próximo sorteio.** O estado dos oito fluxos, `nextSeq`, os sorteios forçados e o modo de
  sorteio. É o estado que o próximo sorteio consumiria.
- **Comparação.** `compareTrajectories` devolve a primeira diferença em ordem `hashes` →
  `agenda` → `nextDraw`, sem tolerância. Prosa, apresentação, cache, disponibilidade de
  leitor e forma de relato ficam fora da assinatura e podem variar.

A saída é a criação e a evolução programadas; a volta é o replay da gravação e a
continuação depois do intervalo. O controle usa a mesma função nos dois sentidos e compara
também a saída da cena com a reprodução reconstruída a partir do próprio registro. A mesma
assinatura e o mesmo comparador deverão ser repetidos com a campanha de cinquenta anos em
VIL-05 e com a reconstrução em RET-05: essas tarefas mapeiam sua agenda tipada e seus
próximos sorteios para os três campos, sem redefinir a comparação nem incluir prosa no
estado. BASE-05 não depende delas para fechar este controle.

## 4. Lista de testes e como repetir

O teste está em [`scripts/eval/independence.test.ts`](<../../scripts/eval/independence.test.ts>).
Os casos da lista do prompt estão cobertos assim:

| Caso do prompt | Teste em `independence.test.ts` |
| --- | --- |
| Rodar sem chave | `given the golden scene without a provider key when creating, evolving and returning then the same hashes repeat with zero model calls` |
| Alternar narrador falso durante replay | `given the frozen manual recording when replaying with trap ports and swapped fake narrators then the receipt repeats with zero model calls` |
| Tentar aplicar legenda como ação | `given a caption offered as an action when validating the input and reading the log then both doors refuse it` |
| Impor chave de provedor ao avanço ou à reexecução | `given a provider key imposed on advance and replay when repeating the scene control then both trajectories stay equal` |
| Trocar a frequência de inspeção | `given the observer absent, active or failing at each inspection frequency when running the control then hashes, agenda and next draw stay equal` |
| Detectar uma dependência proibida | `given a simulation source importing the AI ports when scanning then the forbidden dependency is reported` e os casos de prosa, cache, pacote de aplicação e builtin; o mesmo teste afirma que o repositório não tem violação |
| Aceitar o modo histórico | `given the frozen manual recording when replaying with trap ports and swapped fake narrators then the receipt repeats with zero model calls`, o caso decorado e `given the frozen conversation reference when verifying it then every supported recording and golden transcript still repeats` |
| Adaptador que falha se consultado | `given the trap SOM adapter when consulted then it records the call and fails` e o caso do modelo de texto |
| Mesma comparação na saída e na volta | `given the golden scene without a provider key when creating, evolving and returning then the same hashes repeat with zero model calls` |

Repetição local:

```text
npx vitest run --project scripts scripts/eval/independence.test.ts
npm run eval:legacy
npm run eval:fake
```

Nenhum comando usa rede, chave real ou modelo; o controle não grava dados em `data/` nem
altera `eval/legacy/`, `eval/golden/`, `eval/scenes/` ou campanhas publicadas.

## 5. Evidência dos critérios de aceite

| Critério | Evidência nesta etapa | Limite |
| --- | --- | --- |
| Zero chamadas de modelo em criação programada, evolução e reprodução da vila | A vila ainda não tem ciclo; o controle executa a criação programada da cena, a evolução, o fim e a reabertura da campanha, a reprodução da gravação e do ouro com o adaptador-armadilha e os narradores falsos, e o contador fica em zero. O scanner recusa importações das portas de IA, de prosa e de cache no motor | A campanha de cinquenta anos não existe; VIL-05 deve repetir o controle com o ciclo real e a mesma assinatura |
| O modo histórico ainda aceita suas gravações e o teste detecta uma dependência proibida | `verifyLegacyReference` confere 5 casos, 20 transcrições de ouro e 53 arquivos; a gravação manual repete o recibo congelado antes e depois de receber prosa, cache e chamadas de narrador; o scanner sintético acusa importações proibidas e o caso da legenda é recusado nos três portões | A busca estática cobre `packages/engine/src`; um módulo futuro fora desse diretório precisa entrar na lista de raízes do controle |
| Nenhuma chamada na escrita; agendas lógicas, hashes e próximos sorteios permanecem iguais com o leitor ausente, ativo ou em falha | O percurso de escrita disponível hoje — registrar passos, congelar a campanha, serializar e reabrir a fatia — roda no mesmo controle sem chamada; a matriz de observadores compara hashes, agenda e próximo sorteio e a falha do leitor é isolada e registrada. A mesma comparação é usada na saída e na volta | A escrita A1–A5 da vila e a agenda real de eventos são de P01 em diante; a agenda atual é a de obrigações e compromissos da conversa |

## 6. Decisões locais, limites e reversão

- **Decisões locais.** Os casos usam a gravação manual congelada e a cena `05-tres-dias-fora`
  já publicadas, sem criar fixture nova nem reescrever `eval/legacy`. A agenda lógica e o
  próximo sorteio atuais são derivados do estado de conversa e ficam fixados como o contrato
  a repetir em VIL-05 e RET-05. O adaptador-armadilha falha de forma síncrona ao ser
  consultado. A chave de provedor é testada pelo ambiente porque é onde o servidor a lê. A
  falha do observador é isolada no arnês do controle.
- **Limites.** A vila não está implementada; o scanner não adivinha módulos futuros e o
  controle não substitui uma execução do ciclo real. O `step` tipado não valida de novo o
  chamador interno; as portas externas validam. O controle não mede naturalidade, plausibilidade
  nem a rubrica humana, que continua pendente. Não houve chamada paga, rede ou nova
  dependência.
- **Preservação.** `packages/engine`, `packages/ai`, `apps/`, `eval/legacy`, `eval/scenes`,
  `eval/golden` e `eval/social` não foram alterados; campanhas publicadas e a rubrica humana
  ficam intactas.
- **Reversão.** Reverter o PR remove os scripts do controle, o manifesto de `eval/independence/`,
  este documento e as referências do ROADMAP, sem migrar dados nem perder campanhas. Uma
  divergência futura de hash ou de agenda segue a regra da referência: preservar o original,
  parar na primeira diferença e repetir o caso afetado.
