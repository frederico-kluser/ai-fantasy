# Verificação do avanço da vila até um instante

**2026-12-19 · TEM-05.** Relatório da API pura de avanço, dos contadores passivos com resto,
dos resultados separados e da comparação de um mês com a referência de passos curtos. A
especificação é [avanço da vila](<../engineering/village-advance.md>); o ADR,
[0038](<../architecture/adr/0038-village-advance.md>). Nenhum caso depende de rede, chave,
relógio real ou modelo.

## Resultado

O [PR #103](<https://github.com/frederico-kluser/ai-fantasy/pull/103>) entrega
`advanceVillage`, `createVillageAdvanceState`, `createPassiveCounter` e
`setOperatorPause`, além dos tipos de estado, contador, decisão, histórico, despertar,
resultado e erro, exportados por `@ai-fantasy/engine`; o teste do ponto de entrada confere a
lista completa da API pública. Os testes de `packages/engine/src/village/` passam (118
testes, incluindo os 14 de `packages/engine/src/village/advance.test.ts`) e os 2 testes de
`scripts/eval/village-advance.test.ts` passam. O `npm run coverage` passou com 4.007 testes
em 224 arquivos, 91,94% de linhas e 81,62% de ramos no repositório, com os limiares do motor
aprovados. `npm run lint`, `npm run typecheck` e `npm run docs:lint` foram executados na
mesma árvore.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Um dia em quatro avanços | Dia com salário (+9), três contratos, evento futuro em 86.401 s e contador com resto; avanço único e quatro cortes de 21.600 s | Estado, histórico, restos e `nextWake` iguais; o evento de 86.401 s continua pendente nos dois caminhos. |
| Ano vazio | Agenda vazia e contador sem limiares, alvo de 31.536.000 s | `IDLE` no alvo, nenhum registro de histórico, nível 13.515.428 e resto 4 com escala 7 e taxa 3; transação fechada no alvo. |
| Interrupção no meio de eventos simultâneos | Três eventos no segundo 100; a decisão do segundo choque deixaria o saldo negativo | `TRANSACTION_ERROR` com `NEGATIVE_BALANCE`; o estado de entrada conserva os três eventos, nenhum efeito, recibo ou sorteio; com a decisão válida os três eventos são consumidos uma vez e os saldos fecham em 3 e 3. |
| Cortes em 7, 43.200, 86.399 e 86.400 s | Para cada corte, uma cobrança de 7 devida exatamente no corte e uma transferência de 5 no segundo seguinte | A cobrança no limite é consumida e a transferência continua pendente; no segundo seguinte a transferência é processada uma vez, sem duplicar recibo, efeito ou saldo. |

## Critérios de aceite

- **Avanço integral e dividido produzem o mesmo estado e histórico causal.** O teste do dia em
  quatro avanços compara estado, histórico e `nextWake`; a execução de um mês contínua e
  particionada compara estado, histórico, hash canônico, restos, agenda e próxima chave. O
  histórico registra instantes com evento, efeito, recibo, sorteio ou cruzamento; uma
  fronteira de partição sem causa não cria registro nem transação com saída.
- **Nenhum evento posterior ao limite é consumido.** Nos quatro cortes, a entrada do segundo
  seguinte permanece na agenda com o mesmo id e instante; o recibo da transferência só
  aparece depois do corte seguinte. O teste do dia também conserva o evento de 86.401 s.
- **Execução contínua e particionada têm o mesmo histórico, restos, agenda e próxima chave.**
  O estado fechado guarda a transação com recibos, efeitos, sorteios e próximo endereço, a
  agenda com a próxima chave de evento e os contadores com nível e resto; `nextWake` é
  derivado do estado. Os testes cobrem os quatro cortes pedidos, o dia em quatro avanços e o
  mês com referência independente.

## Contadores, limiares e passos locais

- **Resto e composição.** Com `x = 7498`, `a = 0`, `d = 3`, `r = 2`, o salto de 3 s alcança
  7500; a divisão em três avanços de 1 s conserva os mesmos nível, resto, histórico e
  cruzamento. O teste `given a constant rate with a unit remainder...` confere a igualdade.
- **Primeiro limiar.** O teste de subida para no segundo 3 com `THRESHOLD`; retomar até o
  segundo 4 fecha em `IDLE`, com nível 7500 e resto 2. O teste de descida (`x = 10`, `r = −2`,
  limiar `FALL` em 5) para no segundo 3, com nível 4.
- **Passo local.** Um alarme no segundo 2 troca a taxa do contador de 1 para 0; o salto para o
  segundo 10 não atravessa o alarme e termina com nível 2, sem limiar. O histórico registra o
  evento do segundo 2.

## Comparação de um mês

Saída de `node scripts/eval/village-advance.ts` em 2026-12-19. O mês sintético tem 30 dias
(2.592.000 s), refeições diárias que reduzem o contador de fome em 1.200, salário de 9 e
cobrança de 7 no fim de cada dia, um limiar de subida em 7.500 e um segundo contador sem
limiar. A coluna `advances` mede chamadas a `advanceVillage` (incluindo retomadas após
`THRESHOLD`) nas linhas de salto e passos de 1 s na referência; a paridade compara estado,
histórico e `nextWake`.

| Execução | Avanços/passos | Registros | Processados | Efeitos | Recibos | Cruzamentos | Fome | Outro contador | Hash | Paridade |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- |
| Contínua | 7 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` | Sim |
| Quatro cortes por dia | 126 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` | Sim |
| Cortes 7/43.200/86.399/86.400 | 126 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` | Sim |
| Referência de passos de 1 s | 2.592.000 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` | Sim |

A referência de passos curtos integra cada contador segundo a segundo, detecta o cruzamento
pelo lado do nível antes e depois do segundo e chama a agenda e o redutor só nos segundos
devidos. O hash é o `hashState` canônico de replay (FNV-1a de 64 bits), não uma prova
criptográfica.

## Limites

O avanço é puro: não persiste, não grava no servidor e não define as regras econômicas que
produzem choques, contratos e obrigações. A transação é chamada uma vez por instante fechado,
inclusive em despertar só de limiar; a medição de quantas chamadas e de quanto custa um mês
real fica para VIL-03. Não há orçamento de operações por avanço nesta etapa; os limites de
onda, eventos e filhos são os de TEM-03. O mês de 30 dias é sintético, o hash é de replay e
a comparação não mede tempo de parede, memória nem campanhas reais. Persistência, restauração
e formato durável pertencem a ARQ-01/ARQ-02.

## Reprodução

```bash
npx vitest run --project engine src/village
npx vitest run --project engine src/index.test.ts
npx vitest run --project scripts scripts/eval/village-advance.test.ts
node scripts/eval/village-advance.ts
npm run coverage
npm run coverage:diff
npm run lint
npm run typecheck
npm run docs:lint
```
