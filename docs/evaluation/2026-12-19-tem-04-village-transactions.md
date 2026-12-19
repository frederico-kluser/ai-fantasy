# Verificação das transações atômicas da vila

**2026-12-19 · TEM-04.** Relatório do redutor de transações, do identificador idempotente, da
arbitragem de pedidos e do registro causal. A especificação é
[transações da vila](<../engineering/village-transactions.md>); o ADR,
[0037](<../architecture/adr/0037-village-transactions.md>). Nenhum caso depende de rede, chave,
relógio real ou modelo.

## Resultado

O [PR #102](<https://github.com/frederico-kluser/ai-fantasy/pull/102>) entrega o redutor
`runTransaction` e `createTransactionState`, os tipos de operação, recibo, conflito, efeito e
erro, os ids marcados e as constantes do perfil, exportados por `@ai-fantasy/engine`;
o teste do ponto de entrada confere a lista completa da API pública. Os testes de
`packages/engine/src/village/` passam: a suíte tem 104 testes, incluindo os 10 de
`packages/engine/src/village/transactions.test.ts`. O `npm run coverage` passou com 3.991 testes
em 222 arquivos, 91,83% de linhas e 81,83% de ramos no repositório, e os limiares do motor
(85% de linhas e 75% de ramos) passaram. `npm run lint`, `npm run typecheck` e
`npm run docs:lint` foram executados na mesma árvore.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Duas reservas do último quarto | Recurso de capacidade 4 com uma reserva de 3 vagas; duas intenções iguais pedem 1 vaga em `[100, 200)` | Um único novo titular; o outro recebe `REFUSED` com `SLOT_UNAVAILABLE`, quantidade 1, disponível 0 e a operação bloqueadora. O sorteio nomeado é registrado e a inversão das duas intenções produz o mesmo estado, recibos, efeitos e sorteios. |
| Reapresentar uma compra | Compra com transferência de 5 e reserva de 1 vaga, enviada duas vezes com o mesmo `operationId` e conteúdo | O segundo envio devolve o recibo anterior em `replayed`, sem efeito, reserva, saldo ou sorteio novo. O mesmo id com outro conteúdo emite `CONFLICT` com `OPERATION_CONFLICT` e não repete efeito. |
| Falha no último efeito da transação | Choque de +5, um choque de −100 na conta com 15 após o primeiro e uma intenção | `NEGATIVE_BALANCE` com `APPLY_SHOCKS`, operação, conta, exigido 100 e disponível 15; o estado anterior fica intacto, sem saldo, efeito, recibo, reserva ou sorteio parcial. |
| Inverter duas famílias e injetar falha no último lançamento | Duas famílias querem uma vaga exclusiva; a de maior direito faz uma compra de duas contrapartes cuja última linha é a transferência sem saldo | Nos dois sentidos de entrada o estado é igual: a compra é recusada por `INSUFFICIENT_BALANCE` na linha 1, a outra família fica com a vaga e não há reserva, saldo, efeito ou sorteio parcial da compra. |

## Invariantes verificadas

- **Direito, urgência, prazo, espera e sorteio.** Um único lote com pares que diferem só em cada
  critério: maior direito vence, depois maior urgência, menor prazo (nulo por último), maior
  espera e, entre critérios exatamente iguais, a permutação uniforme do sorteio `TIE_BREAK`; o
  direito zero é recusado com `NO_RIGHT` e não consome sorteio.
- **Intervalo `[start, end)`.** Um pedido em `[199, 200)` ainda é bloqueado pela reserva
  `[100, 200)`, e outro em `[200, 300)` é aceito no instante 200, depois de um efeito `RELEASE`
  causado pelo `RESERVE` original.
- **Causas e fases.** Uma intenção que cita o efeito de um choque da mesma transação encadeia a
  partir dele; uma intenção que cita um efeito que só a arbitragem criaria falha com
  `FUTURE_REFERENCE` e o lote anterior fica intacto. Choque, contrato válido, contrato em mora e
  intenção do mesmo instante aparecem nas fases `APPLY_SHOCKS`, `SETTLE_TRANSFERS`,
  `ASSESS_OVERDUE` e `ARBITRATE`, sem saldo negativo.
- **Sorteio nomeado.** O endereço do desempate usa domínio `TIE_BREAK`, propósito 1, entidade igual
  à âncora do componente (menor `operationId`), instante da transação, causa 0 e posição 0 para o
  primeiro par empatado; o teste reproduz o vencedor com `drawVillage` independente do redutor.
- **Determinismo.** O resultado das duas ordens de entrada é comparado por igualdade profunda de
  estado, recibos, efeitos e sorteios; não há `Date`, `Math.random`, relógio, rede ou modelo no
  caminho.

## Critérios de aceite

- **Cada recurso exclusivo tem no máximo um novo titular por operação válida.** O teste do último
  quarto verifica uma reserva de capacidade 4 com uma única nova titular; o teste de duas
  famílias verifica capacidade 1 com um só ocupante. A conferência de capacidade percorre os
  pontos de início do candidato e das reservas sobrepostas e recusa a linha que excede a
  capacidade.
- **Falha mantém o estado anterior e informa o conflito sem consumir efeitos duplicados.** O
  choque que deixaria saldo negativo devolve o diagnóstico e a cópia privada é descartada; o
  estado comparado antes e depois não contém saldo, efeito, recibo, reserva ou sorteio do lote
  falho. Reenviar uma compra não repete efeito nem sorteio e o conflito de conteúdo gera recibo
  próprio.
- **A mesma vaga tem um só ocupante; a permutação preserva resultados e uma falha não deixa
  reserva, saldo, evento ou sorteio parcial.** Os testes de inversão comparam o estado inteiro e
  os efeitos; no caso de duas contrapartes, as duas linhas da compra são aplicadas numa cópia
  privada e a falha da última descarta a reserva da primeira. O registro causal não publica causa
  futura nem efeito parcial.

## Limites

O redutor não persiste o estado nem grava no servidor; a persistência e o schema do estado
pertencem a ARQ-01/ARQ-02. Ele não define as regras econômicas que produzem choques, contratos,
direitos, espera e obrigações vencidas; recebe entradas tipadas e valida o que consome.
Pagamento parcial, juros e renegociação ficam fora. A ligação com ondas e fases de TEM-03
pertence a TEM-05; a cópia do rascunho por pedido e a conferência de capacidade por linha ainda
não foram medidas em lote grande (VIL-03). Nenhum arquivo de sessão, preset ou calendário foi
alterado.

## Reprodução

```bash
npx vitest run --project engine src/village
npx vitest run --project engine src/index.test.ts
npm run coverage
npm run coverage:diff
npm run lint
npm run typecheck
npm run docs:lint
```
