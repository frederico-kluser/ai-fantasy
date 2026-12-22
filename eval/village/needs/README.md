# Uma refeição e o despertar por sede

> VID-02 · [Entrada](<day.json>) · [Regras](<../../../docs/engineering/village-needs.md>) ·
> [Evidência](<../../../docs/evaluation/2026-12-22-vid-02-village-needs.md>)

Na raiz do projeto, com Node 24 e as dependências instaladas, rode os
comandos em sequência.

```bash
node scripts/eval/village-needs.ts
npx vitest run --project engine --project scripts src/village/needs.test.ts packages/engine/src/index.test.ts scripts/eval/village-needs.test.ts --maxWorkers=1
```

O script lê a [fundação](<../foundation/two-families.json>) e o
[livro doméstico](<../ledgers/domestic.json>). Na casa 0 ele acrescenta uma
oferta de refeição conhecida pelo morador 0. Conserva a moeda e estabelece
uma porção de alimento e duas unidades de água na conta 0. Os fundadores
sem data começam no passo adulto 8 do perfil de VID-01. Os demais conservam a
data registrada. O programa passa essas entradas pelos validadores públicos.

A refeição ocupa o intervalo de 28.800 a 28.830. O sono poderia ir até
32.400. Com sede inicial 7.494 e taxa de 360 pontos por hora, a urgência
deve ocorrer em 28.860. Confira o instante, a única saída de alimento, a
fome em 1.804, a água intacta e a igualdade de `continuous` e `split`.
O controle avança um segundo por vez. A chave `divergence` identifica a
primeira atividade que divergiu ou vale `null` quando ambas coincidem.
O comando também mede 20 repetições após a primeira observação. O tempo
externo fica fora do estado e dos hashes.

Para verificar a hipótese de taxa, em uma cópia da entrada altere a sede
inicial para 7.493. Um ponto a menos adia a interrupção em dez segundos.
A comparação usa sempre o mesmo perfil sintético, sem sorteio nem chamada
de modelo.
