# Verificação dos estágios de vida e da capacidade funcional da vila

**2026-12-19 · VID-01.** Relatório dos estágios de vida, da dependência de
cuidados, das capacidades funcionais, da incerteza de nascimento e dos eventos
do calendário de vida. A especificação é
[estágios de vida](<../engineering/village-life-stages.md>); o ADR,
[0044](<../architecture/adr/0044-village-life-stages-and-functional-capacity.md>).
Nenhum caso depende de rede, chave, relógio real ou modelo.

## Resultado

O [PR #108](<https://github.com/frederico-kluser/ai-fantasy/pull/108>) de VID-01
entrega `createVillageLifeState`, `advanceLife`,
`checkVillageLifeState`, `lifeCalendarEvents`, `lifeAgeAt`, `lifePositionOf`,
`careDependencyOf`, `parseVillageLifeState`, `villageLifeStateSchema`, as
constantes e os tipos do estado de vida, exportados por `@ai-fantasy/engine`. O
teste do ponto de entrada confere a lista completa da API pública.

Os testes novos passam: `packages/engine/src/village/life.test.ts` tem 31
testes e o cenário `scripts/eval/village-life.test.ts` tem 2. `npm test` tem
4.109 testes em 233 arquivos. O `npm run coverage` mediu 90,79% de linhas e
78,65% de ramos; o `coverage:diff` mediu 93,06% das linhas novas (349 de 375;
mínimo 60%). `npm run lint`, `npm run typecheck`, `npm run docs:lint` e
`npm run governance` passaram na mesma árvore. O `oss-gate.sh push --scan-only`
passou sem segredos.

O caso [eval/village/life](<../../eval/village/life/README.md>) tem três
moradores sintéticos: um nascimento exato com aniversário de 18 anos dentro de
uma janela de encontro, um fundador com intervalo explícito e imputação
`MIDPOINT` e um fundador sem data com posição declarada. O script
`node scripts/eval/village-life.ts` imprime a observação reproduzível com hash
canônico `7a302b71ce1e82f0`; o teste confere o caso sem IA, relógio, rede ou
chave.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Aniversário durante encontro | Morador com nascimento exato 17 anos antes da época; janela aberta dos dias 360 a 370; 18.º aniversário no dia 365 | A janela lista o aniversário do ano 2 e a transição para `ADULT` no instante 31.536.000 s; avançar no aniversário registra uma transição (passo 7) e avançar no fim do encontro não a repete. |
| Reabrir após mudança de etapa | Morador nascido no dia 68 do ano 1; avanço até os 13 anos; estado salvo e relido por `parseVillageLifeState`; avanço até os 18 | O estado relido é igual; entram apenas os passos 6 e 7, a posição final é `ADULT` e não há transição duplicada. |
| Fundador sem data detalhada | Fundador com `bornAt` nulo, intervalo explícito e fundador `UNKNOWN` com posição `ADULT`; faixa de apresentação fora da semente | O estado grava o intervalo e uma única imputação `MIDPOINT`; idade 40, aniversário e transição trazem `APPROXIMATE`; o fundador sem data não recebe idade, aniversário, transição nem data retroativa. |

## Invariantes verificadas

- **Transição única e valor no estado.** A posição guarda `step`, `stage`,
  `care` e `capabilities`; a lista `transitions` registra cada passo uma vez.
  O avanço contínuo e o avanço em cortes produzem o mesmo estado, as mesmas
  transições e o mesmo hash; repetir o avanço no mesmo instante devolve o mesmo
  estado, e voltar no tempo é `PAST_INSTANT`. A checagem recalcula a linha do
  tempo e recusa uma transição faltante, repetida ou com a data errada.
- **Datas aproximadas reproduzíveis e identificadas.** O intervalo é gravado,
  a imputação `MIDPOINT` fica registrada uma vez e a checagem rejeita uma
  imputação alterada. Idade, aniversários e transições de um nascimento
  aproximado trazem `APPROXIMATE`.
- **Faixa legada fora do estado.** O esquema estrito recusa `ageBand` no
  documento; o estado não guarda nome, descrição ou rótulo. Um nascimento exato
  é recusado quando a identidade de TEM-01 não tem `bornAt`, e o fundador sem
  data não ganha data pelo rótulo.
- **Estágios, cuidado e capacidades.** A tabela de 16 passos foi verificada em
  cada idade de 0 a 90 anos; a dependência de cuidados é derivada de
  `selfCare` e `mobility` e guardada. O perfil vem de hipóteses sintéticas
  documentadas com origem e limites.
- **Calendário de vida e reforma.** Aniversários usam `birthdayInYear` de
  TEM-01; uma reforma que suprime o aniversário o desloca para o próximo dia
  válido com `suppressed` verdadeiro. Os eventos são ordenados por instante,
  morador, tipo e ano ou passo, e um fundador sem data não gera eventos.
- **Validação externa e determinismo.** `villageLifeStateSchema` valida a forma
  estrita; versão desconhecida, capacidade acima da escala e documento
  adulterado são recusados sem leitura parcial. O caso roda sem relógio,
  aleatoriedade, I/O ou chamada de modelo.

## Critérios de aceite

- **Cada transição ocorre uma vez e o valor usado nas decisões está no
  estado.** `life.test.ts` verifica a posição guardada em cada passo, a
  transição única no aniversário dentro do encontro, a retomada após mudança de
  etapa e a paridade entre avanço contínuo e em cortes. `checkVillageLifeState`
  reconstrói a linha do tempo de TEM-01 e nomeia residente, passo e campo de
  qualquer transição faltante, repetida ou fora da data. `lifePositionOf` lê a
  posição guardada.
- **Datas aproximadas são reproduzíveis e identificadas.** O estado aproximado
  guarda intervalo, método `MIDPOINT`, instante imputado e certeza; a criação
  duas vezes e a ida e volta por JSON produzem o mesmo estado e o mesmo hash. O
  relatório do caso registra a imputação e o hash do avanço final.

## Limites

O estado não implementa morte, fertilidade, gestação, doença, lesão,
recuperação, cuidado prestado, sucessão, mercado, direitos de moradia nem
persistência de campanha. Não há parâmetros clínicos, diagnóstico, medicamentos,
órgãos ou taxas estocásticas nesta etapa. A tabela de idade é uma hipótese
sintética, não calibração histórica; o calendário de referência de 365 dias é
um fixture. O encontro é lateral ao calendário de vida e sua integração pertence
a LAR-02, LAR-03 e às tarefas consumidoras. Um fundador sem data permanece sem
aniversários até uma entrada futura registrar um intervalo ou uma data por regra
própria.

Os cenários extras não automatizados estão em
`docs/engineering/test-backlog.md`, seção VID-01.

## Reprodução

```bash
npx vitest run --project engine src/village/life.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-life.test.ts
node scripts/eval/village-life.ts
npm test
npm run lint
npm run typecheck
npm run coverage
npm run coverage:diff
npm run docs:lint
npm run governance
```
