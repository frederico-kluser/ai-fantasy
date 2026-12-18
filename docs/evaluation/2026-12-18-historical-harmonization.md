# Verificação sintética da harmonização histórica

**2026-12-18 · HIS-02.** Relatório da verificação dos conversores versionados, das máscaras de
observação e do manifesto de partições. A especificação é
[harmonização histórica](<../engineering/historical-harmonization.md>); o manifesto executável,
[eval/history/harmonization.json](<../../eval/history/harmonization.json>), com exemplos
marcados `synthetic: true`. Nenhum dado real, microdado ou agregado de fonte histórica foi
baixado ou copiado.

## Resultado

Os 15 testes de [history-harmonization.test.ts](<../../scripts/eval/history-harmonization.test.ts>)
passaram sem rede, chave de API ou relógio real. O manifesto tem **43 máscaras de variável** e
**10 máscaras de fonte**, cobrindo o catálogo de HIS-01; os três blocos (`village`, `nation` e
`planet`) têm reserva própria com `sealed: true`. `activeRules` é `false` e `calibration` é
`not-run`.

## Casos verificados

| Caso | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Moedas não comparáveis | 125 libras da época contra alvo em reais nominais de 2024 | Recusa `INCOMPARABLE_CURRENCY` com o valor original preservado. |
| Deflator documentado | 100 `SINT` nominais de 1900, fator 3/2 sintético | 150 na base real de 1900; origem e versão do deflator recuperáveis. |
| Dois nomes da mesma região | `Vale do Ribeira` e `Vale do Ribeira paulista` | Ambos resolvem para `vale-do-ribeira`, com o nome original guardado. |
| Região sem alias | `Nenhures` | Recusa `UNMAPPED_PLACE`; não há agregação silenciosa. |
| Valor ausente contra valor zero | Lacuna `gap` em POP-05 contra `observed-zero` em POP-16 com exposição 1.200 | Lacuna permanece nula; zero permanece 0; fonte, versão, unidade, exposição, direitos e tipo de falta recuperáveis. |
| Lacuna convertida em zero | Lacuna forjada com valor 0 | Recusa `INCONSISTENT_OBSERVATION`; a lacuna nunca vira número. |
| Leitura numérica de lacuna | Saída mascarada com `gap` | Recusa `ABSENCE_NOT_VALUE`; zero observado devolve 0. |
| Motivo de exclusão | INV-EX1 com categoria incompatível | `exclusionReason` da observação e `mask.exclusions` recuperáveis. |
| Reprodução | Mesma observação mascarada duas vezes | Saídas estritamente iguais, com transformações e versões registradas. |
| Faixa etária | 15–19 contra 15–24 | A faixa exata mapeia; o corte diferente é recusado com `AGE_BAND_BREAK`. |
| Família entre escalas | Família de vila clonada no bloco nacional/reserva | Validação recusa família em mais de uma partição. |
| Edição da mesma amostra | Edição Pop-72 em outra partição | Validação recusa amostra em mais de um grupo e partição. |
| Reserva fechada | Leitura das reservas de vila e nação | Recusa com reserva selada; calibração de vila devolve seu grupo. |

## Limites

Os valores são inventados e testam apenas o contrato de formato, recusa e proveniência. Não são
estimativas, não medem a vila, não validam hipótese e não autorizam parâmetro. As licenças e
versões das fontes continuam como em HIS-01; nenhum recurso real foi usado. A calibração e a
abertura de reserva pertencem a HIS-04 e HIS-05.

## Reprodução

```bash
npx vitest run scripts/eval/history-harmonization.test.ts
```

Resultado desta rodada: 1 arquivo e 15 testes aprovados.
