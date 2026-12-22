# MEN-05 — Uma oferta para trair o amigo

Com Node 24 e as dependências instaladas, execute o
[ensaio](<../../../scripts/eval/village-principles.ts>) na raiz
do projeto.

```bash
node scripts/eval/village-principles.ts
```

No [cenário](<../../../scripts/eval/village-principles-fixtures.ts>),
o morador 0 pode preservar a palavra dada ao amigo 1 ou aceitar uma
oferta para traí-lo. Também pode esperar. Os dois trabalhos ocupam o
mesmo tempo e custam a mesma quantia. A ameaça diz respeito ao
dependente 2. As hipóteses e a ordem das contas estão na
[especificação](<../../../docs/engineering/village-principles.md>).

| Controle | Esperado |
| --- | --- |
| Preservar por 100 ou violar por 125, convicção 80 | Diferença −55 antes do sorteio. |
| Aviso pessoal de perda ponderada 90 | Mantida a convicção 80, diferença +35. |
| Mesmo aviso, convicção 130 | Diferença −15. |
| Aviso ainda não entregue | Mesmo painel que na ausência de ameaça. |
| Urgência física | Peso zero na oferta recusada. |
| Violação executada e percebida | Uma reação de culpa de 8.000 e convicção posterior de 88. |
| Recusa da reparação | Resposta pendente em 86.429 e registrada como recusada em 86.430, sem apagar o histórico. |
| Reabertura em JSON | Os dois resultados completos têm o mesmo hash. |

A curva cruza recompensas adicionais de 1 e 25 pontos, presença
ou ausência de ameaça e convicções de 0, 25, 80 e 130. Dividir
`weight` por `mass` para obter a probabilidade de propor a violação.
O ensaio registra o recibo, os hashes, os primeiros intervalos
divergentes e os tempos de 20 repetições. Os eventos de execução e
de resposta vêm do arquivo sintético. O sorteio não os produz.

Consulte o [relatório](<../../../docs/evaluation/2026-12-22-men-05-village-principles.md>).
