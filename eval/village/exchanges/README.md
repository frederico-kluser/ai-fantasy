# DIL-01 — Pedido, assinatura e silêncio na praça

O [pedido v1](<request.json>) declara um empréstimo de 100 unidades da
moeda 0 por dez dias. A pessoa 0 cogitou permanecer em silêncio e
omitiu outra dívida de 60. O ato do motor foi `REQUEST` com objeto
`MONEY`. A pessoa 4 é o alvo e a 5 está presente a duas células de
distância. A pessoa 2 ficou fora do encontro.

## Como repetir

Com Node 24 e as dependências instaladas, execute na raiz da revisão.

```bash
node scripts/eval/village-exchanges.ts
npx vitest run --project engine --project scripts src/village/exchanges.test.ts src/village/exchange-archive.test.ts scripts/eval/village-exchanges.test.ts --maxWorkers=1
```

O [ensaio](<../../../scripts/eval/village-exchanges.ts>) e os
[controles](<../../../scripts/eval/village-exchange-cases.ts>) usam
a [fundação](<../foundation/two-families.json>) e a
[abertura de contas](<../ledgers/domestic.json>). As sementes de
elenco e de cena são 11 e 23. O encontro 19 começa no segundo 86.400
e usa a praça 4. A grade local vem de `social_interior`, com os
personagens locais 0, 1 e 2 nas células de coordenadas (3, 1), (4, 1)
e (5, 1). O sussurro foi fixado como entrada da pessoa 0. A mesma
chave de controle `HEAR_FRAGMENT` para o personagem 2 recebe resultado
1 ou 0. A decisão de conversa registra o sorteio. O conversor usa
somente o resultado já emitido.

## O que comparar

| Mudança controlada | Previsão |
| --- | --- |
| Ler o pedido pelas duas partes | A pessoa que pediu e a destinatária entendem 100 por dez dias |
| Mudar apenas a quantia para 900 | A ficha do ouvinte parcial é idêntica |
| Trocar o resultado de percepção de 1 para 0 | O terceiro passa de fragmento a visão sem escuta. Em ambos ele vê o gesto e desconhece o acordo |
| Retirar o leitor do encontro | O leitor 2 fica sem ficha |
| Interromper o pedido de dez segundos no segundo 86.407 | Um tick completo, um cancelado, dois segundos de resto e mesma emissão |
| Trocar o pedido por oferta de promessa ou relato de pagamento | Cada ato conserva o próprio sentido e o livro continua com o mesmo hash |
| Fazer uma cobrança de 100 após sete segundos de uma conversa de quinze | O autor escolhe ficar em silêncio. O ouvinte não vê a cobrança |
| Lançar a ordem 22 no segundo 86.420 | A conta 1 transfere 100 à conta 0, a obrigação 0 vence no segundo 950.400 |
| Reabrir o arquivo e o documento | O registro integral reaparece com os mesmos identificadores e hash |

`fragmentMask` e `witnessMask` comparam as colunas da cópia interna v1
em `before` com as colunas autorizadas do fato e da notícia em `fields`
e `claims`. O recibo de origem é preservado, inclusive numa reabertura.
`divergence` indica o primeiro controle com diferença, ou `null`.
Confira os hashes na [medição](<../../../docs/evaluation/2026-12-22-dil-01-village-exchanges.md>).
O [contrato](<../../../docs/engineering/village-exchanges.md>) delimita
o que o motor pode afirmar quando não existe um lançamento financeiro.
