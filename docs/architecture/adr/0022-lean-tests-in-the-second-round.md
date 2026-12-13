# ADR 0022 — Testes enxutos na segunda rodada de construção

- **Status:** Aceito
- **Data:** 2026-12-13
- **Decisores:** @frederico-kluser
- **Relacionado:** D-30, D-32; altera os limiares e o rigor de TDD do
  [ADR 0018](<0018-tdd-and-gates-in-typescript.md>)

## Contexto

O ADR 0018 fixou TDD estrito e gates altos: cobertura 90/85 no repositório e 95/90 no motor, 95%
das linhas novas e mutação ≥ 80% (motor ≥ 90%). Na primeira rodada de construção (23/11), cumprir
a mutação exigiu caçar mutantes à mão, e o motor chegou a ter tantas linhas de teste quanto de
código. Para a segunda rodada, o maintainer pediu (2026-12-13) menos testes e um documento que
acumule os cenários a testar depois, para chegar mais rápido ao simulador jogável e à rodada de
validação.

## Decisão

1. **Testes enxutos.** Cada tarefa testa o comportamento principal e as invariantes que protegem
   o produto: determinismo e hash ([ADR 0017](<0017-determinism-replay-and-forced-paths.md>)),
   validação de toda saída de modelo antes de virar ato ou preset
   ([ADR 0016](<0016-engine-decides-models-translate.md>)), a chave que nunca sai do servidor
   ([ADR 0015](<0015-ai-via-openrouter-without-local-models.md>)) e o fluxo E2E principal do
   prompt. Bug corrigido continua ganhando teste de regressão.
2. **Backlog de cenários.** O que a lista de testes do prompt pede e não virou teste entra no
   [backlog de cenários de teste](<../../engineering/test-backlog.md>), no formato
   `given … when … then …`, no mesmo PR.
3. **Novos limiares:**

   | Escopo | Linhas | Ramos | Mutação |
   | --- | --- | --- | --- |
   | Repositório | ≥ 80% | ≥ 70% | relatório, não bloqueia |
   | `packages/engine` | ≥ 85% | ≥ 75% | relatório, não bloqueia |
   | Linhas novas do PR | ≥ 60% | — | — |

   Os números moram em `scripts/quality-gates.ts` e nos `stryker.config.mjs` (`break: null`). A
   mutação continua rodando, incremental nos PRs e completa à noite, e publica o relatório.
4. **Revisão.** O merge exige só o CI verde (D-30); o agente que implementa confere os critérios de
   aceite do prompt antes de abrir o PR.
5. **Validade.** Vale até a rodada de validação (EVAL-03). Depois dela, o maintainer decide se
   volta aos gates do ADR 0018 e quando o backlog é pago.

Os gates continuam no CI e não se contornam (sem `--no-verify`, sem pular job); o que mudou foram
os números, por decisão registrada.

## Consequências

- Mais código por hora e menos garantia de que cada regra da especificação tem um teste que
  falha quando ela muda. As transcrições de ouro e o replay com hash continuam pegando mudanças
  de comportamento do motor.
- O backlog cresce a cada tarefa; pagá-lo é trabalho futuro e explícito.
- Os limiares mais baixos valem para o repositório inteiro, inclusive para o código que já tinha
  cobertura alta.

## Alternativas consideradas

- **Manter o ADR 0018:** descartado pelo pedido do maintainer.
- **Desligar cobertura e mutação:** descartado; sem piso nenhum, código sem teste algum passaria.
