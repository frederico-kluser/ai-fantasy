# LAR-07 · O primeiro mês

O [protocolo](<../../../docs/engineering/village-first-month.md>) define as
entradas, a ordem sorteada e os controles. A [referência](<reference.json>)
guarda o resultado determinístico dos quatro grupos de 24 variantes e as 16
sementes da série separada. O [relatório](<../../../docs/evaluation/2026-12-22-lar-07-first-month.md>)
lê os saldos, os fatos de moradia e a percepção da testemunha.

Na raiz com Node 24 e as dependências do lockfile, rode o ensaio sem chave.

```bash
node scripts/eval/village-month-report.ts
```

O processo só publica uma linha JSON após os controles. Cada índice em
`order` designa uma variante da enumeração de `monthVariants()`, começando
em zero. `groups` separa atraso e entrega da correção. `evidence` contém
movimentos em unidade de conta e tempos em segundos. `spontaneous.runs`
guarda todas as tentativas de ajuda, inclusive as que não chegaram a gerar
um pedido. `cost` é medido de novo a cada execução e fica fora da referência.

Para inspecionar um corte ou o histórico inteiro, importe `runMonth` de
`scripts/eval/village-first-month.ts`. O campo `snapshot` contém o texto
canônico do corte e `proof.plans` as rotinas diárias. Todos os dados são
sintéticos. O formato 1 se destina a este ensaio.
