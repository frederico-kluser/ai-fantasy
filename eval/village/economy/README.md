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
