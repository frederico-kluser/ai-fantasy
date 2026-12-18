# Coortes integradas do motor social · 17/12/2026

A referência do motor `0.2.0` voltou a produzir os mesmos 400 recibos. A versão
`0.12.0` repete as sementes, elencos, pares e janelas de observação. Foram
800 execuções e 900 fatias em cada versão, com zero divergências de replay
e zero inferências. A troca de um para dois workers preservou os 40 recibos do
controle distribuído pelas oito famílias. [Referência reconstruída e paridade](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50201180545>).
[Coorte integrada](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50201185120>).

## Primeira divergência e contraste dentro do par

A unidade da matriz é um par A/B com a mesma história de cenário e a mesma
semente nas duas versões. O ordinal conta atos, silêncio e saída. O comparador
examina autor, alvo, ato, faixa emocional e perspectiva dos ouvintes.
Os intervalos de Wilson a 95% descrevem a fração de sementes com desvio no
elenco fixo do cenário. A coluna Δ atos mede a mudança no contraste
`(B − A) integrada − (B − A) referência`, em atos médios por par.

| Família e fator | Pares com desvio | IC 95% | Primeiro ordinal | Δ atos | Saídas antes → depois | Cortes antes → depois |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| S01 · alcance de segredo | 50/50 | 92,9–100% | 2 | 0 | 0 → 0 | 100 → 100 |
| S02 · três dias e reencontro | 50/50 | 92,9–100% | 2 | 0 | 0 → 0 | 200 → 200 |
| S03 · relação e reparação | 50/50 | 92,9–100% | 2 | 0 | 2 → 1 | 100 → 100 |
| S04 · presença na reunião | 50/50 | 92,9–100% | 1 | 0 | 0 → 0 | 100 → 100 |
| S05 · pressão corporal | 50/50 | 92,9–100% | 2 | 0 | 5 → 5 | 95 → 95 |
| S06 · foco com conversas próximas | 50/50 | 92,9–100% | 2 | 0 | 1 → 0 | 100 → 100 |
| S07 · repetição em conversa comum | 50/50 | 92,9–100% | 2 | 0 | 1 → 0 | 100 → 100 |
| S08 · distância e contato | 50/50 | 92,9–100% | 1 | +0,06 | 2 → 4 | 100 → 99 |

Os primeiros desvios indicam o início de uma trajetória diferente. As decisões
seguintes recebem estados diferentes. O efeito da regra individual vem dos
ensaios isolados abaixo. O [índice de 400 pares](<../../eval/social/observations/composed-2026-12-17.json>)
inclui as duas revisões, as sementes, os recibos, o primeiro desvio de cada lado
e seus eventos observáveis. Ordinal zero indica igualdade na assinatura.

## Fatores isolados e exceções

| Família | Evidência observada | Limite ou exceção reproduzível |
| --- | --- | --- |
| S01 | Fonte e perspectiva separaram relato, testemunho e retratação. A coorte integrada teve zero omissões no resumo do evento em 417 referências de S01. [Revisão de crenças](<2026-12-17-belief-revision.md>). | A testemunha direta retém sua observação depois de ouvir versão contrária. O ouvinte parcial fica com fragmento e a retificação se restringe a quem a recebeu. |
| S02 | Reencontro mudou os seis primeiros atos da segunda fatia em 44/50 pares, ante 38/50 na referência. [Reencontro dirigido](<2026-12-17-directed-reunions.md>). | Na observação de acordo e cumprimento, a amostra espontânea teve zero promessas. O caso controlado cobre o aceite direto e a continuidade. [Perdão e promessas](<2026-12-17-forgiveness-and-promises.md>). |
| S03 | Uma testemunha que observou a briga pôde intervir privadamente. O ensaio isolado observou 34 intervenções. [Mediação](<2026-12-17-witness-mediation.md>). | Atos hostis aumentaram nas janelas observadas. Com o elenco 11 e a semente 9 houve saída somente na referência. |
| S04 | Cid agiu em 319 de 4.000 oportunidades registradas, ante 308. A coorte isolada de oportunidades concedeu 381 atos a Cid. [Oportunidades](<2026-12-17-speaking-opportunities.md>). | Seleção depende ainda do sorteio. A reunião integra um indicador indireto de hierarquia. |
| S05 | O controle isolado confirmou a pressão sobre a escolha antes de sair. Na coorte, Iara saiu cinco vezes em B e zero em A tanto na referência quanto na versão atual. [Urgência](<2026-12-17-social-urgency.md>). | As cinco saídas agregadas se redistribuíram por sementes. O elenco 11 com semente 1 registra a troca no [índice de pares](<../../eval/social/observations/composed-2026-12-17.json>). |
| S06 | A regra de atenção separou alcance acústico, foco e aproximação reservada. [Conversas próximas](<2026-12-17-nearby-conversations.md>). | Elenco 11, semente 1, teve saída apenas na referência. Atenção a um assunto e segredo são mecanismos observados em controles próprios. |
| S07 | O ensaio isolado eliminou a presença simultânea dos ecos duplicados no conjunto final e deu tratamento próprio à nova audiência. [Ecos](<2026-12-17-report-echoes.md>). | Elenco 11, semente 48, teve uma saída apenas na referência. A coorte de conversa comum permanece um indicador indireto para repetições específicas. |
| S08 | Contato foi admissível em 1.175/1.993 escolhas próximas e em 0/2.000 distantes. Nenhum dos 400 pares integrados resolveu contato. [Limites de contato](<2026-12-17-contact-boundaries.md>). | Quatro saídas na parte próxima da versão atual. Elenco 11, sementes 2 e 17, têm alteração no total de saídas. O controle de reação permite investigar o contato raro com entrada admissível. |

O conjunto integrado registrou 0 de 4.408 referências fora do resumo de evento,
ante 1.083 de 5.498 na reconstrução. Essa medida examina o resumo emitido pelo
observador. O modelo de memória privada e os controles do ouvinte parcial
sustentam a conclusão sobre acesso a detalhes. `CUT` indica que a janela de
observação terminou. `ALONE` indica saída natural até restar um NPC. `SILENCE`
é o encerramento simbólico após a condição de silêncio. A execução integrada
teve zero falhas técnicas. Contato espontâneo e naturalidade ficam sem base
observacional suficiente.

## Perfil remoto e sessões longas

No mesmo executor Ubuntu e com Node 24.24.0, cada modo recebeu cinco
rodadas em ordem alternada, com 50 passos de aquecimento e 200 medidos.
O ensaio padrão começa com oito NPCs e pode chegar a quatro.
O ensaio de presença fixa reabre a cena com a próxima semente quando alguém
sai. A duração do passo exclui a abertura, com duas reaberturas por rodada
na versão integrada e três na referência. Os valores da tabela são
medianas das cinco médias e dos cinco p95.

| Ensaio com oito presentes | Média sem rastro | p95 sem rastro | Média com rastro | p95 com rastro |
| --- | ---: | ---: | ---: | ---: |
| Referência | 11,76 ms | 17,98 ms | 12,30 ms | 18,53 ms |
| Integrado | 14,28 ms | 21,58 ms | 14,78 ms | 21,90 ms |

As cinco médias da versão integrada ficaram abaixo de 16 ms nos dois modos.
O rastro acrescentou 0,51 ms à mediana das médias com oito presentes.
A PERF-01 segue condicional pelo limiar histórico da média. No ensaio padrão,
a mediana da média foi 12,02 → 12,53 ms sem rastro e 12,24 → 13,03 ms
com rastro. [Execução e artefato do perfil](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50202430551>).

As fatias longas usam a semente de elenco `101` e a de cena `202`.
A duração inclui avanço observado e serialização do rastro. Os primeiros e
últimos blocos completos têm 50 passos. Heap é o maior valor amostrado
durante a fatia, sujeito à coleta de lixo. MB são decimais. Os seis replays
chegaram ao hash da respectiva sessão.

| Versão | Elenco inicial | Passos e fim | ms/passo início → fim | Log | Rastro | Heap amostrado |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| Referência | 2 | 574 · ALONE | 2,39 → 11,53 | 5,92 MB | 0,94 MB | 152 MB |
| Integrado | 2 | 552 · ALONE | 3,30 → 11,36 | 4,85 MB | 1,45 MB | 319 MB |
| Referência | 4 | 600 · CUT | 4,94 → 20,29 | 43,29 MB | 1,02 MB | 250 MB |
| Integrado | 4 | 579 · ALONE | 6,23 → 20,62 | 35,91 MB | 1,82 MB | 306 MB |
| Referência | 8 | 600 · CUT | 13,29 → 19,17 | 31,02 MB | 1,03 MB | 399 MB |
| Integrado | 8 | 600 · CUT | 14,44 → 29,41 | 49,25 MB | 1,96 MB | 368 MB |

Na fatia longa integrada de oito NPCs, a média total foi 19,66 ms por
passo observado e o hash final foi `6eec1713c7f4851f`. O aumento de
18,24 MB no log canônico e o último bloco de 29,41 ms merecem acompanhamento
se as sessões longas passarem a ser frequentes. A origem do custo continua
em aberto. Os [dados do perfil](<../../eval/social/observations/2026-12-17-benchmark.json>)
preservam cada rodada e os marcos cumulativos. O ouro e a referência histórica
continuam vinculados às suas revisões.
