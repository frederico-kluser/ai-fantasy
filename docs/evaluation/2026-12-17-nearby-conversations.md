# Atenção e privacidade entre conversas próximas

O [PR 77](https://github.com/frederico-kluser/ai-fantasy/pull/77) distingue o
alcance da voz, a atenção e a possibilidade de guardar os detalhes. A
[execução isolada no GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50191308411)
validou 400 pares por replay, com zero inferências. Para S06, cada condição
produziu 2.000 atos em 50 execuções. O tratamento variou a distância entre os
pares.

| Percepções registradas em S06 | A | B |
| --- | ---: | ---: |
| Fragmento por atenção à outra conversa, dentro do alcance físico | 695 | 718 |
| Compreensão direta pela continuidade com o interlocutor | 947 | 922 |
| Compreensão direta pela voz familiar | 39 | 37 |
| Compreensão direta em fala dirigida | 1.909 | 1.901 |
| Somente visão | 1.743 | 1.709 |

As contagens são de ouvintes por ato. Uma fala pode ter vários ouvintes.
A diferença entre A e B inclui as trajetórias posteriores ao primeiro
desvio. Uma pessoa ao alcance de ambas as vozes pôde receber o conteúdo
integral de uma e ouvir só um fragmento da outra.

Os controles cobrem a chegada de uma voz familiar, mudança de volume, saída
do interlocutor, parede, passagem ocupada e rota curta para um sussurro. A
primeira aproximação do NPC com um segredo e um destinatário de confiança
pode propor um lugar reservado. Depois dessa oportunidade, o custo da
procura fica encerrado para o par naquela fatia. Os dados de S06 medem
principalmente atenção. A escolha da posição reservada e a saída alternativa
têm evidência dos controles geométricos.

A [rodada composta](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50192779616)
repetiu os 400 pares após a integração da revisão de crenças, com zero inferências.
Os replays de referência foram regravados e conferidos no
[GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50192775338/job/154794120147).

Os limites, os custos de espaço e o procedimento de reversão estão na
[ADR 0029](<../architecture/adr/0029-selective-conversation-attention.md>).
