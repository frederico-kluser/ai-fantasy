# Hipóteses sobre o mesmo segredo

A [configuração](<beliefs.json>) usa a coorte sintética de
[VID-04](<../family/README.md>) com chave 101 e 202 e formação neutra
de PSI-04. A [montagem dos recibos](<../../../scripts/eval/village-inference-records.ts>)
prepara o arquivo, as impressões e as anotações de alegações para PSI-02.
As perguntas e os planos de MEN-01 não fazem sorteios.

No segundo 100, a pessoa 1 diz a 2 a versão 1 ou 2 da proposição 7.
A pessoa 0 não recebe essa mensagem. No segundo 101, 2 repassa a mensagem
a 0, citando 1. Os dois ramos têm o mesmo fato. O ensaio compara as
leituras privadas completas antes e depois da primeira pista. Também
reaplica a entrega depois de salvar e reabrir o prefixo em JSON.

Em outro arquivo, 0 e 1 recebem a versão 2 e cada um conta ao outro a
versão 1. Uma testemunha de maior credibilidade transmite a versão 2 a
ambos. O controle troca a intenção oculta sem alterar pistas. Observe
a suspeita nos dois sentidos e o custo de voltar à hipótese inicial.
O limite de quatro nós deve cortar uma pergunta com duas respostas.
No teto de 64 nós, 63 consultas simples cabem depois da raiz.

## Reprodução

Com Node 24 e dependências do lockfile, execute na raiz do repositório

```bash
npx vitest run --project engine --project scripts src/village/inference.test.ts src/village/claims.test.ts src/village/formation.test.ts src/index.test.ts scripts/eval/village-inference.test.ts scripts/eval/village-claims.test.ts scripts/eval/village-traits.test.ts --maxWorkers=1
node scripts/eval/village-inference.ts
```

Para repetir a medição depois de uma execução de aquecimento, use

```bash
node --input-type=module <<'JS'
import {strict as assert} from "node:assert";
import {observeVillageInference as observe} from "./scripts/eval/village-inference.ts";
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

O [contrato de inferência](<../../../docs/engineering/village-inference.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-men-01-village-inference.md>)
descrevem o perfil e os resultados.
