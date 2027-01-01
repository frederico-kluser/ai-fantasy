# Diário da construção e como retomar

**Retomada de 22/12/2026.** O [plano nativo](<../../ROADMAP.md>) substitui as sequências de execução registradas neste diário. A [última pausa do protótipo](<archive/ROADMAP-legacy.md#retomada>) preserva a situação das branches e as provas da rodada anterior.

> Registro da primeira rodada de construção do código (2026-11-23), feita por agentes de IA a
> pedido explícito do maintainer ("construir o ROADMAP do início ao fim, com subagentes em
> paralelo, sem perguntar e tomando todas as decisões"). A rodada foi pausada pelo maintainer
> com 12 das 23 tarefas integradas. Este documento diz o que foi feito, o que ficou aberto, que
> decisões foram tomadas em nome do maintainer e como continuar.
>
> **Atualização de 2026-12-13:** houve uma segunda rodada, pausada pelo maintainer no mesmo dia.
> As seções 1 a 6 descrevem a primeira rodada; o estado atual e como retomar estão na seção 7.

## 1. O que está na `main`

| Tarefa | PR | O que entregou |
| --- | --- | --- |
| FND-01 | #16 | Monorepo TypeScript (npm workspaces), gates (lint, tipos, cobertura, linhas novas, mutação, licenças, E2E, governança), CI em Node, ADR 0020 |
| CORE-01 | #17 | Domínio em bp, `div`, ids, `Result`, constantes da §17, PRNG `sfc32` com streams, drawer com registro, forçar caminho e `MOST_LIKELY`, serialização canônica e hash |
| SRV-01 | #18 | Servidor local em 127.0.0.1: configuração tipada (Zod), `Secret`, saúde, rotas de sessão, proteção de Host/Origin, limites, ADR 0021 (Zod) |
| CORE-02 | #19 | Relógio, fases, luz, grade com gabarito, linha de visão, audição, caminho, movimento por tick e destinos |
| CORE-03 | #20 | Todos os catálogos de presets como dados validados, com teste que compara dados e documentos |
| CORE-04 | #21 | Status em camadas, tick de corpo/emoções/vontades, ameaça e presença, percepção, modelo de fatos e cópias, tipos do ato (`ActLabel`) |
| SOC-01 | #22 | Validação e resolução de atos, perspectivas, leitura do tom, obrigações, fatos e cópias (`TOLD`) |
| AI-01 | #23 | Portas `SystemOnePort`/`TextModelPort`, perguntas do SOM, validação fechada, leitura da fala do jogador, falas prontas pt-BR, falsos |
| CORE-05 | #24 | Geração de elenco, laços, história e gancho de tensão; abertura da cena; travados e tentativas |
| SOC-02 | #25 | Sinais, notar, interpretar e percepção do momento |
| WEB-01 | #26 | Site: roteador por hash, temas, worker do motor, playground manual até a ficha de revisão |
| SOC-03 | #27 | Avaliação emocional (tabelas 7.x como dados), pedidos com faixas, mentiras, efeitos adiados da história |

## 2. O que ficou aberto

| Tarefa | Estado | Onde |
| --- | --- | --- |
| SOC-04 | PR #28 aberto, CI verde; a revisão independente foi interrompida na pausa | branch `feat/soc-04-decision-and-turns` |
| SOC-05 | começo do código salvo como trabalho em andamento, sem PR, sem revisão | branch `feat/soc-05-scene-runner-and-replay` (empilhada na SOC-04) |
| As demais | não começadas | SOC-06, WEB-02, WEB-03, AI-02, AI-03, AI-04, EVAL-01..03, PERF-01 |

## 3. Como retomar

1. **SOC-04 (#28):** rodar a revisão (§5 do guia dos agentes, com o foco descrito na §4 abaixo),
   corrigir o que ela apontar, atualizar a branch com a `main` (`gh pr update-branch 28`) e
   fazer o squash merge.
2. **SOC-05:** continuar na branch `feat/soc-05-scene-runner-and-replay`. Depois do merge da
   SOC-04, integrar pela receita de empilhamento (§4.2) e terminar o prompt (passo completo,
   JSONL, replay, `RenderRequested`, benchmark, primeira transcrição de ouro).
3. **Depois, pela ordem do ROADMAP §5:** SOC-06 ∥ WEB-02 → WEB-03 ∥ AI-02 ∥ AI-03 → AI-04 ∥
   EVAL-01 → EVAL-02 → EVAL-03; PERF-01 só se o benchmark passar de 16 ms.
4. O SOM para os testes é `typesafe/jev-1.14` pela rota de decisões do OpenRouter; no futuro,
   um decisor local atrás da mesma `SystemOnePort`. O fio real está resumido na §6.

## 4. Como a rodada trabalhou (vale repetir)

> Desde 19/12/2026, crie as worktrees em `../ai-fantasy.worktrees/<id>/`. Os caminhos
> antigos deste diário registram a organização das rodadas anteriores. Para novas tarefas,
> siga o [guia dos agentes](<prompts/README.md>).

### 4.1 Um agente por tarefa, um revisor separado

- Cada tarefa roda numa worktree própria (`../ai-fantasy-<id>`), numa branch com o nome do
  prompt; o agente segue TDD, roda `npm run check`, abre o PR e **não** faz merge.
- Um **agente revisor separado** lê o prompt, as especificações e o diff, roda os gates numa
  worktree descartável e **aplica mutantes à mão** nas regras. Só depois do "APROVADO" (e das
  correções menores) vem o squash merge.
- A lição mais repetida das revisões: o Stryker a 100% não prova que uma regra está testada
  (mutantes que lançam erro "morrem" à toa). Para cada regra da especificação, pergunte "que
  teste falha se eu trocar isto?": stream e finalidade de cada sorteio, ordem por id com entrada
  fora de ordem, traço **efetivo** contra o bruto (`tendencies ≠ 0`), qual célula ou personagem
  dá um contexto, limites exatos. Nunca chame um mutante de "equivalente" sem provar.
- Lacunas da especificação são escritas no documento **no mesmo PR**, listadas no PR; regra só
  muda com ADR.

### 4.2 Empilhar tarefas sem rebase

Para não esperar a revisão da tarefa anterior, a seguinte nasce da branch dela. Depois do squash
merge da tarefa-mãe:

1. `git fetch origin && git fetch origin pull/<PR_MAE>/head`
2. `HEADMAE` = `headRefOid` do PR da mãe; `SQUASH` = `mergeCommit.oid`.
3. `git merge "$HEADMAE"` (a filha passa a ter a versão final da mãe).
4. `git diff --quiet "$HEADMAE" "$SQUASH"` tem de dar árvores iguais (o ruleset exige PR
   atualizado com a `main`).
5. `git merge -s ours "$SQUASH" -m "chore: record the <ID> squash merge"`.
6. `git merge origin/main`; `git diff --stat origin/main...HEAD` deve mostrar só a filha.

Sem isso, arquivos criados pela mãe e alterados pela filha dão conflito em todo trecho mudado.
A receita também está na memória CoALA (`stacked-branch-integration`).

### 4.3 Armadilhas do ambiente

- Node 24 (`fnm use 24`); arquivo `.ts` novo precisa estar no `include` do `tsconfig.json`.
- O Stryker roda numa cópia em `.stryker-tmp`: caminhos calculados da raiz quebram; calcule a
  partir do `import.meta.url`.
- Com vários agentes em paralelo, Vitest e Stryker morreram por falta de memória: use no máximo
  4 workers e, se preciso, deixe a mutação completa para o CI.
- No Windows, `rename` sobre arquivo aberto falha (`EPERM`): o servidor repete e enfileira.
- Python no Windows grava CRLF em modo texto; o repositório é LF.
- As sessões caíram três vezes: commit e push frequentes salvaram o trabalho.

## 5. Decisões tomadas em nome do maintainer (para revisitar)

O maintainer delegou todas as decisões. Estas merecem um olhar dele:

1. `eslint-plugin-sonarjs` (LGPL-3.0) aceito como exceção **só de desenvolvimento** (ADR 0020).
2. Zod 4 como biblioteca única de validação, inclusive no motor (ADR 0021).
3. Site sem biblioteca de rotas (hash) e com CSS puro (overview §6.1).
4. Ids de personagem inteiros; seeds de elenco e de cena separadas; forçar sorteio só vale se o
   resultado for possível, e o forçado mais recente vem primeiro (simulation-model §15).
5. "Sem caminho" mede só paredes; atrás de alguém o personagem faz fila (simulation-model §8.1).
6. O gancho de tensão sorteia só acontecimentos que de fato criam tensão (presets §10).
7. `SEDUCTIVE` indesejado: a valência −1 **soma** à da linha (dialogue-acts §7.5).
8. Um fato de ato nunca é segredo (dialogue-acts §7.5).
9. Distribuições do SOM: aceitas parciais (soma ≤ 1,02) se a escolha for a mais provável; a
   AI-02 deve confirmar com gravações reais (ai-integration §4.2).
10. Ids reservados do Windows (`con`, `nul`…) recusados nas sessões (overview §8).

## 6. Pendências e avisos

- **GitGuardian** (check não obrigatório) marcou um falso positivo (`/etc/passwd` num teste) em
  commits antigos do PR #18; a string não chegou à `main`. Pode ser marcado como falso positivo
  no painel.
- O ruleset de mensagens de commit não existe no plano atual do GitHub; o hook local e o CI
  cobrem a convenção.
- Pequenas melhorias anotadas nas revisões e não feitas: até 514 opções de posição num gabarito
  grande, formulário do playground perdido ao trocar de rota, duas entradas `derived` para o
  mesmo par aceitas em silêncio (WEB-02/WEB-03 e CORE-05).
- Para a AI-02, o fio da rota de decisões: `POST /api/alpha/decisions` com `{ model, state,
  questions, session_id? }`; `score` volta como índice do nível (0..8 na régua de 2 a 10), então
  `nota = 2 + score`; nunca enviar `temperature`/`max_tokens`; 429/5xx com até 2 novas
  tentativas; resposta com `usage.cost` em dólares.

## 7. Segunda rodada (desde 2026-12-13)

Pedida pelo maintainer num plano de continuação revisado no Plannotator (D-30 a D-32): seguir sem
perguntar até o fim, escrever menos testes e acumular os cenários pendentes num Markdown, e rodar
tudo nesta máquina Windows. **Pausada pelo maintainer no mesmo dia**, depois da rodada 0 e com a
SOC-05 e a parte 1 da AI-02 prontas em PR (§7.3).

| Regra | Como |
| --- | --- |
| Autonomia | até a EVAL-03, sem perguntar; lacunas pela opção mais simples que respeita as regras, registradas no PR e na seção 7.2 |
| Paralelismo | até 2 tarefas ao mesmo tempo, cada uma num subagente e numa worktree `../ai-fantasy-<id>` |
| Merge | CI verde → squash merge; o orquestrador atualiza o ROADMAP e este diário na hora do merge |
| Testes | enxutos ([ADR 0022](<../architecture/adr/0022-lean-tests-in-the-second-round.md>)); cenários pendentes no [backlog de cenários](<../engineering/test-backlog.md>) |
| IA ao vivo | a chave do ambiente do maintainer; a AI-03 compara 3 modelos de texto |

### 7.1 Armadilhas do Windows nesta rodada

- `fnm exec --using 24 npm …` não acha o `npm` (no Windows ele é um `.cmd`). No Git Bash, comece
  cada comando com `eval "$(fnm env --shell bash)" && fnm use 24`.
- A chave do OpenRouter está numa variável de ambiente do usuário, que vence o `.env`.
- Com agentes em paralelo, cada um roda o E2E na sua porta: `E2E_PORT=<porta> npm run e2e`.
- Depois da atualização do Playwright (#40), rode `npx playwright install chromium` se o E2E disser
  `Executable doesn't exist`.
- Um `oss-gate.sh push` bloqueado não impede um `git push` na mesma linha: encadeie com `&&`. O
  gate local acusa os commits do `dependabot[bot]`, que o CI isenta desde o #39.

### 7.2 Decisões tomadas pelo caminho

| Tarefa | Decisão | Onde |
| --- | --- | --- |
| rodada 0 | cobertura 80/70 (motor 85/75), linhas novas ≥ 60%, mutação sem `break` | ADR 0022 |
| rodada 0 | `E2E_PORT` escolhe a porta do servidor do E2E, para agentes em paralelo | `playwright.config.ts` (#38) |
| rodada 0 | as quatro atualizações do Dependabot num PR só, por merge das branches do bot; #32 e #33 fechados e as versões maiores de `typescript` e `@types/node` ignoradas | #39, #40 |
| AI-02 | dividida em parte 1 (servidor, #45) e parte 2 (entrada livre no site, depois da WEB-02); a AI-04 só precisa da parte 1 | ROADMAP |
| AI-02 | leitura que falhou volta `200 MENU`; sem chave, `503 AI_KEY_MISSING` sem chamada; `AI_MODE=fake` roda o adaptador real sobre um transporte falso; as instruções do SOM seguem em inglês (mesmos atos nas 5 falas, confiança maior) | #45, `ai-integration.md` §4.1 e §8.1 |
| AI-02 | decisão 9 de 23/11 confirmada: as 90 distribuições reais vieram completas e a escolha foi sempre a mais provável | #45 |
| SOC-05 | o `step` devolve `Result`; esperar o jogador não avança o tick; um drawer por tick; o hash do passo cobre só o estado dinâmico (o mundo tem hash no cabeçalho); FNV-1a sem `BigInt` | #46, `simulation-model.md` v1.12 |
| SOC-05 | quem sai da cena encerra as próprias obrigações (bug achado numa sessão de 400 passos, com teste de regressão) | #46 |

### 7.3 O que foi feito e o que ficou aberto

| PR | Estado | O que |
| --- | --- | --- |
| #28 | integrado | SOC-04 (decisão e turnos) |
| #38 | integrado | rodada 0: D-30 a D-32, ADR 0022, backlog de cenários, `E2E_PORT`, teste de foco instável do site consertado |
| #39 | integrado | o CI isenta commits do Dependabot; `dependabot.yml` com prefixos novos e versões maiores ignoradas |
| #40 | integrado | atualizações do Dependabot #30, #35, #36 e #37 |
| #46 | integrado | SOC-05 completa; 30 cenários no backlog; benchmark com média de 8,5 a 10,4 ms e p95 de 13,3 a 16,6 ms |
| #45 | integrado | AI-02 parte 1, teste ao vivo repetido na retomada e três regressões do transporte cobertas (erro em 2xx, recusa explícita e ocultação da chave em JSON) |

Na pausa, as worktrees `../ai-fantasy-soc-05` e `../ai-fantasy-ai-02` estavam limpas e enviadas.
Os merges permitem removê-las após conferir o conteúdo local. As notas dos dois agentes foram
copiadas para a memória CoALA do projeto.

### 7.4 Como retomar

1. Depois de #46 e #45, seguir com SOC-06 ∥ WEB-02 → WEB-03 ∥ AI-02 parte 2 ∥ AI-03 →
   EVAL-01 → EVAL-02 → EVAL-03. A AI-04 já pode começar com a parte 1 da AI-02.
2. Além do prompt e do guia, os agentes desta rodada recebiam estas regras: não perguntar nada;
   testes enxutos com o backlog; Node 24 pelo `fnm env`; arquivos em LF; no máximo 4 workers;
   uma `E2E_PORT` própria; commits e push frequentes; não editar o ROADMAP nem este diário; não
   fazer merge.

## 8. Retomada em 2026-12-17

O maintainer pediu para continuar o ROADMAP com subagentes e delegou as decisões. SOC-05 e a
parte de servidor da AI-02 foram integradas a partir das worktrees existentes. As duas worktrees
foram removidas após conferir que o conteúdo local correspondia ao squash e salvar cópias das
bases CoALA.

| Tarefa | PR | Resultado |
| --- | --- | --- |
| SOC-06 | #50 | Tendências, cristalização e continuidade, incluindo personagens que saíram. O replay abre a segunda fatia pelo cabeçalho de continuidade. Regras do motor em `0.2.0` e ouro regravado. O benchmark com oito personagens teve média de 9,08 ms e p95 de 14,04 ms no Windows. |
| WEB-02 | #51 | Cena da ficha com grade, transcrição e controles. A espera pelo jogador pausa o automático. O menu e as falas prontas funcionam sem chave. Oito fluxos Chromium passaram. |
| AI-04 | #52 | O SOM sugere presets a partir da premissa e a pessoa revisa a ficha antes de começar. As chamadas são registradas no passo zero. O E2E passou da premissa à cena e o teste ao vivo retornou uma ficha de dois personagens em três chamadas. |
| AI-03 | #53 | A cena espera o modelo encenar o ato resolvido. O registro guarda apresentação, pacote, tentativas e custos, com fala pronta quando necessário. Na comparação, Pro e Flash passaram nos dois pacotes. O LFM3 atingiu o limite de saída nos dois. O Pro continua como padrão. |
| WEB-03 | #54 | Inspetor com sorteios forçados, persistência, replay, ramificação e continuação entre fatias. A apresentação versionada acompanha a sessão. O replay preservou hash e falas sem nova chamada ao modelo. |
| AI-02 (parte 2) | #55 | Fala livre no site com confirmação, correção pelo menu e destino escolhido na grade. O registro liga a leitura ao ato aplicado e recompõe a fala original no replay. A cobrança entra uma vez no teto de custo. Quinze testes Chromium passaram. |
| EVAL-01 | #56 | Rubrica cega por fala e por fatia, inclusive para avaliar um trecho gravado. As notas acompanham a sessão. O painel reúne as campanhas escolhidas e exporta métricas, incluindo custo máximo por fatia. Dezessete testes Chromium passaram. |
| EVAL-02 | #57 | Vinte cenas de ouro em cinco cenários, com testes das nove mecânicas. O executor real reutiliza a leitura, a encenação e o formato de sessões do site. A rodada técnica com Pro gravou 20 campanhas em 22 fatias, incluindo os reencontros após 72 horas. |
| EVAL-03 | #58 | Três passagens das 20 cenas, com replay conferido em 66 fatias. O Flash final teve p95 de 3,846 s e custo máximo de US$ 0,009257 por fatia. O SOM teve uma de 12 leituras sem correção. D-34 registra a calibração, as notas do maintainer e o teste cego pendentes. |

Para adiantar o trabalho durante o CI da WEB-02, AI-04, AI-03 e WEB-03 usaram o empilhamento
da seção 4.2. A publicação de PR dependente esperou a integração da WEB-02 e a comparação das
árvores do HEAD com o squash.
A EVAL-02 empilhou WEB-03, AI-02 e EVAL-01, conferiu as árvores dos squashes e foi publicada
após integrar as três dependências.

As rodadas técnicas usaram os roteiros da EVAL-02 sobre a ponta local já testada. O
[relatório da EVAL-03](<../evaluation/2026-12-17.md>) registra o Pro padrão, o Flash com
instruções revisadas e o limiar de gasto usado. O benchmark com oito personagens manteve
a PERF-01 condicional. Os registros reais foram preservados no armazenamento local.

## 9. Modelos de D-35 e repetição da EVAL-03

Em 2026-12-17, o maintainer escolheu o Gemini Decision 2 para o SOM e o DeepSeek V4.1 Flash
1214 para a encenação. O servidor passou à rota estável de decisões, com aliases de chaves e
validação da confiança nas respostas binárias. As perguntas de ato, tom, volume e tópico
foram calibradas nos roteiros, e a leitura passou a receber a descrição do ambiente natural.

A passagem calibrada das 20 cenas teve 11 de 12 leituras sem correção, p95 de 3,209 s e custo
máximo de US$ 0,005950 por fatia. As 22 fatias calibradas foram reabertas no painel. As
campanhas anteriores foram arquivadas com verificação de conteúdo para abrir a nova rodada
em **Sessões**. A avaliação mantém a rubrica do maintainer e o teste cego pendentes.
[Relatório da repetição](<../evaluation/2026-12-17.md#repetição-com-gemini-decision-2-e-deepseek-flash-1214>)

## 10. Rodada de simulação social assistida em 2026-12-17

O [índice histórico](<prompts/README.md#simulação-social-assistida>) preserva as 25 tarefas da rodada, os prompts
completos e os critérios de aceite. Foram integradas regras de memória por
perspectiva, reparação, atenção e audição, participação, urgência, vínculos
e mediação de testemunhas. O ciclo dos NPCs e o replay seguem determinísticos.
Os oito cenários foram comparados em 400 pares por versão, com zero
inferências no motor e todos os replays íntegros.
[Parecer do motor](<../evaluation/2026-12-17-social-engine-evidence.md>).

Os experimentos com inferência usaram somente o Gemini Decision 2 pela
Decisions API v1. Foram confirmadas 162 consultas por US$ 0,0078244.
O estudo da reserva conservou todos os pedidos, com suporte insuficiente
para dispensa por família. A anotação humana continua pendente. A média
do passo com oito NPCs permaneceu abaixo do gatilho de PERF-01.
[Política de avaliação e reversão](<../evaluation/2026-12-17-social-decision-policy.md>).

## 11. Planejamento da vila e pesquisa em 2026-12-18

O [PR #87](<https://github.com/frederico-kluser/ai-fantasy/pull/87>) reuniu as 20 escolhas e a primeira versão do DAG da vila. A [pesquisa recebida](<research-findings.md>) antecipou a verificação de histórias condicionadas em RET-00, conservou o retorno integrado em RET-07 e estabeleceu quatro protocolos para orientar o planejamento. O DAG foi revisto em 125 tarefas e 235 dependências. A revisão é documental. Os programas do caderno de pesquisa não foram usados para executar a simulação do produto.

A [revisão independente da pesquisa](<research-audit-2026-12-18.md>) conferiu, no [PR #90](<https://github.com/frederico-kluser/ai-fantasy/pull/90>), as referências de R01, R02, R03 e R14 que sustentam as decisões de alto custo. Confirmou as decisões do maintainer, corrigiu citações e licenças de fontes, registrou a indisponibilidade da análise LifeSim e não alterou regras, prompts, níveis ou arestas. RET-00 e APR-03 continuam “Aguarda”, dependentes de BASE-03 e APR-02. A linha PES-01 passa a concluída.

O [pré-registro das hipóteses históricas e controles](<../engineering/historical-validation.md>) fixou, no [PR #91](<https://github.com/frederico-kluser/ai-fantasy/pull/91>), dez hipóteses sobre trabalho, riqueza, moradia, população e tecnologia, com população exposta, janela, unidade, denominador, regra de observação, referência simples, comparação fora do ajuste, explicações rivais e critérios de inconclusão. Nenhuma medição da vila foi feita e a rubrica humana continua pendente. HIS-01 passa a Disponível; VIL-06 segue Aguarda porque também depende de VIL-05.

O [catálogo de fontes históricas, licenças e lacunas](<../engineering/historical-sources.md>) registrou, no [PR #94](<https://github.com/frederico-kluser/ai-fantasy/pull/94>), versão, cobertura, unidade, denominador, incerteza, direito de uso e termos de redistribuição das fontes de R12, além das populações omitidas e das exclusões com alternativa. O material de apoio está em [eval/history](<../../eval/history/README.md>), com ponteiros e exemplo sintético. Nenhum microdado pessoal foi copiado, nenhuma regra ativa mudou e nenhuma fonte virou parâmetro. HIS-01 passa a concluída; HIS-02 fica Disponível porque depende apenas de HIS-01.

O [oráculo finito de reconstrução](<../engineering/reconstruction-oracle.md>) reuniu, no [PR #95](<https://github.com/frederico-kluser/ai-fantasy/pull/95>), os casos fechados, as massas exatas, o verificador em duas direções e o contrato de âncoras para APR-01 em `eval/reconstruction/oracle/`. A década tem quatro, um e zero caminhos; a ponte de 30 dias fecha 16.378.752 padrões nas duas direções; e a reflexão binária confere 1.022 caminhos e 1.825 reflexões em 3.650 dias. O oráculo não implementa a vila, o aprendizado nem cinquenta anos, e APR-01 continua Aguarda porque VIL-07 e HIS-05 seguem pendentes. A linha RET-00 passa a concluída.

O [controle de independência da narração](<../engineering/independence-control.md>) fixou, no [PR #96](<https://github.com/frederico-kluser/ai-fantasy/pull/96>), a fronteira das portas de IA, da prosa e do cache disponíveis antes do calendário, com o pré-registro em [`eval/independence/manifest.json`](<../../eval/independence/manifest.json>) e o caso de controle em [`scripts/eval/independence.test.ts`](<../../scripts/eval/independence.test.ts>). O adaptador-armadilha, os narradores falsos alternados e o observador ausente, ativo ou em falha deixam zero chamadas de modelo; o mesmo comparador de hashes, agenda lógica e próximo sorteio serve à saída e à volta, a repetir em VIL-05 e RET-05. A referência legada e o ouro continuam verdes, a rubrica humana segue pendente e BASE-05 passa a concluída; TEM-01 fica Disponível.

A [harmonização histórica, máscaras e partições](<../engineering/historical-harmonization.md>) fixou, no [PR #97](<https://github.com/frederico-kluser/ai-fantasy/pull/97>), períodos, deflatores, faixas etárias, categorias de trabalho, incerteza documental, máscaras para as 43 variáveis de HIS-01 e partições de vila, nação (com poder e conflitos nacionais) e planeta com reservas próprias lacradas. O [manifesto executável](<../../eval/history/harmonization.json>) usa apenas exemplos sintéticos e os conversores versionados preservam origem, unidade, exposição, direitos, tipo de falta e motivo de exclusão. Nenhum recurso real foi baixado, nenhuma regra ativa mudou e nenhuma conclusão entrou nas regras; HIS-02 passa a concluída e HIS-03 segue Aguarda porque também depende de VIL-04.

## 12. Tempo, identidade e sorteios da vila em 2026-12-19

O [tempo civil e a identidade estável](<../engineering/village-time.md>) entraram no [PR #99](<https://github.com/frederico-kluser/ai-fantasy/pull/99>), com o [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>): calendário versionado em segundos inteiros, aniversários e idades derivados, regra declarada para data suprimida, ids estáveis e prazos presos à versão vigente na contratação. TEM-01 passa a concluída e TEM-02 e TEM-03 ficam Disponíveis.

Os [sorteios endereçados](<../engineering/village-draws.md>) entraram no [PR #100](<https://github.com/frederico-kluser/ai-fantasy/pull/100>), com o [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>): Philox4x32-10 sobre endereço de 128 bits e chave de campanha, rejeição limitada, suporte e massa, recibo, livro idempotente e domínios que isolam choques, decisões, desempates, encontros e busca privada. Os 31 testes do motor e os 4 testes de referência passam, incluindo os vetores publicados do Random123 e o oráculo em `BigInt`. TEM-02 passa a concluída; TEM-03 segue Disponível e TEM-04 aguarda TEM-03.

A [agenda lógica da vila](<../engineering/village-schedule.md>) entrou no [PR #101](<https://github.com/frederico-kluser/ai-fantasy/pull/101>), com o [ADR 0036](<../architecture/adr/0036-village-schedule.md>): chave `(segundo, onda, fase, evento, revisão)`, cancelamento e reagendamento por revisão, cascatas transacionais com 64 ondas, 65.536 eventos e 256 filhos por evento e diagnóstico de ciclo com a cadeia de causas. Os 13 testes do motor e os 3 de comparação passam; a comparação de lista linear, heap, ordenação e grade devolve a mesma ordem nas quatro cargas e no lote conhecido. TEM-03 passa a concluída e TEM-04 fica Disponível.

As [transações atômicas da vila](<../engineering/village-transactions.md>) entraram no [PR #102](<https://github.com/frederico-kluser/ai-fantasy/pull/102>), com o [ADR 0037](<../architecture/adr/0037-village-transactions.md>): redutor puro das fases do instante, operação idempotente por id e conteúdo, recibos de recusa e de conflito, reservas em `[start, end)`, arbitragem por direito, urgência, prazo, espera e sorteio nomeado entre iguais, registro causal sem referência ao futuro e transação privada que não publica estado parcial. Os 10 testes novos de `transactions.test.ts` passam e a suíte de `packages/engine/src/village/` chega a 104 testes; o teste do ponto de entrada confere a API pública. TEM-04 passa a concluída e TEM-05 e ARQ-01 ficam Disponíveis.

O [avanço da vila](<../engineering/village-advance.md>) entrou no [PR #103](<https://github.com/frederico-kluser/ai-fantasy/pull/103>), com o [ADR 0038](<../architecture/adr/0038-village-advance.md>): estado fechado, API pura `advanceVillage`, contadores passivos com `z = escala × nível + resto`, primeiro limiar pertinente, resultados separados (`REACHED`, `IDLE`, `THRESHOLD`, `PAUSED` e erro), histórico causal e comparação de um mês com uma referência independente de passos de 1 s. Os 14 testes novos de `advance.test.ts` passam, a suíte de `packages/engine/src/village/` chega a 118 testes e os 2 testes do cenário de um mês comparam o avanço contínuo, quatro cortes por dia, os cortes 7/43.200/86.399/86.400 e 2.592.000 passos de 1 s com o mesmo estado, histórico, restos, agenda, próxima chave e hash `9e7d2abeda31de2b`. TEM-05 passa a concluída e LAR-01 fica Disponível.

O [arquivo canônico e as projeções da vila](<../engineering/village-archive.md>) entraram no [PR #104](<https://github.com/frederico-kluser/ai-fantasy/pull/104>), com o [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>): fatos versionados com autoria, participantes, causas e gerações, campos com origem, sujeito, causa, leitores e instante de visibilidade, cópias privadas com ocorrência, percepção, recebimento, versão alegada e linhagem, diagnósticos técnicos separados e projeções autorizadas com aliases locais e versão. Os 10 testes novos de `archive.test.ts` passam e a suíte de `packages/engine/src/village/` chega a 114 testes; com `src/index.test.ts`, são 117. O `npm run coverage` passou com 4.001 testes e o `coverage:diff` mediu 63,66% das linhas novas. ARQ-01 passa a concluída e, com TEM-05 já integrada, ARQ-02 fica Disponível. Nenhuma regra econômica, rota ou gravação de arquivo foi adicionada.

O [esquema de fundação, dos moradores, domicílios e locais funcionais](<../engineering/village-foundation.md>) entrou no [PR #105](<https://github.com/frederico-kluser/ai-fantasy/pull/105>), com o [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>): calendário e registro de identidades de TEM-01, duas famílias em dois domicílios, três casas (uma vazia), oficina, praça, parentesco acíclico, presença, residência, propriedade e acesso separados, capacidade de residências e de ocupação simultânea, ofertas com conhecimento explícito, ocupação com fim exclusivo, validação estrita e mudança doméstica de endereço que preserva a identidade. O caso reproduzível está em [eval/village/foundation](<../../eval/village/foundation/README.md>). Os 24 testes novos de `foundation.test.ts` e os 4 do cenário `scripts/eval/village-foundation.test.ts` passam; `npm test` tem 4.045 testes em 227 arquivos, `npm run coverage` mede 90,57% de linhas e 79,25% de ramos, `coverage:diff` mede 90,26% das linhas novas, e lint, typecheck e docs:lint passam. LAR-01 passa a concluída; LAR-02, LAR-04 e VID-01 ficam Disponíveis. Nenhuma regra econômica, rota, persistência ou modelo foi adicionada.

As [visitas, a presença e os encontros locais](<../engineering/village-visits.md>) entraram no [PR #107](<https://github.com/frederico-kluser/ai-fantasy/pull/107>), com o [ADR 0042](<../architecture/adr/0042-village-visits-and-local-encounters.md>): estado canônico versionado com estadias de jornada, visita, descanso e lazer, mudança de local como evento lógico com tempo de indisponibilidade configurável, índice de presença sobre a ocupação inicial e as estadias, encontros com atenção separada da presença e interseção comum de lugar e horário, e lembranças privadas registradas no arquivo e nas projeções de ARQ-01. O caso reproduzível está em [eval/village/visits](<../../eval/village/visits/README.md>) e cobre a porta fechada, os compromissos coincidentes, a saída da oficina antes do segredo, o ciclo de lugares e os horários escalonados. Os 14 testes novos de `visits.test.ts` e os 4 de `scripts/eval/village-visits.test.ts` passam; `npm test` tem 4.076 testes em 231 arquivos, `npm run coverage` mede 90,73% de linhas e 78,75% de ramos, `coverage:diff` mede 89,18% das linhas novas, e lint, typecheck e docs:lint passam. LAR-02 passa a concluída e LAR-03 fica Disponível; LAR-05 e LAR-06 seguem Aguarda porque LAR-04 ainda não está concluída na main. Nenhuma regra econômica, de direito de moradia ou de conversa foi adicionada.

Os [pontos de restauração e o replay incremental da vila](<../engineering/village-checkpoints.md>) entraram no [PR #106](<https://github.com/frederico-kluser/ai-fantasy/pull/106>), com o [ADR 0041](<../architecture/adr/0041-village-checkpoints.md>): instantâneo versionado e assinado com relógio, transação completa, agenda lógica com cancelamentos, contadores com restos, pausa, fronteira do arquivo, posição no log e versões; log por páginas com registros reaplicáveis `ADVANCE`/`PAUSE`, decisões da regra, histórico causal, manifesto confirmado e verificação por segmento; retomada que lê só o sufixo por páginas, compara decisões, causas, efeitos, próximo despertar e hash e aponta a primeira divergência com o prefixo íntegro; leitura integral de referência e codec canônico com esquemas estritos. O arquivo de exemplo está em [eval/village/checkpoints](<../../eval/village/checkpoints/README.md>). Os 10 testes novos de `checkpoint.test.ts` e os 3 do cenário passam; o `npm run coverage` passou com 4.058 testes em 229 arquivos, 90,31% de linhas e 78,47% de ramos, e o `coverage:diff` mediu 84,38% das linhas novas. A branch foi sincronizada com a `main` por merge, preservando LAR-01. ARQ-02 passa a concluída e ARQ-03 fica Disponível, com a persistência durável em blocos, rotas e compressão ainda por fazer. Nenhuma regra econômica, apresentação ou gravação de servidor foi adicionada.

Os [livros de recursos, moeda e obrigações da vila](<../engineering/village-ledgers.md>) entraram no [PR #109](<https://github.com/frederico-kluser/ai-fantasy/pull/109>), com o [ADR 0043](<../architecture/adr/0043-village-ledgers.md>): unidades inteiras por recurso (`CURRENCY`/`GOODS`), contas de moradores e famílias, lançamentos de partidas dobradas com origem e destino (`OPENING`, `PRODUCTION`, `LOSS`, `TRANSFER`, `LOAN`, `PAYMENT`), reservas `0 ≤ R ≤ X` com saldo livre, obrigações com liquidação parcial, primeiro empréstimo com vencimento resolvido por TEM-01 (`contractDeadline`), chaves de operação idempotentes com hash de conteúdo e conflito `OPERATION_CONFLICT`, razão de recursos com fechamento por recurso e fonte, consultas por conta, pessoa, família e obrigação, esquemas estritos e conferência semântica. Na prova de mesa, o empréstimo de 130 deixa 150, 0 e dívida/direito 130; o pagamento de 60 deixa 90, 60 e 70; reaplicar o mesmo recibo devolve o recibo anterior e a mesma chave com 50 é recusada; dois pagamentos simultâneos de 70 quitam uma vez e recusam o outro como `OBLIGATION_SETTLED`; a perda de 8 de alimento com 4 reservados é recusada (`INSUFFICIENT_FREE`, 6 livres) e, após liberar, fecha o alimento em 7 = 10 + 5 − 8. O caso reproduzível está em [eval/village/ledgers](<../../eval/village/ledgers/README.md>). Os 12 testes novos de `ledger.test.ts` e os 7 do cenário passam; `npm test` tem 4.128 testes em 235 arquivos, `npm run coverage` mede 90,58% de linhas e 77,79% de ramos, `coverage:diff` mede 88,88% das linhas novas, e lint, typecheck, docs:lint, governança e licenças passam. A branch foi sincronizada com a `main` por merge (ARQ-02, ADR 0041, LAR-02, ADR 0042, e VID-01, ADR 0044). LAR-02, VID-01 e LAR-04 passam a concluídas; LAR-05 e LAR-06 ficam Disponíveis. Nenhum mercado, herança, juros, mora, persistência ou modelo foi adicionado.

Os [estágios de vida, a capacidade funcional e a incerteza de nascimento](<../engineering/village-life-stages.md>) entraram no [PR #108](<https://github.com/frederico-kluser/ai-fantasy/pull/108>), com o [ADR 0044](<../architecture/adr/0044-village-life-stages-and-functional-capacity.md>): estado versionado com o calendário de TEM-01, nascimento exato, intervalo explícito com uma imputação `MIDPOINT` gravada uma vez ou fundador sem data com posição declarada; perfil 1 de 16 passos de idade com etapa, capacidade funcional e dependência de cuidados derivada de `selfCare` e `mobility`; posição guardada como valor de decisão, transições únicas no aniversário observado, eventos ordenados do calendário de vida e validação estrita. O caso reproduzível está em [eval/village/life](<../../eval/village/life/README.md>). Os 31 testes novos de `life.test.ts` e os 2 do cenário `scripts/eval/village-life.test.ts` passam; `npm test` tem 4.109 testes em 233 arquivos, `npm run coverage` mede 90,79% de linhas e 78,65% de ramos, e `coverage:diff` mede 93,06% das linhas novas. Lint, typecheck, docs:lint e governança passam. A branch foi sincronizada com a `main` por merge, preservando ARQ-02 e LAR-02. VID-01 passa a concluída; VID-04 fica Disponível e VID-02 segue Aguarda porque LAR-06 ainda não está integrada. Nenhuma regra clínica, de óbito, fertilidade, persistência ou modelo foi adicionada.

O [armazenamento local em blocos da vila](<../engineering/village-storage.md>) entrou no [PR #110](<https://github.com/frederico-kluser/ai-fantasy/pull/110>), com o [ADR 0045](<../architecture/adr/0045-village-chunked-storage.md>): bloco canônico com `payloadBytes` e `blockBytes` verificados e digest encadeado por etiqueta de domínio; manifesto imutável por revisão com `previousRoot`, `root` e confirmação; índice atômico com ponteiro, resumos e recibos; revisão esperada; chave de idempotência guardada só como digest; conflitos tipados `BLOCK_MISSING`, `REVISION_CONFLICT` e `IDEMPOTENCY_CONFLICT`; rotas locais em `/api/village` com JSON canônico ou gzip, limite de sessão nas duas pontas da compressão e log sem payload nem chave; separação explícita entre `HISTORY`, `PROJECTION` e `PRESENTATION`; e o guia de recuperação. O script [eval/village-storage](<../../scripts/eval/village-storage.ts>) mede pedido, descomprimido e armazenado com dados repetidos, variáveis e um total de 34.603.008 bytes em três blocos, além do corpo único de 32 MiB + 1 recusado com 413. Os 14 testes novos de `storage.test.ts`, os 21 de `village-routes.test.ts`, o de `village-store.test.ts` e os 2 de `scripts/eval/village-storage.test.ts` passam; o `npm run coverage` passou com 4.114 testes em 235 arquivos, 90,62% de linhas e 78,42% de ramos, e o `coverage:diff` mediu 88,19% das linhas novas. A branch foi sincronizada com a `main` por merge, preservando LAR-02 e VID-01. ARQ-03 passa a concluída e ARQ-04 fica Disponível. Nenhuma regra econômica, apresentação ou regra do motor foi alterada.

Os [encontros locais embutidos no tempo da vila](<../engineering/village-encounters.md>) entraram no [PR #111](<https://github.com/frederico-kluser/ai-fantasy/pull/111>), com o [ADR 0046](<../architecture/adr/0046-village-local-encounters.md>): projeção versionada com atenção, presentes, elenco limitado a oito, transbordo visível, observadores e acesso separados; ligação explícita do personagem `i` da cena ao residente `cast[i]` com `offstage` preservado; decisão dos atos e silêncios separada dos ticks pela metade de decisão do passo legado; continuação serializável com comando decidido, ouvintes da emissão, ticks pendentes, resto corporal e próximo instante; intercalamento de chegada, urgência e cobrança nos seus instantes, com cancelamento dos ticks futuros de uma fala de 15 s interrompida aos 7 s e resto corporal de 2 s; fatos temporais e cópias privadas no arquivo de ARQ-01; paridade exata com `step` sem eventos externos; e vencimento da vila processado uma vez no mesmo instante, sem pausa nem duração duplicada. O caso reproduzível está em [eval/village/encounters](<../../eval/village/encounters/README.md>). Os 15 testes novos de `encounter.test.ts` e os 7 de `scripts/eval/village-encounters.test.ts` passam; `npm test` tem 4.150 testes em 237 arquivos, `npx vitest run --coverage --maxWorkers=4` mede 90,76% de linhas e 77,64% de ramos, `coverage:diff` mede 94,90% das linhas novas, e lint, typecheck e docs:lint passam. A branch foi sincronizada com a `main` por merge, preservando LAR-04, VID-01, ARQ-02, LAR-02 e ARQ-03. LAR-03 passa a concluída; PSI-01 fica Disponível porque LAR-03 e ARQ-02 estão concluídas, e LAR-07 segue Aguarda porque LAR-05, LAR-06 e ARQ-04 ainda não estão. Nenhuma regra econômica, de moradia, de narração ou do modo conversa foi alterada; o mercado completo, a sucessão patrimonial, as rotas e a persistência continuam fora desta etapa.
