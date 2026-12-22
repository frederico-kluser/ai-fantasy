# ECO-05 — Uma conta doméstica, oito controles

Na raiz da revisão com Node 24 e dependências instaladas execute o
[ensaio](<../../../scripts/eval/village-budget.ts>) e os testes
sintéticos.

```bash
node scripts/eval/village-budget.ts
npx vitest run --project engine --project scripts src/village/budget.test.ts scripts/eval/village-budget.test.ts --maxWorkers=1
```

## Entradas

[`budget.json`](<budget.json>) fixa o caixa de quatro, oito unidades
de alimento disponíveis com o fornecedor, principal de sete, prestação
de três e os três pedidos indivisíveis de R10. Os
[casos](<../../../scripts/eval/village-budget-cases.ts>) também
reutilizam a [hora de lazer](<../leisure/hour.json>), o
[turno interrompido](<payroll.json>) e o
[leilão local](<../../../scripts/eval/village-market-cases.ts>).
A conta doméstica 0 paga ao fornecedor 1. A moeda é o recurso 0,
o alimento é o 4 e o grão é o 1. A folha tem um empregador na
conta 2. Os dados são sintéticos e usam o perfil 1.

## Previsões

| Controle | Mudança na entrada | Resultado verificável |
| --- | --- | --- |
| `marginal` | Duas unidades para a pessoa 2, importância 12, meia satisfação 1 | As duas unidades rendem 6 e 2 pontos |
| `basket` | Caixa 4, opções de preço 3, 2 e 2, respectivamente 5, 3 e 3 pontos | As compras 11 e 12 rendem 6 pontos |
| `shared` | Duas refeições de preço 4 com importância 12 e 16, dois proponentes autorizados | A pessoa 1 recebe a refeição |
| `restricted` | Mesma abertura com tetos 4 e 0 | A pessoa 0 recebe a refeição |
| `dependent` | O ingresso da pessoa 0 e a refeição da pessoa 2 custam três, caixa 3 | Compra de alimento com entrega e baixa, ingresso preterido |
| `partial` | Crédito 7, amortização 3 | Caixa 4, poupança e consumo zero |
| `wage` | Trabalho de 1.817 segundos e caixa de 10 no empregador | Salário recebido 10, atraso 50 e caixa final 15 |
| `trade` | Um quilo de grão com limites 12 e 6 | Estoque comprado por 9, caixa final 11 e consumo zero |

## Conferência

A cada caso o programa serializa o livro de abertura, confere o esquema
na reabertura, inverte pedidos, porções e autorizações e repete a decisão
com os demais dados de origem preservados. Confira os hashes e o
resultado completo contra a [medição](<../../../docs/evaluation/2026-12-22-eco-05-village-budget.md>).
Em cada linha, `matches` indica igualdade estrutural dos resultados e
`closes` indica conciliação pelo relatório do livro. `divergence`
indica o primeiro caso com falha e seu intervalo, ou `null`.

Os [testes](<../../../packages/engine/src/village/budget.test.ts>)
também variam o dinheiro reservado, a disponibilidade de moradia,
o pagamento do salário, a reserva física do fornecedor e a validade
dos recibos. Uma casa onerosa conhecida precisa de uma conta de
serviço. Os quatro direitos de ocupação desse controle recebem as
frações do pagamento mesmo quando uma pessoa não está na estadia
consultada. Consulte o [contrato](<../../../docs/engineering/village-budget.md>)
para distinguir o intervalo de conciliação do término do ingresso.
