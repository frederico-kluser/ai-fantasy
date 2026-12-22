# MEN-02 — Uma hora disputada

Na raiz do projeto, execute com Node 24 e as dependências instaladas.

```bash
node scripts/eval/village-goals.ts
```

O [ensaio](<../../../scripts/eval/village-goals.ts>) gera uma casa,
uma oferta de compra, uma sessão de estudo e uma caminhada. Usa os
recibos e os estados sintéticos dos ensaios de [moradia](<../material-goals/README.md>),
[necessidades](<../needs/README.md>) e [reflexão](<../reflections/README.md>).
A mesma pessoa tem 20 unidades livres e uma janela de 3.600 segundos.
O compromisso de estudo vem do diário de entrada.

| Corte | Controle |
| --- | --- |
| 86.400 | Quatro alternativas. Mesmo a espera recebe peso. |
| 90.000 | Uma hora reservada. Nenhum adiamento do estudo. |
| 86.400 com sede em 8.000 | Cinco alternativas. A caminhada fica recusada por urgência e a espera continua visível. |

A saída JSON inclui as opções, os pesos, os custos, as assinaturas e a
primeira divergência entre a leitura direta e a reconstruída. O valor
esperado de `divergence` é nulo. O comando mede 20 repetições locais.
Só o script lê o relógio da máquina.

Consulte a [especificação](<../../../docs/engineering/village-goals.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-men-02-village-goals.md>)
para as demais verificações, incluindo viuvez após notícia pessoal.
