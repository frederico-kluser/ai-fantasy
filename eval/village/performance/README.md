# Ficha de orçamento da vila

A [ficha de orçamento](<budget-sheet.json>) guarda, em forma legível por máquina, as linhas da
especificação [protocolo de medição e orçamento da vila](<../../../docs/engineering/village-performance.md>).
A versão `village-performance-v1`, de 2026-12-18, registra hipóteses iniciais com unidade e
responsável; o campo `frozen` de cada linha fica nulo até VIL-03 medir o piloto, congelar o limite
e preencher `limit`, `freezeDate`, `reviewDate` e `evidence`.

Os perfis são `dev-8c-16g` (referência para congelar limites) e `portable-4c-8g` (mínimo
publicado). O contrato executável fica em
[scripts/eval/village-performance.ts](<../../../scripts/eval/village-performance.ts>):

- `parseBudgetSheet` exige as linhas distintas de média, p95, pico de memória, bytes por ano,
  retomada, diagnóstico, persistência e apresentação, com dono e unidade.
- `reservePlanSchema` exige `freezeDate ≤ reviewDate < openedAt` para cada reserva.
- `reconcileVillageReport` confronta o relatório com o plano congelado. Ele recusa tentativa
  ausente, não planejada ou repetida, `completed` acima do prazo e limite declarado como atendido
  com tentativa censurada, falha ou não iniciada. O p95 entre concluídas é condicional; a volta
  acima do prazo permanece no relatório como `censored-deadline`.

VIL-03 e VIL-05 publicam relatórios com todas as tentativas, taxas de conclusão e censura por
classe, custos separados por camada e os hashes dos artefatos. Este diretório não contém uma
medição da vila: a vila ainda não foi implementada e a rubrica humana continua pendente.
