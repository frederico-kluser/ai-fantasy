# Comparação de memória social · 17/12/2026

MEM-01 comparou a [referência congelada de OBS-02](<2026-12-17-social-baseline.md>)
com a revisão `9008a08` do [PR #70](<https://github.com/frederico-kluser/ai-fantasy/pull/70>).
O [GitHub Actions](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50178009643>)
executou os mesmos 400 pares, 800 execuções e 900 fatias. Cada fatia passou por replay.
O executor fez zero inferências. Os hashes e as sementes estão no
[artefato da campanha](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50178009643/artifacts/17173089029>).

| Medida | Referência | Memória por perspectiva |
| --- | ---: | ---: |
| Referências ausentes no evento, total | 1.083/5.498 | 0/5.472 |
| Referências ausentes em S01, segredo na cozinha | 125/541 | 0/542 |
| Referências ausentes em S06, dois pares | 157/779 | 0/761 |
| Saídas de Iara em S05, variantes A/B | 0/50 e 5/50 | 0/50 e 5/50 |
| Pares de S02 com divergência até o sexto ato do reencontro | 38/50 | 38/50 |

A regressão troca o ofensor oculto e verifica a mesma saída para o fragmento. O teste
de relato circular mantém a raiz do episódio para os quatro personagens. Duas testemunhas
conservam suas próprias cópias. Os repetidores conservam apenas o informante imediato.
Os testes de seleção mostram a recuperação de uma referência conhecida de baixa importância,
o deslocamento de uma entrada e a ausência de uma referência desconhecida.

As contagens de relatos mudaram de 5.498 para 5.472. O filtro de perspectiva também altera
quais atos podem ser propostos, além de melhorar a seleção do resumo. A comparação mede
essas regras em conjunto. A fidelidade do relato continua sujeita à cópia da fonte.
A revisão de crenças concorrentes pertence a MEM-02.

O protocolo do motor passou a 0.3.0. A campanha usou a revisão anterior ao ajuste de
tipagem do esquema de leitura. O [executor de gravações douradas](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50177554107>)
atualizou os registros da nova versão. Para reproduzir 0.2.0, use a revisão indicada
no relatório de OBS-02.
