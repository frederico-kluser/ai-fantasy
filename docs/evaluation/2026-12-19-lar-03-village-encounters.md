# Verificação dos encontros locais embutidos no tempo da vila

**2026-12-19 · LAR-03.** Relatório do adaptador puro que embute a cena de
conversa no calendário da vila, da continuação serializável, da projeção de
participantes e do intercalamento de eventos externos. A especificação é
[encontros locais](<../engineering/village-encounters.md>); o ADR,
[0046](<../architecture/adr/0046-village-local-encounters.md>). Nenhum caso
depende de rede, chave, relógio real, sorteio ou modelo.

## Resultado

O [PR #111](<https://github.com/frederico-kluser/ai-fantasy/pull/111>) entrega `ENCOUNTER_FORMAT_VERSION`, `ENCOUNTER_PROJECTION_VERSION`,
`ENCOUNTER_CAST_LIMIT`, `ENCOUNTER_EXTERNAL_KINDS`, `ENCOUNTER_ERROR_CODES`,
`ENCOUNTER_PROJECTION_POLICY_INPUT`, `encounterExternalEventSchema` e os tipos
do encontro, da projeção, da continuação, dos fatos temporais e dos erros;
`projectEncounterParticipants`, `encounterResidentOf`, `encounterCharacterOf`,
`openEncounter`, `decideEncounter`, `advanceEncounter`, `checkEncounter`,
`awaitingOfEncounter`, `parseEncounterExternalEvents`, `recordEncounterAct`,
`recordEncounterSilence`, `recordEncounterExit` e `recordEncounterExternal`,
todos exportados por `@ai-fantasy/engine`. O teste do ponto de entrada confere a
lista completa da API pública.

O caso [eval/village/encounters](<../../eval/village/encounters/README.md>)
parte da fundação de duas famílias, dos presets padrão e da agenda de LAR-02 e
exercita o sussurro antes da chegada do terceiro, a fala de 15 s interrompida
aos 7 s, a chegada aos 6 s com urgência e cobrança aos 7 s, nove presentes no
quadrado, a paridade com o passo legado e o vencimento externo. O script
`node scripts/eval/village-encounters.ts` imprime a observação reproduzível;
`scripts/eval/village-encounters.test.ts` a confere com 7 testes.

Os testes novos passam: `encounter.test.ts` tem 15 testes e o cenário em
`scripts/eval/village-encounters.test.ts` tem 7. O
`npx vitest run --coverage --maxWorkers=4` passa com 4.150 testes em 237
arquivos, 90,76% de linhas e 77,64% de ramos; `coverage:diff` mede 94,90% das
linhas novas (447 de 471; mínimo 60%). O `npm run coverage` padrão, com todos os
workers, atingiu duas vezes o tempo-limite de 5 s do teste de entrada do site
em `apps/web/src/main.test.tsx`; o teste passa isolado. `npm run lint`,
`npm run typecheck`, `npm run docs:lint` e o `oss-gate.sh push --scan-only`
passaram na mesma árvore.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Terceiro entra após sussurro | Residentes 0 e 1 na atenção do encontro; residente 2 chega aos 6 s; o residente 0 sussurra para o 1 aos 0 s | O sussurro tem como único ouvinte o residente 1, com 3 ticks pendentes e próximo instante em 25.215 s; a chegada vira fato temporal em 25.206 s; a projeção do entrante em 25.220 s não contém o sussurro e a do ouvinte contém; em 25.206 s o entrante é só observador. |
| Interromper conversa por urgência | Fala CHAT de 15 s (3 ticks) do residente 0; urgência em 25.207 s, no segundo tick | O primeiro tick (5 s) é executado, dois são cancelados, o resto corporal é 2 s; `pending.ticks = 0`, `nextInstant = 25.207 s`, estado da cena igual ao legado depois de um tick e o fato do ato mantém rótulo e ouvintes. |
| Nove pessoas em um local | Residentes 0 a 8 presentes no quadrado; reunião de 0 a 7 e reunião de 0 a 8 | A primeira tem elenco `[0..7]` e o 8 como observador visível; a segunda tem `[0..7]` e o 8 no transbordo visível; a atenção inteira, a agenda e os nove presentes são preservados; o 8 atende uma segunda reunião às 25.250 s. |
| Entrar na sala no segundo 6 e disparar uma urgência no 7 com cobrança simultânea | Chegada do residente 2 em 25.206 s, urgência 40 e cobrança 41 em 25.207 s | Os três eventos são aplicados na ordem canônica, cada um uma vez; a cobrança é um `PAYMENT` em 25.207 s; a repetição da mesma lista devolve `IDLE` sem fato novo; o fim do ato preserva os ticks executados e o resto corporal 2 s. |

## Invariantes verificadas

- **Nenhum ausente vira ouvinte por pertencer à vila.** A projeção só coloca na
  atenção quem o encontro declara; o elenco é cortado da atenção e os presentes
  fora dela são observadores. Só personagens do elenco são ouvintes; os
  ouvintes da emissão e as cópias privadas excluem o residente 2 e qualquer
  outro residente ausente. A projeção de arquivo do entrante não mostra o
  sussurro anterior.
- **Limites de elenco visíveis e sem descarte.** A política constante fecha o
  elenco em oito, mostra o transbordo de atenção e os observadores presentes e
  preserva atenção, agenda e possibilidade de outro encontro para o nono. A
  projeção de nove atenção e a de oito atenção com nove presentes mantêm todos
  os residentes nos grupos.
- **Nenhum ouvinte retroativo.** O sussurro emitido antes da chegada tem
  ouvintes congelados; a chegada posterior é um fato temporal separado e não
  entra no ato, nas cópias nem na projeção do entrante.
- **Cada segundo e cada efeito pertencem a uma única execução.** O primeiro tick
  é aplicado uma vez e o tick encerrado não se repete; a urgência soma ao corpo
  apenas os segundos do tick cancelado; cada evento externo é aplicado uma vez
  pelo id e a repetição é ociosa; o estado de cena e o arquivo não duplicam
  fatos nem sorteios.
- **O prazo externo continua valendo.** A vila avança até 25.207 s com uma
  entrada de agenda nesse instante e um choque de −7; o evento é processado uma
  vez, o recibo é emitido uma vez e o saldo cai de 20 para 13. O encontro local
  está interrompido no mesmo instante e a duração local não é somada ao relógio.
- **Paridade sem choque.** Três decisões sem evento externo produzem os mesmos
  eventos, os mesmos sorteios e o mesmo estado da cena que `step` do motor de
  conversa.
- **Vínculos de quem não participou.** O `offstage` da cena, a fundação e as
  visitas permanecem iguais; os residentes fora do elenco não são recriados,
  alterados ou apagados.

## Critérios de aceite

- **Nenhum ausente vira ouvinte por pertencer à vila.** `projectEncounterParticipants`
  só inclui na atenção o encontro explícito e o teste do sussurro verifica os
  ouvintes congelados e as projeções; o caso `eval` observa
  `entrantSeesWhisper: false` e `hearerSeesWhisper: true`.
- **Limites de elenco têm política visível de grupos e atenção sem descartar
  moradores.** O teste de nove presentes e o de nove atenção conferem elenco,
  transbordo, observadores, agenda e o segundo encontro do nono; o caso `eval`
  registra os mesmos grupos.
- **Nenhum ouvinte retroativo.** O fato do ato conserva os ouvintes da emissão;
  a chegada em 25.206 s não altera o ato emitido em 25.200 s nem o alcance das
  cópias.
- **Cada segundo e cada efeito pertencem a uma única execução.** O teste de 15 s
  em 7 s verifica 1 tick executado, 2 cancelados e 2 s de corpo; o teste de
  chegada, urgência e cobrança verifica eventos uma vez e repetição ociosa; o
  caso `eval` confirma `applied: 3`, `repeatedOutcome: "IDLE"` e um único
  `PAYMENT`.
- **O prazo externo continua valendo.** O avanço da vila em 25.207 s processa a
  entrada uma vez e mantém a cobrança do encontro no mesmo instante, mesmo com a
  cena local interrompida.

## Decisões locais e limites

- A decisão e os ticks usam a metade de decisão do passo legado; o primeiro
  tick abre o drawer com o rng devolvido pela decisão. A paridade sem eventos
  externos é exata na sequência de eventos, nos sorteios e no estado.
- O elenco é o primeiro oito da atenção em ordem de residente. O excedente fica
  em `castOverflow`, os presentes fora da atenção em `observers`; nenhum entra
  na lista de ouvintes por isso.
- A urgência cancela os ticks correntes e futuros, acrescenta os segundos
  decorridos do tick cancelado ao `bodySeconds` e ainda aplica os eventos do
  mesmo instante; os eventos posteriores ficam em `remaining`.
- O resto corporal é guardado como acumulador sem um tick parcial novo nesta
  etapa. O relógio interno da cena legada continua em ticks de 5 s; o instante
  absoluto e os eventos externos usam o tempo da vila.
- Não entram mercado completo, sucessão patrimonial, direitos completos de
  moradia, alocação de tempo e renda, narração, rotas, mapa contínuo ou
  persistência. O saldo e a cobrança pertencem a LAR-04 e LAR-05; a cena é uma
  fatia local, não a campanha persistente.
- A validação completa do arquivo e das visitas pode custar O(n²) nos piores
  casos; a medição de VIL-03 decidirá índices.

Os cenários extras não automatizados estão em
`docs/engineering/test-backlog.md`, seção LAR-03.

## Reprodução

```bash
npx vitest run --project engine src/village/encounter.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-encounters.test.ts
node scripts/eval/village-encounters.ts
npm run lint
npm run typecheck
npm run coverage
npm run coverage:diff
npm run docs:lint
```

Saída de referência do script em 2026-12-19 (campos principais):

```text
whisper: listeners [1]; pendingTicks 3; nextInstant 25.215; arrivalAt 25.206
whisper: entrantSeesWhisper false; hearerSeesWhisper true; observersAtSix [2]
interruption: INTERRUPTED; executedTicks 1; cancelledTicks 2; bodySeconds 2
interruption: nextInstant 25.207; stateTick 1; pending { ticks: 0, bodySeconds: 2 }
simultaneous: ARRIVAL 25.206; URGENCY 25.207; CHARGE 25.207; charges 1; applied 3
simultaneous: repeatedOutcome IDLE; repeatedFacts 4; firstFacts 4
nine.observer: cast [0..7]; observers [8]; present 9
nine.overflow: cast [0..7]; castOverflow [8]; attention 9
nine.secondMeetingCast: [8]
parity: steps 3; sameEvents true; sameDraws true; sameState true
deadline: instant 25.207; outcome REACHED; processed 1; issued 1; balance 13
```
