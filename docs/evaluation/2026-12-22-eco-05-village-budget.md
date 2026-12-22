# ECO-05 — Quem recebe a compra e quem renuncia à saída

Em 22 de dezembro de 2026 o ensaio partiu de `079f61f`, com ECO-03,
ECO-04 e PSI-07 integradas. O perfil 1 do
[contrato](<../engineering/village-budget.md>) e o
[ADR 0071](<../architecture/adr/0071-village-budget.md>) definem
a política local de gasto. O orçamento, a fundação, o livro, a folha,
o mercado e o lazer usam os esquemas v1. A oficina usa a chave
`low=4, high=8` e o leilão `low=101, high=202`. Os controles de
orçamento não usam sorteio, modelo ou operador humano.

## Conciliação e escolha

O [caso](<../../eval/village/economy/budget.md>) inicia cada comparação
no segundo 0, usa dois domicílios sintéticos e para ao concluir uma
cesta sobre a abertura indicada. A última coluna cobre o resultado
inteiro, incluindo livro, preferências, custos de oportunidade,
recusas e agenda. O início é o hash do livro de entrada depois de
liquidados os movimentos anteriores à comparação.

| Controle | Corte em s | Consumo | Pontos | Beneficiários | Livro inicial | Resultado final |
| --- | ---: | ---: | ---: | --- | --- | --- |
| `marginal` | 37.800 | 4 | 8 | 2, 2 | `8a6ab10d94215777` | `7c88eb4551945232` |
| `basket` | 37.800 | 4 | 6 | 1, 2 | `8a6ab10d94215777` | `c8824255027b8a47` |
| `shared` | 37.800 | 4 | 8 | 1 | `8a6ab10d94215777` | `b4f7a16d1d66495a` |
| `restricted` | 37.800 | 4 | 6 | 0 | `8a6ab10d94215777` | `9029cab554d296cf` |
| `dependent` | 37.800 | 3 | 6 | 2 | `1a99ac7fa86beabb` | `6968402f904705f8` |
| `partial` | 37.800 | 0 | 0 | Ninguém | `80ad033f8938fbdc` | `93f72dac9eeafce0` |
| `wage` | 86.400 | 0 | 0 | Ninguém | `1adb24016ba0bca6` | `5bc3bc6b6de37c7f` |
| `trade` | 37.800 | 0 | 0 | Ninguém | `b371c00054941c72` | `58d0fa39d77bd220` |

Com as duas porções de importância 12 e meia satisfação 1, a previsão
de seis e dois pontos coincidiu com o ganho sucessivo. O caixa de
quatro no controle indivisível comprou os pedidos 11 e 12. Os dois
atingiram seis pontos contra os cinco previstos para o pedido 10.
A mudança de autoridade alterou o destinatário mesmo mantendo o livro
inicial. Com a verba comum a pessoa 1 obteve oito pontos. Com o teto
dela fixado em zero, a pessoa 0 obteve seis.

A refeição para a pessoa 2 e o ingresso para a pessoa 0 custavam três
cada. A previsão era preservar o alimento. A cesta levou só o evento
10 e a alternativa registrada foi o evento 20 de custo três. As
operações de preço, entrega e baixa liquidaram uma porção. A agenda
deixou livre o intervalo de 37.800 a 41.400 segundos.

Os três casos financeiros têm previsões distintas e nenhuma compra
final. Os sete já recebidos por empréstimo passaram a quatro com a
amortização de três. A dívida restante foi de quatro e a poupança
ficou em zero. O turno encerrado no segundo 32.417 teve 1.817 segundos
e gerou 60 de salário. Só 10 chegaram ao caixa, que passou de cinco a
15, com 50 em atraso. No leilão do segundo 36.000, um quilo de grão
mudou de titular por nove. O comprador preservou as 11 moedas restantes.
Reconciliar o par de comprovantes não exigiu novo débito.

## Testes de fronteira

Nos [testes do motor](<../../packages/engine/src/village/budget.test.ts>),
elevar o pagamento de 10 para 120 aumentou o saldo de 15 para 125.
A casa indicada continuou indisponível e ninguém recebeu benefício
de moradia. Um saldo de 20 com sete reservados e custo de seis deixou
sete livres, recusando a compra de oito. Na casa de custo 25 com apenas
20 no caixa, o saldo em falta foi de cinco. Os quatro ocupantes receberam
cinco cada em benefício atribuído.

O fornecedor com quatro porções e três reservadas entregou uma só vez.
A oferta de duas porções foi recusada. A refeição compartilhada de
três porções foi paga uma vez por cinco. A pessoa 0 recebeu uma porção
com custo dois e a pessoa 2 recebeu duas com custo três. O bem comum
de uma unidade permaneceu no lar com parcelas de custo três e dois.
Dois ingressos válidos de preço três sobre o mesmo saldo de três
levaram a uma única transferência e uma estadia de uma hora.

Na revisão com uma fornecedora da própria família, a conta pessoal 3
da moradora 1 entregou sua única porção e recebeu três moedas. A pessoa
2 consumiu a porção. O caixa do lar caiu de quatro para um e a soma
dos dois titulares continuou em quatro. O repasse gerou zero de renda
salarial. No instante seguinte o livro reaberto manteve uma moeda na
conta doméstica e zero de novas vendas e salários atribuídos ao lar.

## Repetição e custo

A implementação mínima teve 14 falhas em 26 testes. Na revisão,
omitir uma moradia com despesa, descartar a amortização anterior e
atravessar um repasse de mercado pendente foram três falhas reproduzidas.
A quarta falha veio de uma expectativa incorreta sobre ocupação. A
agenda inicial mostra três presenças, enquanto os direitos ativos
de LAR-05 abrangem quatro ocupantes. A conferência passou a atribuir
o custo pelos direitos.

Após essa correção, os 165 testes focados passaram em 9,77 segundos
com um worker e pico amostrado de 433 MiB. Duas execuções de
`node scripts/eval/village-budget.ts` com Node 24 no Mac mini levaram
1,1 segundo cada, com picos de 143 e 138 MiB. Média e p95 pelo posto
superior foram de 1,1 segundo. A medida inclui abertura do processo.
As duas saídas coincidiram, os oito livros fecharam e não houve primeira
divergência. Cada caso reabriu o livro a partir de JSON validado e
inverteu as autorizações, ofertas e porções.

Ao incluir a compra de estoque pessoal e separar a montagem do livro
da montagem do lote no ensaio, repetimos as oito suítes no Mac mini.
Os 166 testes passaram em 12,33 segundos com pico de 443 MiB.
As duas execuções após a refatoração repetiram integralmente os oito
resultados em 1,2 e 1,1 segundos, com picos de 123 e 141 MiB. Nessa
rodada a média foi de 1,15 segundo e o p95 foi de 1,2 segundo.

## Limites e reversão

Os pesos, os tetos e a prioridade alimentar são hipóteses sintéticas.
Os controles exercitam um período e no máximo três propostas por vez.
A medição não prevê custo de uma vila por um ano ou da abertura máxima
de doze propostas. O ensaio reabre só o livro e mantém as outras provas
de origem validadas. Para investigar divergência, retenha o primeiro
corte afetado e os documentos do coordenador. Para reverter, retire a
adoção conjunta do livro e da agenda por PR, volte à revisão anterior
à despesa e reaplique os eventos confirmados.
