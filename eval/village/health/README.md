# Dois cuidadores e dois dependentes

> [VID-03](<../../../docs/engineering/village-health.md>) ·
> [Entrada de cuidado](<care.json>) · [Relatório](<../../../docs/evaluation/2026-12-22-vid-03-village-health.md>)

A partir da raiz do projeto com Node 24 e as dependências do lockfile,
execute os comandos em sequência.

```bash
node scripts/eval/village-health.ts
npx vitest run --project engine --project scripts src/village/health.test.ts src/village/needs.test.ts packages/engine/src/index.test.ts scripts/eval/village-health.test.ts scripts/eval/village-needs.test.ts --maxWorkers=1
```

A fundação, o instante inicial de 28.800 e os estoques vêm do
[perfil doméstico](<../needs/README.md>). O ensaio abre duas continuações
privadas com déficits inicialmente zerados para isolar o tempo de cuidado.
Os moradores 0 e 1 precisam de 80 minutos cada. Os moradores 3 e 4 dispõem
de um bloco de 80 minutos. A praça 4 admite os quatro participantes.

| Pedido | Ajudante | Dependente | Fato |
| --- | ---: | ---: | ---: |
| Primeiro | 3 | 0 | 100 |
| Segundo | 3 | 1 | 103 |
| Terceiro | 4 | 0 | 106 |

Os vínculos em `links` representam os três pedidos consentidos. Os pedidos
simultâneos usam o ID de fato como desempate. A primeira reserva compromete
3 e 0 no mesmo intervalo. A segunda perde o único ajudante disponível para
1 e a terceira encontra o dependente ocupado. Conferir 80 minutos recebidos,
a igualdade do hash com a lista invertida e `divergence` nula.

Na alternativa, retirar apenas o primeiro pedido permite a dupla 3 com 1 e
a dupla 4 com 0. A enumeração independente percorre os vínculos isolados e
todos os pares que não compartilham participantes. Para dois ajudantes,
dois dependentes e um único bloco indivisível, esses casos e a atribuição
vazia esgotam as possibilidades. O teto esperado é 160 minutos. A regra
de decisão local não usa esse teto.

O controle parcial encurta a primeira reserva para 50 minutos. O primeiro
dependente deve ter 30 minutos em aberto. O script mede 20 execuções após
uma primeira observação. Os tempos ficam fora da história simulada.
