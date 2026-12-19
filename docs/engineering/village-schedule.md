# Agenda lógica e eventos da vila

> **TEM-03 · 2026-12-19.** Fixa a agenda lógica da vila, a ordem do mesmo instante, o protocolo de
> cancelamento e reagendamento e os limites de cascata. O contrato observável está no
> [contrato da vila](<../architecture/village.md>) §3.4 e §8; a decisão estrutural está no
> [ADR 0036](<../architecture/adr/0036-village-schedule.md>). O módulo fica em
> `packages/engine/src/village/schedule.ts` e `schedule-run.ts`, exportado por
> `@ai-fantasy/engine`. A comparação de estruturas está em
> [`scripts/eval/village-schedule.ts`](<../../scripts/eval/village-schedule.ts>) e a evidência em
> [avaliação da agenda](<../evaluation/2026-12-19-tem-03-village-schedule.md>).

## 1. Escopo e autoridade

A agenda decide **quando** um evento lógico existe, em que ordem ele é processado, quando uma
revisão o substitui e quando uma cascata deve parar. Ela não decide quem tem direito a uma
vaga ou a um saldo (TEM-04), não escolhe atos econômicos nem culturais, não avança até uma data
sem varrer segundos vazios (TEM-05), não executa regras de conversa e não grava arquivos. O
núcleo continua com inteiros e dados validados; a persistência pertence às tarefas de arquivo e
o servidor.

**Sinal de bloqueio.** A ordem depender de uma coleção ou existir um ciclo silencioso. **Retomada.**
Isolar o instante, declarar a prioridade, repetir com a lista linear e com a ordem de inserção
invertida e anexar a evidência.

## 2. Chave, identidade e ordem

Um `ScheduleEntry` tem seis campos:

| Campo | Regra |
| --- | --- |
| `eventId` | `VillageFactId` de TEM-01: inteiro seguro ≥ 0, identidade estável do evento. |
| `revision` | Inteiro de 1 a 4.294.967.295; o agendamento novo nasce em 1 e cada reagendamento incrementa. |
| `instant` | Segundo da campanha: inteiro seguro ≥ 0. |
| `wave` | Onda causal dentro do instante: inteiro de 0 ao teto do perfil (padrão 63). |
| `phase` | Uma das sete fases declaradas abaixo. |
| `cause` | Causa imediata `{ eventId, revision }` ou `null` quando veio de fora de um lote. |

A chave total é `(instant, wave, phase, eventId, revision)`: o segundo, a onda causal, a fase,
a identidade do evento e a revisão. O comparador `compareScheduleEntries` é total sobre entradas
válidas. A fase é ordenada pela posição na tabela:

| Posição | Fase | Contrato §3.4 |
| ---: | --- | --- |
| 0 | `CLOSE_INTERVALS` | encerrar intervalos e liberar reservas |
| 1 | `APPLY_SHOCKS` | aplicar choques e mudanças de elegibilidade |
| 2 | `SETTLE_TRANSFERS` | liquidar transferências válidas |
| 3 | `ASSESS_OVERDUE` | apurar obrigações vencidas |
| 4 | `FREEZE_READINGS` | congelar as leituras |
| 5 | `COLLECT_INTENTS` | recolher intenções |
| 6 | `ARBITRATE` | arbitrar |

A `ScheduleAgenda` guarda `entries` (somente revisões pendentes, ordenadas pela chave) e
`cancelled` (o marcador da última revisão cancelada de cada evento, ordenado por `eventId`). Não
há fantasma de revisão superada nem de evento cancelado na fila: a invalidação é imediata. A
inversão da ordem de inserção produz a mesma agenda e a mesma ordem de processamento.

## 3. Protocolo de agendamento, cancelamento e reagendamento

| Operação | Pré-condição | Efeito | Falhas |
| --- | --- | --- | --- |
| `scheduleEvent` | O `eventId` não está pendente nem cancelado e o instante tem vaga. | Cria a revisão 1 na onda 0, com a causa nula. | `EVENT_EXISTS`, `EVENT_LIMIT`, `INVALID_*` |
| `rescheduleEvent` | Há revisão pendente com a `expectedRevision` informada. | Cria a revisão seguinte, remove a entrada antiga e conserva a causa. No mesmo instante, mantém a onda; em outro instante, começa na onda 0. | `EVENT_CANCELLED`, `STALE_REVISION`, `REVISION_EXHAUSTED`, `EVENT_LIMIT`, `UNKNOWN_EVENT`, `INVALID_*` |
| `cancelEvent` | Há revisão pendente ou marcador do evento. | Remove a entrada da revisão corrente, grava o marcador e devolve `CANCELLED`. Repetir a mesma revisão devolve `ALREADY_CANCELLED` com a mesma agenda; revisão vencida devolve `STALE` sem mudar nada. | `UNKNOWN_EVENT`, `INVALID_*` |

O protocolo usa revisão esperada para que um comando antigo não cancele nem reagende uma
revisão mais nova. Cancelar depois de reagendar a revisão anterior é inócuo (`STALE`); a revisão
corrente continua viva. Um evento cancelado não é reaberto por `rescheduleEvent`
(`EVENT_CANCELLED`): a regra nova pede outro `eventId`. O evento já processado não fica na agenda;
seu histórico pertence aos fatos e recibos, não a uma lista de fantasmas.

Os erros esperados são valores. `ScheduleError` traz `code`, `eventId`, `instant`,
`previousRevision` e `chain` quando aplicáveis; nenhum erro deixa agenda parcial publicada.

## 4. Cascatas, ondas e limites

`runInstant(agenda, instant, rule, limits?)` processa um instante inteiro. `rule` é uma função
pura que recebe a entrada consumida e devolve ações (`SCHEDULE`, `RESCHEDULE` ou `CANCEL`). A
execução:

1. recusa um instante inválido e recusa correr enquanto há entrada pendente num segundo anterior
   (`EARLIER_EVENT_PENDING`);
2. percorre as ondas de 0 ao teto e, em cada onda, as fases na ordem da tabela;
3. retira **juntas** as entradas pendentes do par `(instante, onda, fase)` e as considera
   consumidas; as ações de uma regra só ficam visíveis na fase ou onda seguinte;
4. aplica as ações em ordem determinística e devolve, no sucesso, a agenda nova e as entradas
   consumidas na ordem de processamento.

Um filho agendado ou reagendado no mesmo instante entra na onda `pai + 1`; num instante futuro,
entra na onda 0; num instante anterior ao lote, é `PAST_INSTANT`. Um evento instantâneo que se
reagenda aparece na onda seguinte até o teto; ultrapassar o teto é `CASCADE_LIMIT`, não um
adiamento para o segundo seguinte. O erro devolve a cadeia de causas (da raiz ao pai que tentou
a ação) e, no reagendamento, a revisão anterior do alvo. Toda a execução usa uma cópia privada do
instante: qualquer falha devolve o diagnóstico e a agenda original, sem publicar estado parcial.

Os limites padrão são parâmetros de teste de R04, exportados em `DEFAULT_SCHEDULE_LIMITS`:

| Limite | Padrão |
| --- | ---: |
| Eventos processados ou propostos por instante | 65.536 |
| Filhos (ações) por evento | 256 |
| Onda causal máxima | 63 (64 ondas, 0 a 63) |

O teto de eventos conta as entradas iniciais do instante mais cada proposta dirigida a ele; para
instantes futuros, conta as entradas pendentes no instante alvo depois de remover a revisão
substituída. O teto de filhos é conferido antes de expandir qualquer ação. O perfil pode baixar
os três limites em `ScheduleLimits`; os padrões acima são o contrato inicial até um perfil
declarar outro.

**Decisões locais.** O limite de 256 filhos por evento é escolha desta etapa (R04 exige um limite,
não fixa o número). A agenda canônica usa lista ordenada com invalidação imediata, não um heap
com remoção preguiçosa, para que o estado lógico não dependa da ordem de inserção; a comparação
da seção 5 mede o heap e a lista linear como alternativas e confirma a mesma ordem. Uma ação
sobre uma entrada já retirada para o par `(instante, onda, fase)` não a desfaz: a entrada retirada
completa a fase e o reagendamento, se houver, cria a revisão seguinte para a onda seguinte.
Reagendar para o mesmo instante pela API externa preserva a onda; um novo instante começa na
onda 0. O processamento de um evento já realizado não é lembrado pela agenda; um `eventId` não
tem de ser reutilizado depois de processado pelo registro de identidade de TEM-01, não pela
fila.

## 5. Comparação de estruturas

[`scripts/eval/village-schedule.ts`](<../../scripts/eval/village-schedule.ts>) gera cargas
sintéticas e determinísticas nos quatro casos de R04 e num lote conhecido, e compara a ordem
processada por quatro estratégias: lista canônica de referência com busca linear do próximo
(removendo o escolhido), heap binário mínimo com remoção preguiçosa, ordenação única do lote
conhecido e grade por instante com baldes ordenados. As métricas são contagens determinísticas de
comparações de chave, registros varridos e fantasmas removidos pelo heap; não usam relógio. O
teste [`scripts/eval/village-schedule.test.ts`](<../../scripts/eval/village-schedule.test.ts>)
confere a paridade das ordens e a repetibilidade.

Saída de `node scripts/eval/village-schedule.ts` em 2026-12-19, com 2.048 entradas:

| Carga | Lista linear (varreduras / comparações) | Heap (comparações / fantasmas) | Lote conhecido (ordenação / grade) | Paridade |
| --- | --- | --- | --- | --- |
| Esparsa | 131.040 / 128.992 | 22.451 / 0 | — | Sim |
| Simultânea | 2.098.176 / 2.096.128 | 39.186 / 0 | — | Sim |
| Densa | 1.574.912 / 1.572.864 | 40.584 / 0 | — | Sim |
| Cancelada | 2.890.183 / 930.930 | 45.309 / 956 | — | Sim |
| Lote conhecido | 2.098.176 / 2.096.128 | 39.383 / 0 | 20.160 / 6.191 | Sim |

As quatro estratégias entregam a mesma sequência em todas as cargas. O heap reduz as comparações
da lista linear nas cargas dinâmicas; na carga cancelada, os fantasmas aparecem como 956 remoções
tardias. Para o lote conhecido, a ordenação e a grade evitam a busca por próximo. A agenda
produzida pelo motor continua com a lista canônica ordenada, porque é ela que dá estado
independente da inserção e permite retomar sem índice derivado; a troca por um índice de heap em
carga grande fica para a medição de VIL-03, com a mesma chave e os mesmos testes de paridade.
As contagens não medem o custo de cópia das coleções imutáveis nem o custo social de cada evento.

## 6. Casos de referência e testes

Os testes de `packages/engine/src/village/schedule.test.ts` cobrem:

- vencimento simultâneo a uma transferência, com a fase de liquidação antes da apuração;
- o comparador empatado em onda, fase, identidade e revisão;
- cancelar o mesmo alarme duas vezes, com a segunda operação inócua;
- reagendar para outro segundo e ver a revisão antiga não disparar;
- reagendar para o mesmo segundo sem avançar o relógio, com a revisão nova na onda seguinte;
- filho agendado para uma fase anterior do mesmo instante, que só aparece na onda seguinte;
- segundo 86.399, com a inserção invertida, o evento do segundo 86.400 pendente e as duas agendas
  iguais;
- cancelamento vencido da revisão anterior no segundo 86.399;
- ciclo instantâneo no segundo 86.399 com cadeia de causas, revisão anterior, agenda original
  preservada e nenhum adiamento artificial;
- limites de eventos, de filhos e de ondas.

Cenários extras ficam no [backlog de testes](<test-backlog.md#tem-03--ordenar-cancelar-e-reagendar-eventos>).
Comandos usados:

```text
npx vitest run --project engine src/village
npx vitest run --project scripts scripts/eval/village-schedule.test.ts
node scripts/eval/village-schedule.ts
npm run lint
npm run typecheck
npm run docs:lint
```

## 7. Decisões locais, limites e reversão

- **Decisões locais.** `eventId` é o `VillageFactId` de TEM-01; o reagendamento externo conserva
  a onda no mesmo instante e reinicia a onda num instante novo; cancelamento vencido é `STALE`;
  cancelado não ressuscita; revisão máxima é `4.294.967.295`; ações sobre entradas já retiradas
  para o par corrente não as desfazem; o teto de filhos por evento é 256.
- **Limites.** A agenda não persiste, não grava no servidor e não substitui o avanço até uma data
  de TEM-05. A comparação não mede cópia de coleções, memória nem tempo de parede; a troca por
  índice de heap ou por grade de lotes conhecidos exige a medição de VIL-03. Não há rota nova no
  servidor.
- **Reversão.** Remover `schedule.ts`, `schedule-run.ts`, suas exportações e os testes/script de
  comparação não altera sessões, campanhas ou formatos existentes, porque nenhum estado de vila
  é gravado nesta etapa.

## 8. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>) e
  [ADR 0036](<../architecture/adr/0036-village-schedule.md>).
- [Modelo de simulação](<../architecture/simulation-model.md>), §§14–18.
- [Pesquisa, R04 e R03](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Protocolo de desempenho da vila](<village-performance.md>), limites de operações.
- [Testes e cenários](<test-backlog.md>) e [avaliação](<../evaluation/2026-12-19-tem-03-village-schedule.md>).
