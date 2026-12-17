# Intenções de reparação em cenas autônomas · 17/12/2026

O [executor remoto](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50181353282>)
executou 400 pares e verificou as 900 fatias por replay. Todos os NPCs agiram
automaticamente, sem inferência. Os rastros de decisão estão
no [artefato](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50181353282/artifacts/17174949340>).
A [especificação](<../architecture/adr/0024-short-social-repair-intentions.md>)
define a origem, a privacidade e o prazo.

| Estratégia rastreada | Decisões | Finalistas com ajuste da intenção | Desculpas sobre o episódio escolhidas |
| --- | ---: | ---: | ---: |
| Adiar | 18.219 | 1.527 | 164 |
| Retomar | 3.332 | 634 | 147 |
| Encerrar | 207 | 4 | 0 |
| Aguardar | 166 | 3 | 0 |

Em S03, a variante A registrou 59 decisões com retomada e seis desculpas
escolhidas nesse estado. A variante B registrou 11 retomadas e nenhuma escolha
desse ato nesse estado. A configuração do par varia a exposição espacial.
A diferença de contagens descreve essa coorte. Um teste direto move a testemunha
e recupera a mesma intenção, com o mesmo episódio de origem. Casos dedicados
verificam o fim após recusa e nos limites de 61 e 62 ticks de cena, além da
opção de esclarecer uma pergunta sobre o episódio.

O custo da privacidade é um ajuste na utilidade. Foram escolhidas 164 desculpas
sobre o episódio em estado de adiamento, quando o ato ainda venceu o sorteio.
Em S05, Iara saiu em seis das 50 execuções urgentes e em zero das 50 descansadas.
Na [comparação anterior](<2026-12-17-social-memory.md>), os valores eram cinco
e zero. O número de saídas muda junto com as trajetórias sorteadas.

O rastro guarda contexto privado. O observador recebe a estratégia do próprio
NPC, e cada mudança de ranking usa somente a memória do autor e a oportunidade
perceptível. A versão do motor de INT-01 é 0.4.0.
