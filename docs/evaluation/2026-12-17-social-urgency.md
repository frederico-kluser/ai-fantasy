# Urgência e reação dirigida em S05

O [PR 75](https://github.com/frederico-kluser/ai-fantasy/pull/75) aplicou termos inteiros de
pressão física e reação dirigida à escolha do motor. A
[rodada isolada no GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50187319703)
executou e reproduziu 400 pares sem inferências. S05 comparou 50 pares com a mesma semente
e a mesma saída, variando a urgência inicial de Iara. Contagens abaixo se referem a Iara.

| Medida observada | Descansada | Urgência |
| --- | ---: | ---: |
| Escolhas com candidatos registrados | 1.089 | 1.064 |
| Escolhas com algum finalista afetado pelo termo físico | 0 | 1.046 |
| Atos escolhidos com termo físico negativo | 0 | 521 |
| Atos escolhidos com termo físico positivo | 0 | 274 |
| Atos escolhidos com termo emocional dirigido diferente de zero | 76 | 86 |
| Saídas até o recorte de 40 passos | 0/50 | 5/50 |

O primeiro efeito sobre os finalistas apareceu no tick zero, pois a variante já começa sob
urgência. A pressão alterou a pontuação de atos mesmo nas execuções que terminaram com
Iara presente. Na referência anterior, o recorte de S05 também teve zero e cinco saídas.
Essas contagens medem a alteração da conversa antes da saída. A amostra e o recorte limitam
qualquer estimativa de alteração na taxa de saída.

Os testes controlados variam a presença da necessidade, a resposta devida, o interlocutor,
a idade do episódio e o autocontrole. Também verificam que a urgência crítica depende de
uma saída transitável. O risco de ajuste é favorecer encerramentos cedo demais quando
o cenário começa sob carga alta. A recuperação emocional depende da última reação
percebida daquele interlocutor, o que mantém o custo limitado e perde sobreposições.

Os números vêm da configuração isolada anterior à composição com DIA-01. Os replays
da versão 0.7 foram gravados e conferidos com as duas regras no
[GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50188596612/job/154779757526).
Os parâmetros e o procedimento de reversão estão na
[ADR 0027](<../architecture/adr/0027-body-and-directed-reaction.md>).
