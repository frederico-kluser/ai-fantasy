# Referência legada de conversa — manifesto e conferência

> **BASE-02 · 2026-12-18.** Congela a referência da modalidade de conversa descrita na
> [linha de base da vila](<village-baseline.md>). O manifesto executável está em
> [`eval/legacy/manifest.json`](<../../eval/legacy/manifest.json>), com recibos em
> `eval/legacy/receipts/` e gravações de apoio em `eval/legacy/fixtures/`. O contrato observável da vila está em
> [village.md](<../architecture/village.md>) e a decisão em
> [ADR 0033](<../architecture/adr/0033-village-and-world.md>). Este documento não altera o motor
> legado nem reescreve cenas, ouro, coortes ou campanhas publicadas.

## 1. O que fica congelado

A versão de referência é a `main` em `1c1a951` (2026-12-18), com o Hermeneutic Core `0.12.0`,
os presets `0.1.0` e o formato de sessão `1`. O manifesto inventaria **53 arquivos** do acervo:

| Grupo | Arquivos | Formato e versão fixados | Hashes e sementes guardados |
| --- | ---: | --- | --- |
| `eval/scenes/` | 20 | Configuração de cena por roteiro, nas duas sementes da cena | `sha256` do arquivo; `castSeed`, `sceneSeed` e, quando existe, `nextSceneSeed` |
| `eval/golden/` | 20 | Transcrição simbólica `slice 0..n`, com `engineVersion` e `presetsVersion` no cabeçalho | `sha256` do arquivo; hashes do mundo e do tick 0, passos e hash final de cada fatia lidos pelo recibo de ouro |
| `eval/social/` | 11 | Catálogo e aberturas sociais, observações de 17/12 e lotes de decisão | `sha256`; sementes 11/1..50 e 101/202; contagens de pares, casos e células |
| Fixtures do motor | 2 | `three-characters.session.jsonl` e `three-characters.golden.jsonl` | `sha256`; sementes 11/23, passos, tick e hash final |

Os oito fluxos são fixados no manifesto na ordem do
[modelo de simulação §15](<../architecture/simulation-model.md#15-aleatoriedade-replay-e-forçar-caminho>):
`generation`, `setup`, `turn`, `choice`, `signal`, `perception`, `resolution` e `leave`. Cada
recibo de caso guarda as **quatro palavras iniciais e finais** de cada fluxo, além do estado das
cópias privadas e dos compromissos. Sementes, comandos e cópias também estão congelados por caso,
não só no manifesto: o teste ou uma revisão posterior compara o recibo inteiro, passo a passo.

Os recibos de `0.12.0` foram extraídos do leitor que já existia (replay de sessão e leitura do
ouro), antes das mudanças desta tarefa; o verificador novo apenas compara. Os recibos de `0.2.0`
vêm do leitor anterior à referência atual, a partir da fixture preservada de
`e0613dbad83672d92829e5bcc53121b4524575bb`; eles ficam congelados como dado histórico e **não** são
recalculados pelo leitor de `0.12.0`.

## 2. Controles determinísticos e métricas exploratórias

O manifesto separa as duas classes; o campo `controls` e o campo `exploratoryMetrics` não se
misturam.

| Grupo | Classe | O que verifica | Limite |
| --- | --- | --- | --- |
| Cenas e ouro `eval/scenes` + `eval/golden` | Controle determinístico | Entradas, sorteios, eventos, hashes e oito fluxos da versão gravada, sem rede; `npm run eval:fake` regenera o ouro simbólico | Não mede naturalidade nem converte o motor de conversa em vila |
| Casos de sessão em `eval/legacy` | Controle determinístico | Comandos tipados, hash por passo, tick, cópias privadas, compromissos, fluxos e recibo final | Não prova plausibilidade histórica nem substitui a rubrica humana |
| Coortes `eval/social/observations/composed-2026-12-17.json` | Métrica exploratória | 400 pares e 800 execuções de `0.2.0` e `0.12.0`; hashes, sementes, saídas e primeiro desvio | Mede a rodada e a diferença entre revisões; não é oráculo de 50 anos |
| Perfil `eval/social/observations/2026-12-17-benchmark.json` | Métrica exploratória | Média, p95, heap, log e rastro por máquina e perfil | Tempo de parede e heap não são contrato de semântica |
| Lotes de decisão `eval/social/decisions/` | Métrica exploratória | Referências e respostas de classificação tipada fora do estado | Resposta de modelo não é entrada validada do motor |
| Rubrica humana | Pendente | Naturalidade, coerência e fatos inventados em [2026-12-17.md](<../evaluation/2026-12-17.md>) | Permanece pendente; nenhum número simbólico a substitui |

## 3. Casos escolhidos

Cinco casos estão em `eval/legacy/manifest.json`; os quatro primeiros são reproduzidos pelo
leitor de sessão `session-log-v1` (0.12.0) e o quinto é a recusa de versão da referência anterior.
Os arquivos estão em `eval/legacy/receipts/` e as gravações novas em `eval/legacy/fixtures/`.

| Caso | Tema | Origem e sementes | Passos · tick final | Recibo |
| --- | --- | --- | ---: | --- |
| `manual` | Atuação manual e gravada | `three-characters.session.jsonl` do motor; 11/23 | 12 · 13 | `ae5c755aaf5f2320` |
| `secret-parts` | Segredo ouvido por partes | Cena 07, sementes 11/23 | 3 · 6 | `4291a79092461358` |
| `retraction` | Retratação dirigida a um só ouvinte | Cena 07, sementes 11/23 | 4 · 6 | `e4ffe89e8e4e8ed1` |
| `promise` | Promessa aceita e vigente | Cena 08, sementes 11/23 | 5 · 3 | `92982eeedcda7a40` |
| `previous-version-0.2.0` | Versão anterior, recusada pelo leitor atual | `e0613db`, 11/23 | 12 · 14 | `52ee948446a61e75` |

- **Atuação manual.** A gravação original exercita `TAKE_TURN`, `PLAYER_ACT`, `FORCE_DRAW`,
  `SET_CONTROL` e `SET_DRAW_MODE`; há chamadas de modelo registradas, mas o replay **nunca** as
  repete. A semente e os comandos tipados produzem o mesmo hash final sem rede.
- **Segredo ouvido por partes.** A cópia privada da personagem 2 conserva o fragmento do novo ato
  (fato 1) com perspectiva `FRAGMENT` e não recebe a cópia detalhada do fato 0; os personagens 0 e
  1 conservam `DIRECT` e `TOLD` do fato 0. O recibo guarda as cópias inteiras, não só a contagem.
- **Retratação.** O jogador 0 diz uma versão falsa aos dois ouvintes e depois corrige só o ouvinte
  1. No recibo final, o ouvinte 1 tem a crença revista para `version: 2` e responsável `[0]`; o
  ouvinte 2 mantém `version: 1`, `offenders: []`, e vê o novo ato apenas como `SEEN`, sem `TOLD`.
  É a mesma regra de retratação privada descrita em
  [2026-12-17-belief-revision.md](<../evaluation/2026-12-17-belief-revision.md>).
- **Promessa.** O jogador 0 faz `OFFER` de `PROMISE` e o personagem 1 responde `ACCEPT` no mesmo
  turno. Os dois lados guardam um compromisso `ACTIVE`, com `dueSlice: 2`, e ninguém mais recebe
  cópia privada dele. A promessa continua sendo um teste de regra, não uma medida de naturalidade.
- **Versão anterior.** A fixture de `0.2.0` tem 12 passos e 14 ticks, não 13: os ticks são uma
  grandeza à parte. O leitor de `0.12.0` a recusa com `ENGINE_VERSION` antes de qualquer escrita.

## 4. Versões, tolerância e recusa

| Situação | Regra | Onde está no manifesto | Evidência |
| --- | --- | --- | --- |
| Mesma versão, mesmo caso | Igualdade exata de comandos, hashes por passo, hash final, tick, fluxos, cópias privadas e compromissos | `tolerance.sameVersion` | `verifyLegacyReference` e casos `manual`, `secret-parts`, `retraction`, `promise` |
| Apresentação textual | Fora do hash; o replay usa a transcrição gravada ou a apresentação preservada, sem regenerar texto pago | `tolerance.sameVersion.presentation` | Arquivo de sessão e `session-presentation` |
| Chamada de IA | Gravada e lida como entrada; nunca repetida no replay | `tolerance.sameVersion.aiCalls` | Caso `manual`; nenhuma rede no teste |
| Outra versão de motor, presets ou formato | Não há comparação tolerante: cada versão tem seus próprios recibos; o leitor atual recusa antes de alterar o arquivo e devolve diagnóstico | `tolerance.otherVersion` | `previous-version-0.2.0`; mutação de sementes com `9.9.9` no teste |
| Recibos do leitor anterior (`0.2.0`) | Ficam congelados como dados históricos, sem recalcular pelo leitor atual | `versions` (`frozen-previous`) | `eval/legacy/receipts/previous-version-0.2.0.json` |
| Primeira divergência | A conferência para no primeiro passo cujo hash diverge e devolve o passo, o esperado e o observado | `HASH_MISMATCH` do leitor | `openLegacySession` e o verificador |

O leitor de sessão só aceita `formatVersion: 1`, `engineVersion: "0.12.0"` e `presetsVersion:
"0.1.0"`. O verificador do leitor de ouro só aceita as versões da referência no cabeçalho de cada
fatia. Sessão de
`0.2.0` ou versão desconhecida retorna `ENGINE_VERSION`/`PRESETS_VERSION`/`FORMAT_VERSION`; o
arquivo original não é aberto para escrita em nenhum caminho. A conferência não faz migração nem
“tolerância aproximada” de hash.

## 5. Passo e intervalo de cinco segundos

Um **passo** é um ponto de decisão (`step` no registro); um **tick** é o intervalo de ficção de
cinco segundos (`TICK_SECONDS = 5`). Um passo pode consumir zero, um ou vários ticks: a fala de
quinze segundos interrompida aos sete preserva o primeiro tick de cinco segundos e os dois
restantes, sem repetir o tick já encerrado. O manifesto guarda `reference.clock.tickSeconds = 5`,
bem como `steps` e `finalTick` de cada caso e o tick depois de cada comando em
`typedCommands`. A conferência confere os dois contadores sem os misturar.

| Caso | Passos | Tick final | Leitura |
| --- | ---: | ---: | --- |
| `manual` | 12 | 13 | 12 decisões; um passo avançou mais de um tick |
| `secret-parts` | 3 | 6 | 3 atos ao longo de 6 ticks |
| `retraction` | 4 | 6 | mentira e correção com ticks próprios |
| `promise` | 5 | 3 | promessa e aceite em 3 ticks |
| `previous-version-0.2.0` | 12 | 14 | mesma fixture antiga com contagem própria |

## 6. Como conferir

```text
npm run eval:legacy
npx vitest run --project scripts scripts/eval/legacy.test.ts
npm run eval:fake
```

`npm run eval:legacy` lê o manifesto, confere os 53 `sha256`, os 20 recibos de ouro e os cinco
casos; sai com `0` quando todos repetem e com `1` mostrando o primeiro diagnóstico. O teste
`scripts/eval/legacy.test.ts` cobre o mesmo caminho e os casos listados em §7. `npm run eval:fake`
continua sendo o controle das 20 cenas douradas, sem rede e sem chave. Nenhum dos comandos chama
OpenRouter, lê relógio real ou grava o arquivo de origem.

## 7. Roteiro de conferência da revisão histórica

1. **Fixar a referência.** Confira `reference.revision` (`1c1a951`), `engineVersion` (`0.12.0`),
   `presetsVersion` (`0.1.0`), `sessionFormatVersion` (`1`), `campaignFormatVersion` (`1`) e
   `presentationFormatVersion` (`1`) no manifesto e nas constantes do motor. O verificador falha
   com `REFERENCE_MISMATCH` se eles se separarem.
2. **Conferir o acervo.** Recalcule o `sha256` dos 53 arquivos do inventário; confira contagens de
   cenas, ouro e lotes. Nenhum deles pode ser reescrito para fazer o teste passar.
3. **Repetir o ouro.** Execute `npm run eval:fake` e confira as 20 transcrições; o leitor de ouro
   do verificador repete `worldHash`, `hash` do tick 0, passos e hash final de cada fatia.
4. **Repetir as sessões.** Execute `npm run eval:legacy`. Para cada caso suportado, compare os
   comandos tipados, os hashes por passo, o hash final, o tick, as cópias privadas, os
   compromissos e os oito fluxos. O primeiro hash divergente deve retornar seu número de passo e os
   valores esperado/observado.
5. **Conferir a perspectiva.** No caso `secret-parts`, a cópia do ouvinte parcial tem `FRAGMENT` no
   novo ato; no caso `retraction`, só o ouvinte que recebeu a correção revê a crença. Guarde as
   cópias privadas, não apenas as contagens.
6. **Recusar a versão errada.** Abra `previous-version-0.2.0` com o leitor atual e confirme o
   diagnóstico `ENGINE_VERSION` (`recorded: 0.2.0`, `current: 0.12.0`). Repita a abertura depois
   de trocar as sementes e a versão para `9.9.9`: a recusa continua antes de qualquer alteração,
   e o `sha256` do arquivo permanece o mesmo. Trocar as sementes da fixture `0.12.0` sem mudar a
   versão deve parar em `WORLD_MISMATCH`.
7. **Registrar o limite humano.** Se a conferência pedir naturalidade, coerência ou fatos
   inventados, registre que a rubrica humana continua pendente; não a substitua por ouro, hash ou
   contagem.
8. **Se divergir, preservar.** Não regrave o original nem o recibo para esconder a divergência.
   Identifique a primeira entrada divergente, conserve o arquivo, repita o caso afetado e anexe a
   evidência ao PR; uma correção de regra exige versão nova, ADR e caso de regressão.

## 8. Lista de testes da tarefa

- `given the frozen manifest when verifying the reference then every supported reader repeats its receipts` — `verifyLegacyReference`.
- `given the frozen manifest when reading it then versions, eight streams, controls and metrics are distinct`.
- `given the recorded manual session when opening it twice then the typed commands and receipts repeat exactly` — repetir uma sessão gravada.
- `given the secret heard in parts when reading the frozen copies then direct, told and fragment perspectives survive` — segredo ouvido por partes.
- `given the retraction case when reading the frozen copies then only the listener who heard the correction revises it`.
- `given the promise case when reading the frozen copies then both parties retain the active promise`.
- `given the previous-version recording when opening it then the reader refuses with ENGINE_VERSION and preserves the file` — abrir registro de outra versão.
- `given the old recording with swapped seeds and unknown version when reopening it then the version is refused before changing the file` — trocar o sorteador e reabrir com versão desconhecida.
- `given a current recording with its seeds swapped when opening it then it stops with WORLD_MISMATCH without touching the file`.
- `given every golden transcript when reading its receipts then versions and hashes match the frozen inventory`.

Cenários mais raros (formato `2`, ouro fora de ordem, inventário ausente) ficam na seção
BASE-02 do [backlog de cenários](<test-backlog.md>) e não bloqueiam este PR (D-32, ADR 0022).

## 9. Evidência dos critérios de aceite

| Critério | Evidência |
| --- | --- |
| Mesma versão reproduz todos os casos catalogados sem rede | `npm run eval:legacy` confere 5 casos e 20 transcrições; os testes repetem a fixture manual, o segredo, a retratação e a promessa; os hashes finais estão em §3; nenhuma chamada de rede ou de modelo |
| Versão incompatível produz diagnóstico sem sobrescrever o original | Testes de `previous-version-0.2.0` e de sementes trocadas com `9.9.9` conferem `ENGINE_VERSION` e o `sha256` inalterado; troca de sementes em `0.12.0` retorna `WORLD_MISMATCH` |
| Cada leitor suportado repete exatamente seus recibos; o outro recusa a versão antes de alterar o arquivo | `session-log-v1` (0.12.0) repete os quatro casos; `golden-symbolic-v1` (0.12.0) repete os 20 ouros; o leitor de `0.2.0` fica congelado como dado e o leitor atual recusa a versão |
| Regras preservadas | Nenhum arquivo de `packages/engine` foi alterado; determinismo, perspectiva e replay sem IA continuam sendo os do motor; o ouro e as coortes publicadas não foram reescritos |
| Limites | O recibo antigo de `0.2.0` é evidência congelada, não uma segunda execução do motor antigo; a rubrica humana permanece pendente; a vila não é medida aqui |

## 10. Limites e reversão

Este PR só acrescenta manifesto, recibos, fixtures de apoio, leitor de conferência, script e
documentação. Não há migração de campanha, reescrita de `eval/golden`, `eval/social` ou dados
publicados, nem dependência nova. Reverter o PR restaura os documentos e controles anteriores sem
perder campanhas ou o motor legado. Uma divergência de hash ou uma versão nova de regra exige
novo caso/recibo e versão explícita, nunca sobrescrita do arquivo original.
