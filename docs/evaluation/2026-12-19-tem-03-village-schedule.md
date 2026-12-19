# Verificação da agenda lógica da vila

**2026-12-19 · TEM-03.** Relatório da fila lógica, do protocolo de cancelamento e
reagendamento e dos limites de cascata. A especificação é
[agenda lógica](<../engineering/village-schedule.md>); o ADR,
[0036](<../architecture/adr/0036-village-schedule.md>); a comparação,
[eval/village/schedule](<../../eval/village/schedule/README.md>). Nenhum caso
depende de rede, chave, relógio real ou modelo.

## Resultado

A agenda é exportada por `@ai-fantasy/engine`; o teste do ponto de entrada
confere a lista completa da API pública. Os testes do motor em
`packages/engine/src/village/` passam, incluindo os 13 de
`packages/engine/src/village/schedule.test.ts`. Os 3 testes de referência em
`scripts/eval/village-schedule.test.ts` passam e a comparação de estruturas
devolve paridade verdadeira nas quatro cargas dinâmicas e no lote conhecido.
`npm run lint`, `npm run typecheck` e `npm run docs:lint` foram executados na
mesma árvore.

## Casos verificados

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Vencimento simultâneo a uma transferência | Evento `ASSESS_OVERDUE` e evento `SETTLE_TRANSFERS` no segundo 1.000, inseridos em ordem invertida | A transferência é processada antes da apuração (`7:1`, depois `3:1`) e a agenda fica vazia. |
| Cancelar alarme duas vezes | Alarme agendado no segundo 50, cancelado duas vezes na revisão 1 | `CANCELLED` e depois `ALREADY_CANCELLED`; a segunda agenda é igual à primeira e o alarme não dispara. |
| Evento que se agenda sem avançar | Evento que se reagenda no mesmo segundo uma vez e para | Revisões 1 e 2 no mesmo segundo, ondas 0 e 1; a agenda fica vazia. Um filho em fase anterior também espera a onda seguinte. |
| Segundo 86.399, revisão anterior cancelada, inserção invertida | Eventos nos segundos 86.399 e 86.400, inseridos em ordem normal e invertida; cancelamento da revisão 1 depois do reagendamento para a revisão 2 | As duas agendas são iguais; o segundo 86.399 processa `5:1` e `2:1`; o evento do segundo 86.400 continua pendente; o cancelamento vencido é `STALE` e a revisão 2 dispara. |
| Ciclo instantâneo no segundo 86.399 | Evento que se reagenda para sempre e agenda um filho futuro antes do ciclo | `CASCADE_LIMIT` com `previousRevision: 65`, cadeia de 64 causas de `5:2` a `5:65`, agenda original preservada e o evento ainda na revisão 2, onda 0, no segundo 86.399. |
| Limites | Regra que propõe mais eventos que o teto do instante ou mais filhos que o teto por evento | `EVENT_LIMIT` e `CHILD_LIMIT`; a agenda de entrada não muda. |
| Comparação de estruturas | Cargas esparsa, simultânea, densa, cancelada e lote conhecido, 2.048 entradas | Lista linear, heap, ordenação e grade produzem a mesma ordem; o heap reduz comparações e o lote conhecido usa menos com ordenação/grade (tabela abaixo). |

## Critérios de aceite

- **Reagendamento invalida a entrada antiga.** O teste de reagendamento para o
  segundo 200 não vê o evento no segundo 100 e vê apenas `4:2` no segundo 200; a
  agenda depois do reagendamento tem uma única entrada. O segundo 86.399 com a
  revisão anterior cancelada também só dispara `6:2`.
- **Toda cascata termina ou devolve erro reproduzível antes de publicar estado
  parcial.** O ciclo instantâneo termina em `CASCADE_LIMIT`; a agenda recebida
  continua com a entrada original e o filho futuro não é publicado. Os tetos de
  eventos e de filhos também devolvem erro sem alterar a entrada.
- **As agendas válidas coincidem até o último segundo incluído; o ciclo devolve
  a cadeia de causas e a revisão anterior sem adiar artificialmente o evento.**
  A inserção invertida resolve o segundo 86.399 com a mesma ordem e mantém o
  evento do segundo 86.400; o ciclo devolve 64 causas, `previousRevision: 65` e
  nenhum evento movido para o segundo seguinte.

## Comparação

Saída de `node scripts/eval/village-schedule.ts` em 2026-12-19, com 2.048
entradas e paridade verdadeira em todas as linhas:

| Carga | Lista linear (varreduras / comparações) | Heap (comparações / fantasmas) | Ordenação / grade |
| --- | --- | --- | --- |
| Esparsa | 131.040 / 128.992 | 22.451 / 0 | — |
| Simultânea | 2.098.176 / 2.096.128 | 39.186 / 0 | — |
| Densa | 1.574.912 / 1.572.864 | 40.584 / 0 | — |
| Cancelada | 2.890.183 / 930.930 | 45.309 / 956 | — |
| Lote conhecido | 2.098.176 / 2.096.128 | 39.383 / 0 | 20.160 / 6.191 |

As contagens são determinísticas e não incluem cópia das coleções imutáveis nem
o custo social de cada evento. A agenda publicada mantém a lista canônica
ordenada, pela independência da ordem de inserção; o heap e a grade são
evidência para a medição de VIL-03.

## Limites

A agenda não persiste nem grava no servidor; a leitura e a gravação de arquivos
pertencem às tarefas de arquivo e o servidor, e a disputa por direitos é de
TEM-04. O processamento de um evento já realizado não é lembrado pela fila. Os
tetos padrão de 65.536 eventos e 256 filhos por evento foram exercitados com
limites reduzidos; o caso com o teto máximo fica no backlog de cenários. A
comparação não mede tempo de parede, memória nem a reconstrução de um heap
preguiçoso. Nenhum arquivo de sessão, presets ou calendário foi alterado.

## Reprodução

```bash
npx vitest run --project engine src/village
npx vitest run --project scripts scripts/eval/village-schedule.test.ts
node scripts/eval/village-schedule.ts
npm run lint
npm run typecheck
npm run docs:lint
```
