# Revisão de crenças e retratação dirigida

O [PR 76](https://github.com/frederico-kluser/ai-fantasy/pull/76) dá a cada
ouvinte uma posição própria sobre a versão que ouviu. A
[simulação no GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50191014998)
executou 400 pares com o motor 0.8, conferiu os replays e registrou zero
inferências. As novas regras preservam o foco em S01 e S06, com a distância
entre as pessoas como variável do par.

Em S01, 49 de 50 pares diferiram na sequência observada. A condição A
produziu 628 relatos e a B, 621. Em S06, os 50 pares diferiram, com 971 e 959
relatos. Os resumos incluíram todas as referências auditadas nas duas
famílias. A quantidade de relatos descreve as trajetórias. A revisão de
crenças é medida pelos controles a seguir.

| Caso controlado | Resultado verificado |
| --- | --- |
| O mesmo relato parte de engano sincero ou de distorção deliberada. | Os deltas do ouvinte são iguais diante da mesma declaração perceptível. |
| Uma segunda versão chega de outra origem. | O empate mantém a dúvida com a mesma ordem de retenção, mesmo invertendo a chegada dos relatos. |
| Um conhecido repete o relato de uma das origens. | O relato mantém uma única contribuição dessa origem. |
| Dois ouvintes recebem a primeira versão. Só um ouve a correção. | Cada um conserva a própria versão do episódio após três dias. |
| Uma lembrança marcante cai abaixo do limiar de fidelidade. | O registro preserva a impressão e perde os detalhes. A campanha passa por serialização e reabertura. |

O diagnóstico privado lista a posição da crença e as referências aos relatos
que a sustentaram. O trecho percebido por quem ouviu só um fragmento vem sem
essa trilha. A estimativa de credibilidade é heurística e os 400 pares
medem a execução composta. Os casos controlados isolam a retratação e a
independência das fontes.

Os limites de armazenamento, o cálculo e a reversão estão na
[ADR 0028](<../architecture/adr/0028-private-claim-revision.md>). Os replays
de referência foram atualizados no
[GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50191010954/job/154788058043).
