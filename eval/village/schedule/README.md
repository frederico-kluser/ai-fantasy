# Comparação das estruturas da agenda da vila

Este diretório documenta a comparação de estruturas de TEM-03. O contrato é a
[agenda lógica](<../../../docs/engineering/village-schedule.md>); a decisão
estrutural, o [ADR 0036](<../../../docs/architecture/adr/0036-village-schedule.md>).

O script [scripts/eval/village-schedule.ts](<../../../scripts/eval/village-schedule.ts>)
gera cargas sintéticas e determinísticas nos quatro casos de R04 — esparsa,
simultânea, densa e cancelada — e num lote conhecido. Compara a lista canônica
de referência com busca linear do próximo, um heap binário mínimo com remoção
preguiçosa, uma ordenação única e uma grade por instante com baldes ordenados.
A métrica é a contagem de comparações de chave, registros varridos e fantasmas
removidos; não usa relógio, rede, chave ou modelo. O teste
[scripts/eval/village-schedule.test.ts](<../../../scripts/eval/village-schedule.test.ts>)
confere paridade das ordens e repetibilidade.

## Reproduzir

```bash
node scripts/eval/village-schedule.ts
npx vitest run --project scripts scripts/eval/village-schedule.test.ts
npx vitest run --project engine src/village/schedule.test.ts
```

Saída com 2.048 entradas em 2026-12-19 (todas com paridade verdadeira):

| Carga | Lista linear (varreduras / comparações) | Heap (comparações / fantasmas) | Ordenação / grade |
| --- | --- | --- | --- |
| Esparsa | 131.040 / 128.992 | 22.451 / 0 | — |
| Simultânea | 2.098.176 / 2.096.128 | 39.186 / 0 | — |
| Densa | 1.574.912 / 1.572.864 | 40.584 / 0 | — |
| Cancelada | 2.890.183 / 930.930 | 45.309 / 956 | — |
| Lote conhecido | 2.098.176 / 2.096.128 | 39.383 / 0 | 20.160 / 6.191 |

As contagens de ordenação e de grade são comparações de eventos dentro dos
baldes; não incluem cópia, agrupamento nem a ordenação dos instantes. A agenda
publicada pelo motor mantém a lista canônica ordenada, sem fantasmas, para que o
estado não dependa da inserção. A troca por um índice de heap em carga grande
fica para a medição de VIL-03.
