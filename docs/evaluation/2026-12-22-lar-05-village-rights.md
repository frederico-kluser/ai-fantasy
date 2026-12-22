# Direitos independentes em duas famílias

**LAR-05 · 2026-12-22.** Retomada da proposta do
[PR #112](<https://github.com/frederico-kluser/ai-fantasy/pull/112>) sobre a
base `6d092ac`. O perfil doméstico usa a fundação sintética de oito moradores
de [LAR-01](<../../eval/village/foundation/two-families.json>) e a
[abertura de custos](<../../eval/village/housing/domestic.json>).
O registro e a abertura usam a versão 1 descrita no
[ADR 0048](<../architecture/adr/0048-village-housing-rights.md>).
A sequência é dirigida e não consome sorteios, inferência ou rede.

## Evidência dos critérios

| Entrada e resultado esperado | Resultado observado |
| --- | --- |
| Transmitir a casa 0 ocupada ao morador 4, preservando as pessoas e o uso | No segundo 1.000, o título 0 termina e o 12 começa. Permanecem os ocupantes 0, 1, 2 e 3 e o uso 11. |
| Tentar encerrar o uso sem causa contratual na venda | O motor devolve `RIGHT_NOT_ENDABLE` e identifica o direito 11. O estado anterior continua utilizável. |
| Recusar expulsão solicitada sem título | O pedido de 5 devolve `EVICTION_NOT_AUTHORIZED`. O morador 1 conserva sua ocupação. |
| Encerrar só a ocupação após pedido autorizado | No segundo 2.000 termina o direito 4. O morador 1 continua registrado, sem moradia e com as alternativas de casa e seus custos. |
| Mudar de casa com dependente | No segundo 2.500, 5 e 6 deixam os direitos 8 e 9 e recebem 14 e 15. A casa 0 passa a cinco ocupantes e o conjunto ainda tem oito pessoas. |
| Preservar a data de efeito quando uma notícia chega depois | As duas notícias permanecem distintas das cinco transições. A venda continua valendo a partir de 1.000. |

## Teste inicial e retomada

Seis testes adicionais falharam antes da correção da origem, validade e
consulta por período. As regressões cobrem a perda da ocupação inicial,
a troca de proprietário sem fato, título com expiração, concessão sem
origem, prazo sem cláusula e revenda no mesmo instante.

A revisão independente encontrou uma venda retroativa que invalidava o
convite de uma mudança e uma venda importada ao próprio titular. Esses
casos e uma expulsão com autor incorreto falharam antes de registrar e
revalidar `actor`. O arquivo passa a conferir cada poder no instante do
fato e preserva a revisão anterior diante de recusa.

## Reprodução

```bash
npx vitest run --project engine src/village/housing.test.ts src/index.test.ts --maxWorkers=1
npx vitest run --project scripts scripts/eval/village-housing.test.ts --maxWorkers=1
node scripts/eval/village-housing.ts
```

O ensaio termina após a mudança do segundo 2.500. A leitura por JSON
reconstitui todos os 16 direitos, as cinco transições e as duas notícias.
Os identificadores de direitos seguintes começam em 16.

Na abertura o hash é `6ce24148fe9bb29c`. No fim é `648166e5225ab56d`.
No Mac mini, com Node 24.22.3, uma observação de aquecimento e mais
20 execuções completas de `observeVillageHousing` produziram dados iguais.
A média foi de 4,29 ms e o p95 foi de 8,61 ms, com a leitura dos dois
arquivos incluída. O cronômetro ficou fora do motor. A comparação usou
igualdade estrutural das observações e o p95 foi o 19.º tempo em ordem
crescente. Não houve divergência no intervalo de 0 a 2.500 segundos.

No teste do ensaio faltavam as assinaturas inicial e final. O teste falhou
antes da inclusão de `hashes` e a bateria passou nos dez casos do ensaio.
O registro de direitos passou em 31 casos e o ponto de entrada do motor
em três.

## Limites e reversão

A capacidade e o custo declarado de uma casa não provam que seu ocupante
possa pagar por ela. O ensaio não modela mercado nem sucessão. A primeira
divergência de uma importação é informada pelo direito ou fato rejeitado.
Conserve a fundação e a última revisão válida. Em caso de regressão, reverta
o PR e use os [casos de referência](<../engineering/village-rights.md>)
para refazer o controle antes de aceitar novos direitos.
