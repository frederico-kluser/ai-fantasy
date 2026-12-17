# Referência simbólica da simulação social · 17/12/2026

> Referência coletada pelo [GitHub Actions](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50173203171>) no executor Linux em 17/12/2026. Revisão executada `7e14630847c10bd89a865e7b769d19ea3222c184`, derivada de `e0613db` no [PR #66](<https://github.com/frederico-kluser/ai-fantasy/pull/66>).
>
> [Artefato de 400 pares, manifesto e registros](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50173203171/artifacts/17170723282>).

A coorte usa oito famílias, 50 sementes de cena, semente de elenco 11 e dois lados por par. São **800 execuções, 900 fatias e 33.175 atos**. S02 acrescenta a fatia de reencontro. Cada lado começa com a configuração comum congelada. Em S02 os dois intervalos partem do mesmo fim de primeira fatia. Os trabalhadores gravaram uma saída por par e verificaram os hashes por replay. Todos os participantes agiram sob controle automático. Os casos de fronteira ficaram fora das taxas.

## Resultado por família

Foram consolidados 400 pares. Cada fatia passou por replay antes da consolidação. O executor executou zero inferências.

| Família | Pares | Variante A | Variante B | Divergências e primeira posição |
| --- | --- | --- | --- | --- |
| S01 | 50 | 2000 atos · 630 relatos · 50/256 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 2000 atos · 633 relatos · 75/285 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 49 · primeiro 1 |
| S02 | 50 | 2600 atos · 1669 relatos · 28/547 referências fora do resumo · 0 saídas · 0 contatos · 100/100 cortes | 2600 atos · 1672 relatos · 29/543 referências fora do resumo · 0 saídas · 0 contatos · 100/100 cortes | 45 · primeiro 41 |
| S03 | 50 | 2000 atos · 462 relatos · 5/162 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 2000 atos · 515 relatos · 8/172 referências fora do resumo · 2 saídas · 0 contatos · 50/50 cortes | 50 · primeiro 1 |
| S04 | 50 | 2000 atos · 1119 relatos · 130/453 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 2000 atos · 1147 relatos · 139/450 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 50 · primeiro 1 |
| S05 | 50 | 2000 atos · 1086 relatos · 175/523 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 1975 atos · 1071 relatos · 156/512 referências fora do resumo · 5 saídas · 0 contatos · 45/50 cortes | 29 · primeiro 1 |
| S06 | 50 | 2000 atos · 964 relatos · 72/374 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 2000 atos · 964 relatos · 85/405 referências fora do resumo · 1 saídas · 0 contatos · 50/50 cortes | 50 · primeiro 1 |
| S07 | 50 | 2000 atos · 602 relatos · 57/251 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 2000 atos · 601 relatos · 53/253 referências fora do resumo · 1 saídas · 0 contatos · 50/50 cortes | 50 · primeiro 1 |
| S08 | 50 | 2000 atos · 439 relatos · 8/159 referências fora do resumo · 2 saídas · 0 contatos · 50/50 cortes | 2000 atos · 395 relatos · 13/153 referências fora do resumo · 0 saídas · 0 contatos · 50/50 cortes | 50 · primeiro 6 |

- **Cid em S04** — 308 escolhas do turno e 956 perdas do sorteio em 4.000 registros de turno. Causas não observáveis permanecem indeterminadas.
- **Iara em S05** — 0 saídas em A e 5 em B, 50 pares.
- **Reencontros em S02** — 38 de 50 pares diferiram nos seis primeiros atos observados da segunda fatia.

Corte indica fim da observação. A posição do primeiro desvio conta eventos de ação, silêncio e saída. Uma referência ausente no resumo do evento deixa em aberto a memória interna do NPC. As contagens de relatos e contatos são descritivas.

## O que a referência permite comparar

- **Memória e relatos** — a coluna de referências (fora do resumo ÷ relatos sobre um fato) descreve a seleção do evento. S04 e S05 concentram omissões nessa coorte. MEM-01 deve seguir a cópia privada antes de atribuir a diferença ao conhecimento.
- **Iniciativa** — em S04, a posição inicial é o fator controlado. As decisões de Cid registram oportunidade de turno e resultado do sorteio. Uma classe de causa sem sinal explícito permanece em aberto para GRP-01.
- **Corpo e reencontro** — as cinco saídas de Iara reproduzem a diferença de contagem anterior em S05. Em S02, a primeira diferença da segunda fatia aparece a partir da posição 41. Os 38 pares diferentes até o sexto ato medem divergência nesta nova configuração. A observação anterior de 50 pares usou outra abertura e outra janela de comparação. A conclusão de saudade dirigida requer alvo e motivo.
- **Mediação e contato** — as séries de S03, S04 e S07 usam exposição espacial. As oportunidades com pista observada devem ser comparadas separadamente. As 100 execuções de S08 produziram zero atos `TOUCH`. Isso sustenta a escolha de testar a fronteira diretamente, preservando a espontaneidade da coorte.
- **Desfechos** — os cortes são censura. Uma saída individual em um trio pode deixar a fatia em andamento. Reproduza cada exceção com a família, a variante e as sementes do arquivo correspondente. O manifesto informa o digest de cada par.

## Reprodução

O workflow [Social simulation](<../../.github/workflows/social-simulation.yml>) pode ser disparado com cinco sementes para o piloto ou 50 para a coorte principal. Para comparar uma alteração futura, conserve a disposição e os IDs da referência e varie um fator. Os resultados históricos da [revisão de 17/12](<2026-12-17.md>) e o [contrato da simulação](<../engineering/social-simulation.md>) descrevem os limites das duas rodadas.
