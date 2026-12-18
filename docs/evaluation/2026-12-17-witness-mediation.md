# Oportunidade e efeito de intervenções em S03

O [PR 80](https://github.com/frederico-kluser/ai-fantasy/pull/80) permite
apoio e esclarecimento por uma testemunha com evidência própria. A
[primeira rodada](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50196400312)
registrou 878 contextos de conflito em 100 execuções de S03 e zero perguntas
ou ofertas escolhidas com o termo positivo. A regra então passou a propor a
ajuda e a conversa sobre o episódio observado quando elas são viáveis.

A [rodada com a regra refinada](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50197278794)
executou 400 pares com replay e zero inferências. Em S03, a posição da
testemunha varia entre A e B. O recorte tem 50 execuções em cada condição.

| Medida em S03 | A | B |
| --- | ---: | ---: |
| Decisões com contexto da testemunha | 437 | 432 |
| Intervenções verbais escolhidas com termo favorável | 15 | 19 |
| Afastamentos escolhidos com termo favorável | 0 | 5 |
| Intervenções seguidas de seis atos completos | 15/15 | 16/19 |
| Ameaças e acusações na janela anterior | 26/90 atos | 30/114 atos |
| Ameaças e acusações na janela posterior | 30/90 atos | 34/105 atos |
| Janelas com retorno a ameaça ou acusação após outro ato | 13 | 13 |
| Recusas observadas após a intervenção | 7 | 9 |
| Atos subsequentes do autor e do alvo do conflito | 37 e 26 | 44 e 36 |
| Saídas na janela após a intervenção | 0 | 0 |
| Ameaças e acusações no par de condições de referência | 560 | 510 |
| Ameaças e acusações no par de condições com a regra | 584 | 516 |

A referência usa a versão anterior, com as mesmas sementes e as demais
regras sociais já compostas. Na condição B, duas execuções registraram
saídas em outros trechos. As janelas podem se sobrepor e as recusas incluem
respostas entre os envolvidos. [Referência sem o termo de mediação](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50194253483).

A regra tornou as intervenções observáveis. A proporção de ameaças e
acusações aumentou nesta amostra do período posterior. A escolha da
testemunha tende a acontecer em trechos já tensos, e o resultado deixa o
efeito de redução de conflito em aberto. Os atos subsequentes de ambas as
partes ajudam a medir o espaço que a intervenção deixa para a dupla.

Controles de evidência direta, proximidade por vínculo, intervalo e geração
de candidatos cobrem a oportunidade. Os fatores e os limites estão na
[ADR 0031](<../architecture/adr/0031-evidence-based-witness-mediation.md>).
Os replays foram regravados no
[GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50197274914/job/154809491125).
