# Verificação das visitas, da presença e dos encontros locais

**2026-12-19 · LAR-02.** Relatório da agenda individual, do índice de presença,
da mudança de local com tempo de indisponibilidade, dos encontros com atenção
própria e das lembranças privadas. A especificação é
[visitas da vila](<../engineering/village-visits.md>); o ADR,
[0042](<../architecture/adr/0042-village-visits-and-local-encounters.md>).
Nenhum caso depende de rede, chave, relógio real, sorteio ou modelo.

## Resultado

O [PR #107](<https://github.com/frederico-kluser/ai-fantasy/pull/107>) entrega
`VISITS_FORMAT_VERSION`, `VISIT_ACTIVITIES`, `VISITS_ERROR_CODES`,
`VillageVisits` e os tipos de estadia, mudança, encontro, presença e erro;
`emptyVillageVisits`, `checkVillageVisits`, `planStay`, `planMove`,
`planMeeting`, `presenceIndex`, `presenceOfResidentAt`,
`presentResidentsAtPlace`, `agendaOfResident`, `movesOfResident`,
`meetingsOfResident`, `commonMeetingOptions`, `recordMeetingMemories`,
`villageVisitsSchema` e `parseVillageVisits`, todos exportados por
`@ai-fantasy/engine`. O teste do ponto de entrada confere a lista completa da
API pública.

O caso [eval/village/visits](<../../eval/village/visits/README.md>) parte da
fundação de duas famílias e exercita a porta fechada, os compromissos
coincidentes, a saída da oficina antes do segredo, o ciclo de lugares, os
horários escalonados e o determinismo. O script
`node scripts/eval/village-visits.ts` imprime a observação reproduzível;
`scripts/eval/village-visits.test.ts` a confere.

Os testes novos passam: `visits.test.ts` tem 14 testes e o cenário em
`scripts/eval/village-visits.test.ts` tem 4. `npm run coverage` passa com
4.076 testes em 231 arquivos, 90,73% de linhas e 78,75% de ramos;
`coverage:diff` mede 89,18% das linhas novas (363 de 407; mínimo 60%).
`npm run lint`, `npm run typecheck`, `npm run docs:lint` e
`oss-gate.sh push --scan-only` passaram na mesma árvore.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Visita com porta fechada | Residente 5 conhece a oferta `WORK` da oficina 3, mas a lista de entrada é `[0, 4]` | `planStay` devolve `ENTRY_DENIED` com residente 5 e lugar 3; o estado continua vazio. |
| Dois compromissos coincidentes | Residente 0 com trabalho na oficina em `[21.600, 30.000)` e lazer na praça em `[29.000, 32.000)` | A segunda estadia devolve `AGENDA_CONFLICT` com residente 0; a primeira permanece e a agenda tem uma estadia. |
| Sair da oficina antes de um segredo | Residentes 0, 4 e 5 trabalham na oficina; 0 sai às 30.000 s com 600 s de indisponibilidade e chega em casa às 30.600 s; encontro anterior às 22.000 s e segredo às 31.000 s | O 0 está ausente em 30.000 e 30.599, presente em casa em 30.600 e sua projeção contém apenas o encontro das 22.000 s; o segredo aparece só em 4 e 5. |

## Invariantes verificadas

- **Nenhum encontro simultâneo incompatível.** Dois encontros sobrepostos do
  residente 0 devolvem `MEETING_CONFLICT`; a segunda estadia sobreposta devolve
  `AGENDA_CONFLICT`; a presença tem no máximo um lugar por residente e a
  capacidade é conferida em todo o intervalo da estadia.
- **Quem saiu não ganha lembranças posteriores.** O segredo é registrado como
  fato `OCCURRENCE` no arquivo e como cópias privadas `DIRECT` somente dos
  participantes presentes; a projeção do residente 0 em 50.000 s não contém o
  fato. A presença dele é nula durante todo o trânsito.
- **Atenção separada de presença.** O residente 2 está na praça durante o
  encontro entre 0 e 1, mas não está na atenção e não recebe fato nem notícia.
- **Interseção comum de lugar.** No ciclo de lugares (casa para 0 e 2, oficina
  para 1 e 2, praça para 0 e 1), cada dupla tem uma opção comum e o trio tem
  zero opções; planejar o trio devolve `NO_COMMON_PLACE`.
- **Interseção comum de horário.** Três estadias escalonadas na praça se
  sobrepõem duas a duas, mas não as três; o trio devolve `NOT_PRESENT` para o
  residente 2 e a dupla continua válida.
- **Presença, entrada e capacidade no tempo.** A fundação fornece a ocupação
  inicial; `planStay` recusa entrada negada, sobreposição com a ocupação
  inicial ou outra estadia e capacidade excedida. A capacidade futura é
  conferida mesmo quando o limite só é atingido no meio do intervalo.
- **Determinismo e validade externa.** Planejar o mesmo dia em ordens opostas
  produz o mesmo estado, o mesmo índice de presença e o mesmo JSON; o estado
  passa por `parseVillageVisits`, volta por JSON e recusa versão desconhecida
  e campo de apresentação. O caminho não usa `Date`, `Math.random`, I/O,
  rede, sorteio ou modelo.

## Critérios de aceite

- **Uma pessoa não participa simultaneamente de encontros incompatíveis.** O
  teste de encontros sobrepostos em `visits.test.ts` chama `planMeeting` duas
  vezes para o residente 0 em intervalos que se cruzam; a segunda devolve
  `MEETING_CONFLICT` e o estado conserva o primeiro encontro. O caso `eval`
  cobre a atenção separada da presença e as interseções comuns; encontros
  sobrepostos em outros horários ficam no backlog de cenários.
- **Quem saiu não ganha lembranças do que ocorreu depois.** O teste de
  `visits.test.ts` e o caso `eval` registram o encontro anterior e o segredo
  com `recordMeetingMemories`; a projeção do residente 0 em 50.000 s tem
  apenas o fato de 22.000 s e uma notícia, enquanto a de 4 tem os dois fatos e
  duas notícias. A observação `secret` do script confirma os destinatários
  `[0, 4, 5]` no primeiro encontro e `[4, 5]` no segredo.

## Decisões locais e limites

- A mudança é um evento lógico que liga a presença de origem terminando em
  `departAt` a uma estadia de destino que começa em `arriveAt`; o tempo de
  indisponibilidade é configurável por mudança e zero é aceito.
- O encontro é atenção sobre presença existente, não cria presença; a atenção
  não pode ser vazia e pode ter um residente. A interseção é verificada para o
  grupo inteiro, não par a par.
- A memória usa o arquivo e as projeções de ARQ-01; `recordMeetingMemories` é
  um acréscimo não idempotente e cada encontro deve ser registrado uma vez.
- Não entram mercado completo, sucessão patrimonial, direitos completos de
  LAR-05, alocação de tempo e renda de LAR-06, encontro de conversa de LAR-03,
  rotas, mapa contínuo, persistência, servidor ou narração. O estado não
  substitui `VillageAdvanceState`, a agenda lógica de TEM-03 ou o arquivo
  persistente; a validação é O(n²) e a medição de VIL-03 decidirá índices.

Os cenários extras não automatizados estão em
`docs/engineering/test-backlog.md`, seção LAR-02.

## Reprodução

```bash
npx vitest run --project engine src/village/visits.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-visits.test.ts
node scripts/eval/village-visits.ts
npm run lint
npm run typecheck
npm run coverage
npm run coverage:diff
npm run docs:lint
```

Saída de referência do script em 2026-12-19 (campos principais):

```text
closedDoor: ENTRY_DENIED, residente 5, lugar 3, 0 estadias
coincident: AGENDA_CONFLICT, residente 0, 1 estadia
secret.move: 600; arriveAt: 30.600; ausente em 30.000 e 30.599; presença em 30.600
secret.workshopAtSecret: [4, 5]; earlierRecipients: [0, 4, 5]; secretRecipients: [4, 5]
secret.departedFacts: [22.000]; secret.attendeeFacts: [22.000, 31.000]; archiveFacts: 2
cyclic.pairs: cada dupla com seu lugar; cyclic.trio: []; trioCode: NO_COMMON_PLACE
staggered: trioOptions 0, pairMeetings 1, trioCode NOT_PRESENT, trioResident 2
deterministic: sameState, samePresence, sameJson e roundTrip verdadeiros
```
