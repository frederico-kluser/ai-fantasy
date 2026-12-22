# Dois lares, dez sacas e uma ferramenta

O perfil doméstico de ECO-01 lê a [fundação das duas famílias](<../foundation/two-families.json>),
a [abertura de moradia](<../housing/domestic.json>), os [saldos físicos](<opening.json>)
e o [catálogo e diário](<domestic.json>). Todos os valores são sintéticos.
O contrato está na [especificação de economia](<../../../docs/engineering/village-economy.md>).

## Reprodução

Com Node 24 e dependências do lockfile, na raiz do repositório, execute

```bash
npx vitest run --project engine --project scripts src/village/economy.test.ts src/index.test.ts scripts/eval/village-economy.test.ts --maxWorkers=1
node scripts/eval/village-economy.ts
```

O segundo 1 separa três das dez sacas da família 0. No segundo 3 uma das três
se perde. A entrega autorizada no segundo 4 e cumprida no 5 deixa duas sacas
para a família 1. Entre 5 e 10 a pessoa 3 pode usar a ferramenta 50. No
segundo 7 a pessoa 1 recebe 6.000 das 10.000 cotas da pessoa 4. A pessoa 0
continua com a custódia, trabalha do segundo 12 ao 16 e gasta uma das duas
peças para reparar a ferramenta. A casa 0 muda de titular no segundo 15.

O ensaio tenta ainda misturar peças e sacas e cumprir a mesma partilha de
novo. A execução termina após os dois controles. A primeira diferença
entre a ordem declarada e sua inversão é delimitada pelos segundos
verificados. O valor `null` indica igualdade em todas as leituras.

## Medição externa

Para comparar os custos no mesmo perfil, cronometre cada observação após
o aquecimento e compare os resultados. O [relatório de ECO-01](<../../../docs/evaluation/2026-12-22-eco-01-village-economy.md>)
registra os tempos e as assinaturas observadas.

```bash
node --input-type=module <<'JS'
import {strict as assert} from "node:assert";
import {observeVillageEconomy as observe} from "./scripts/eval/village-economy.ts";
const reference=observe();
const elapsed=[];
for (let i=0;i<20;i++) {
  const start=process.hrtime.bigint();
  const report=observe();
  elapsed.push(Number(process.hrtime.bigint()-start)/1e6);
  assert.deepStrictEqual(report,reference);
}
elapsed.sort((a,b)=>a-b);
const average=elapsed.reduce((sum,x)=>sum+x,0)/elapsed.length;
console.log(JSON.stringify({node:process.version,runs:elapsed.length,average,p95:elapsed[18],elapsed,reference},null,2));
JS
```

## Cadeia de produção de ECO-02

A [oficina sintética](<production.json>) usa a mesma fundação e moradia.
A conta 2 fornece 130 unidades monetárias e começa sem mercadorias.
Os turnos 100, 101 e 102 oferecem trabalho na oficina 3. A fonte 90
contém 10 kg de potencial no dia zero. A chave de sorteio usa as palavras
4 e 8. O [contrato](<../../../docs/engineering/village-production.md>)
explica os pedidos e a [medição](<../../../docs/evaluation/2026-12-22-eco-02-village-production.md>)
registra o resultado.

```bash
npx vitest run --project engine --project scripts src/village/production.test.ts src/village/economy.test.ts src/index.test.ts scripts/eval/village-production.test.ts --maxWorkers=1
node scripts/eval/village-production.ts
```

O ensaio compara a cadeia completa, a safra de 6 kg, a parada no segundo
32.400, a retomada por mais 30 minutos, a disputa do último lote e a perda
de 3 kg na interrupção. Cada comparação inverte pedidos, residentes e
ofertas. O controle negativo acrescenta um quilo indevido de alimento.

## Contratos e folha de ECO-03

O [documento de folha](<payroll.json>) contém a abertura de caixa e os
dados de trabalho sobre a mesma fundação das duas famílias. A unidade 7
tem conta 2, 20 kg de grão e ferramenta 50. A pessoa 0 aceita a oferta
200 com a resposta 201. O trabalho 101 começa no segundo 30.600, termina
no 34.200 e pode render 120 unidades ao lar 0. A folha vence em 86.400.

```bash
npx vitest run --project engine --project scripts src/village/payroll.test.ts src/village/production.test.ts src/village/health.test.ts src/index.test.ts scripts/eval/village-payroll.test.ts scripts/eval/village-production.test.ts scripts/eval/village-health.test.ts --maxWorkers=1
node scripts/eval/village-payroll.ts
```

O ensaio altera saúde, caixa, modalidade, saída e presença. Para cada uma
das sete variantes, reabre o documento, inverte os turnos e pedidos e
compara o fechamento inteiro. A retomada contém duas etapas. O controle
negativo retira o direito a receber sem alterar a dívida correspondente.
A medição externa acima se aplica com `observeVillagePayroll` de
`scripts/eval/village-payroll.ts`. Consulte o
[contrato](<../../../docs/engineering/village-payroll.md>) e a
[medição](<../../../docs/evaluation/2026-12-22-eco-03-village-payroll.md>).

## Crédito e mora de ECO-06

A [ficha de reprodução](<credit.md>) usa o caixa de
[dois domicílios](<credit.json>), uma oferta percebida e o painel local
de risco. Compara a cobrança vencida, o perdão, a prorrogação de apenas
uma prestação e o pagamento integral. O histórico de notícia afeta o
próximo limite. Somente lançamentos autorizados alteram o saldo.
