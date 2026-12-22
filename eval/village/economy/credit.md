# ECO-06 — Reproduzir um empréstimo em duas prestações

Usar a raiz do repositório, Node 24 e as dependências fixadas. O
[estado original](<credit.json>) tem 100 unidades de moeda do lar 0,
20 do lar 1 e 10 unidades de bens do lar 1. Os
[casos](<../../../scripts/eval/village-credit-cases.ts>) montam um
encontro de DIL-01 e a tarefa 20 do painel de MEN-04. A emissão da
oferta de 30 acontece no início do dia absoluto 1, com dez dias de
prazo e dois bens em garantia. São dados sintéticos. Não há modelo,
servidor, chave ou rede durante o ensaio.

```bash
npx vitest run --project engine --project scripts src/village/credit.test.ts src/index.test.ts scripts/eval/village-credit.test.ts src/village/ledger.test.ts src/village/exchanges.test.ts src/village/risk.test.ts src/village/market.test.ts src/village/budget.test.ts --maxWorkers=1
node scripts/eval/village-credit.ts
```

O [programa](<../../../scripts/eval/village-credit.ts>) aquece uma
vez, mede vinte execuções e imprime JSON. Comparar o objeto `control`
inteiro entre execuções. `meanMs` e `p95Ms` ficam fora da igualdade.

1. Ler `limits` em ordem de caixa disponível, teto fixo, variável sem
   notícia, pagamento observado, atraso, perda do credor, perda do
   devedor, rumor de pagamento, informação exclusiva do devedor e
   informação posterior ao corte. `copies` indica as sete últimas
   leituras na perspectiva do credor.
2. Conferir `proof` e o diário da variante de perdão. O encargo de 3
   e o pagamento de 13 deixam saldo de 20. Cobrar em atraso e estimar
   recuperação de 8 mantêm esse saldo. O acordo de perdão reduz
   direito e dívida a 15.
3. Ler `versions`, `misses` e `guarantee` na alternativa de prorrogação
   sem perdão. Mover a primeira parcela do dia 6 ao dia 14 conserva
   a segunda no dia 11. Quitar cada uma no novo vencimento deixa
   `settled` sem dívida e sem perda de caixa.
4. Verificar `final === restored`. Cada execução refaz os quatro ramos
   a partir dos mesmos dados, reordena as ações, valida o livro após
   passagem por JSON e repete a prova do empréstimo. Qualquer
   divergência em uma asserção interrompe o programa.

Consulte o [contrato](<../../../docs/engineering/village-credit.md>)
e a [medição](<../../../docs/evaluation/2026-12-22-eco-06-village-credit.md>).
