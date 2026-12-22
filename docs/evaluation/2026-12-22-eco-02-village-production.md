# ECO-02 — Fechamento físico de uma oficina em um dia

Em 22 de dezembro de 2026, a branch de produção partiu da revisão
`5811635` com LAR-06 e ECO-01 integradas. O [contrato](<../engineering/village-production.md>)
e o [ADR 0058](<../architecture/adr/0058-village-production.md>) descrevem
o formato 1 e as regras da produção. A abertura, o inventário, as rotinas
e o livro usam a versão 1 de seus documentos. Todos os números e personagens
do [caso](<../../eval/village/economy/production.json>) são sintéticos.

O perfil reúne duas famílias, uma oficina no lugar 3, conta produtiva 2,
máquinas 50 e 51, fonte 90 e chave TEM-02 com palavras 4 e 8. A agenda
abrange o dia zero. A operação da cadeia começa no segundo 28.800 e termina
no 36.000, ao acabar o turno de preparo do alimento. A liquidação da folha
fica fora da janela. O estoque começa vazio. A fonte permite colher 10 kg.
O caixa inicial de 130 permanece separado dos dois orçamentos familiares.

## Resultado do ensaio

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Três turnos de 30, 60 e 30 minutos | Transformar 10 kg até alimento | 7 kg de alimento, 1 kg de farelo, 2 kg de perdas e zero de grão e farinha em estoque. |
| Rendimento de 6 kg por lote de 10 | Registrar a quebra e impedir a moagem | 6 kg de grão, 4 kg de perda e zero de alimento. |
| Parada no segundo 32.400 | Liberar o grão e manter a meia hora | 10 kg livres, zero lote moído e 30 minutos acumulados. |
| Retomada no segundo 34.200 | Produzir um lote ao terminar o segundo turno | 8 kg de farinha, 1 kg de farelo e 1 kg de perda. |
| Parada com perda de 3 kg | Preservar apenas a parte aproveitável | 7 kg de grão livres e 3 kg perdidos. |
| Turnos 101 e 105 sobre os mesmos 10 kg | Um vencedor, uma recusa e um sorteio | O fato 101 completou a moagem. A entrada invertida repetiu o vencedor e o recibo. |
| Máquina com 1.500 pontos e duas horas de turno | Respeitar o limite de um lote | Uma moagem, 10 kg devolvidos, 500 pontos restantes e a próxima moagem recusada. |
| Nove quilos livres e onze reservados por terceiro | Preservar a reserva anterior | A moagem foi recusada e os nove quilos continuaram livres. |

Os seis primeiros casos partem do arquivo. Os dois últimos exercitam a
abertura de 20 kg dos testes do motor. O registro da jornada interrompida
manteve a previsão de 3.600 segundos, o serviço de 1.800 segundos e a
promessa original, com os saldos monetários intactos. Uma recusa por falta
de estoque manteve a promessa e deixou o diário de execução vazio.

## Vermelho e correções

O primeiro ensaio falhou em 18 testes pela falta da função pública e das
exportações. A suíte do avaliador também encontrou o módulo ausente.
O primeiro verde teve 60 casos. A revisão em seguida reproduziu duas falhas.
O fato 7 da criação de um morador podia identificar um turno e o grão podia
ser transformado no instante do vencimento. A correção compartilha a
leitura dos fatos de ECO-01 e exige validade no instante de fechamento.

A revisão do consumidor de folha elevou o conjunto focado a 64 testes.
O próximo controle falhou pela ausência de duas comparações no avaliador.
A primeira exige que o diário e os recibos emitidos até a interrupção
sejam idênticos ao trecho inicial da retomada. A segunda injeta em uma
cópia um crédito adicional de 1 kg de alimento, com a operação 1.000 no
livro e o mesmo quilo no lote. A auditoria contra a fonte precisa detectar
o excesso mesmo se livro e estoque físico ainda combinarem.

A nova execução passou nos 21 casos produtivos, nos 39 do inventário,
nos três da API e no ensaio. Os 64 testes usaram um processo de teste
por vez no Mac mini. O pico foi de 424 MiB, com pelo menos 7.122 MiB
recuperáveis. ESLint e Prettier passaram nos arquivos alterados de código
e no caso em JSON.

## Medição e divergência

O inventário de abertura com a fonte tem hash `223a4135af077ef8`. O
fechamento da cadeia completa contém dez operações no livro. Cada par
coincidiu no estado inteiro. O intervalo da primeira divergência foi
`null` e os seis balanços fecharam. A retomada preservou o prefixo de
diário e recibos. Na cópia alterada, os 8 kg de alimento coincidiram entre
livro e estoque. A soma de 8 kg de alimento, 1 kg de farelo e 2 kg de
perda excedeu os 10 kg da fonte e a auditoria detectou o excesso.

| Fechamento | Hash |
| --- | --- |
| Cadeia completa | `cf3c56fdb284c9e2` |
| Colheita ruim | `0703c648cf1ddd4c` |
| Parada | `541214960e990421` |
| Retomada | `ee544d5a17650774` |
| Disputa pelo grão | `6274b190fbe233a2` |
| Descarte na parada | `edeabd0d20d10391` |

O Mac mini com Node 24.22.3 executou as 20 amostras após aquecimento
com média de **7,84 ms** e p95 de **12,80 ms** por ensaio completo. As 20
repetições coincidiram com o aquecimento. O pico foi de 154 MiB, com
pelo menos 7.286 MiB recuperáveis.

## Reprodução

Com Node 24 e dependências do lockfile, execute a partir da raiz do projeto.

```bash
npx vitest run --project engine --project scripts src/village/production.test.ts src/village/economy.test.ts src/index.test.ts scripts/eval/village-production.test.ts --maxWorkers=1
node scripts/eval/village-production.ts
```

O ensaio lê o arquivo e as fundações, valida a abertura, compara seis pares
de planos com ordem invertida de turnos, pessoas e pedidos, verifica o
balanço e aplica o controle negativo. Para medir, execute uma vez para
aquecer, depois mais vinte vezes no mesmo processo. Cronometre cada chamada
de `observeVillageProduction` com `process.hrtime.bigint()` e compare o
retorno estruturalmente com o do aquecimento fora do intervalo medido.
O p95 é o décimo nono tempo em ordem crescente.

| Artefato | SHA-256 |
| --- | --- |
| Executor da fila | `8a883d216de44f360e23fb638e2a51413bace448cb7e675ab93b7e4763067d15` |
| [Ensaio](<../../scripts/eval/village-production.ts>) | `a0b7892922819a54591b99bd73a1f65d41781e7d2460c0599ce915c762dbf26e` |
| [Oficina](<../../eval/village/economy/production.json>) | `a2ced638c0d531adc9e132592a1bb8e8e3333c43e624a9c8ce7b0d123f856149` |

## Limites e reversão

A medição cobre um dia e uma fonte. As ofertas de trabalho conservam os
termos previstos. A cobrança de salário e os vínculos de emprego aguardam
ECO-03. Suspender a receita se houver produção sem material, agenda ou
capacidade. Preservar a abertura, a chave e o último diário válido, comparar
a primeira operação divergente e repetir o caso em que houve falha.
Se necessário, reverter o PR sem alterar as fontes históricas.
