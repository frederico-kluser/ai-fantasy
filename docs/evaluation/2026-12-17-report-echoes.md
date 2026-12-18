# Ecos e alternativas de conversa · 17/12/2026

A [execução DIA-01](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50185452581>)
repetiu os 400 pares em GitHub Actions na revisão `ffa945a`. As 900 fatias
passaram por replay, com zero inferências. Os resultados e as sementes estão
no [artefato da execução](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50185452581/artifacts/17177353805>).
A referência para a diversidade é a revisão de [INT-01](<2026-12-17-social-intentions.md>).

| Medida | S04 | S07 |
| --- | ---: | ---: |
| Relatos escolhidos | 2.249 | 1.211 |
| Relatos com raiz recuperável e audiência | 832 | 477 |
| Entrega anterior sem confirmação para ninguém | 643 | 452 |
| Entrega anterior confirmada para toda a audiência | 189 | 25 |
| Finalistas duplicados na referência | 1/18.964 | 33/17.905 |
| Finalistas duplicados em DIA-01 | 0/18.968 | 0/17.897 |

Os 214 ecos foram escolhidos mesmo com o ajuste de utilidade. Esse número
usa a definição estreita de entrega nominal anterior. A referência de
INT-01 não registrava a classificação de eco por ouvinte. Por isso, o valor
serve como primeira medição desse evento. Os relatos totais variaram de
2.277 para 2.249 em S04 e de 1.164 para 1.211 em S07.

Um reconto elegível pode alcançar alguém cuja entrega anterior o autor
desconhecia. A presença do relato na cópia privada do ouvinte continua
inacessível ao autor. Em teste, uma mudança deliberada de versão mantém
o ato disponível e trata a versão como distinta. A janela de 48 ticks
também permite reabrir um episódio. Entendimento confirmado e resolução
de um tema exigem pistas adicionais de resposta e ficam fora da contagem.
Cobranças continuam elegíveis pelas regras de obrigação.

O agrupamento usa igualdade de rótulo completo. Uma opção com o mesmo rótulo
e maior utilidade representa as duas construções. O [ADR](<../architecture/adr/0026-observed-report-echoes.md>)
registra a regra, a evidência exigida e o custo das alternativas.
