# ECO-05 · Orçamento, consumo e cuidado compartilhado

## Lista de testes registrada antes da implementação

1. Abrir uma conta do lar com 20 unidades de moeda, reservar sete,
   pagar primeiro uma despesa de casa de seis e preservar a reserva.
   Uma despesa acima do restante não pode usar dinheiro comprometido.
2. Confirmar uma jornada de ECO-03 com pagamento parcial. Separar
   trabalho, salário devido, renda recebida e atraso. Variar o caixa
   do empregador sem oferecer outra casa. Mais renda não cria ocupação.
   Rejeitar um comprovante incompatível ou repetido.
3. Capturar empréstimo de sete já desembolsado e amortização parcial
   de três em LAR-04. Sem novo consumo nem nova renda, a dívida cai
   para quatro. Um saldo pequeno pode pagar só parte do pedido.
4. Conferir operação de grão e pagamento liquidados em ECO-04.
   O custo de estoque comprado permanece separado de consumo e renda.
   Não lançar a transferência duas vezes.
5. Com uma refeição e um ingresso de PSI-07 disputando o mesmo dinheiro,
   alimentar o dependente e registrar o lazer preterido do responsável.
   Verificar pelo outro ramo que um ingresso escolhido ocupa o tempo e
   liquida a despesa uma vez. Dois ingressos com verba para um só não
   dão duas cópias do caixa aos moradores.
6. Uma refeição dividida tem um preço, duas porções identificadas e
   uma baixa física pela quantidade inteira. Preservar a reserva do
   fornecedor. A ausência de alimento livre ou de acesso ao caixa
   recusa o pedido e conserva o livro. Um bem partilhado passa uma vez
   para a conta e seus beneficiários recebem frações explícitas do custo.
7. Mostrar divergência entre os gastos preferidos de dois moradores.
   Comparar caixa comum com tetos pessoais para a mesma abertura.
   Demonstrar o controle de R10 com 4 moedas, custo 3 por valor 5
   contra dois custos de 2 por valor 3 cada. Verificar ganhos marginais
   de 6 e 2 para duas unidades do mesmo benefício.
8. Rejeitar morador alheio, operação já usada, documento inválido,
   versão distinta e atribuição duplicada. Inverter propostas e porções
   e retomar da abertura serializada. Conferir hashes, origem e destino
   por recurso, caixa e titular. Toda falha estrutural descarta o rascunho.
9. Na revisão, retirar só a conta de serviço de uma moradia ocupada e
   com custo conhecido. Não liberar todo o salário para lazer nessa
   abertura. Verificar também a falta de saldo para pagar a moradia inteira.
10. Reabrir a conta depois de uma amortização parcial no mesmo período.
    Contar o principal pago uma vez e manter o caixa já atualizado.
    Rejeitar uma proposta de lazer sobre livro antigo e um fechamento
    de mercado com repasse ainda pendente vencido até o corte.
11. Um fornecedor tem conta pessoal e pertence ao próprio lar.
    Confirmar a saída do caixa comum e do estoque pessoal, o crédito
    na conta da pessoa, o destinatário da refeição e a falta de
    renda nova por esse repasse, inclusive ao reabrir o livro.

## Hipóteses do perfil 1

Uma abertura recebe o livro já atualizado com a folha, o crédito e o
mercado daquele período. O caixa livre desconta todas as reservas
existentes. Os comprovantes de salário e de estoque servem à conciliação
e não ampliam o caixa. Na base monetária do ensaio, a poupança é o
salário recebido menos o consumo final. A amortização do principal e
a compra de insumo alteram o caixa em rubricas próprias.

O fornecedor de alimento transfere uma unidade por porção. O lar dá
baixa por consumo no mesmo instante segundo a convenção de VID-02.
Um bem de uso comum permanece em estoque. As frações de custo seguem
as unidades por pessoa, com maiores restos e desempate pelo menor ID.
A despesa da casa atende os ocupantes do lar uma vez e precede as
amortizações solicitadas e a cesta. Se faltar caixa, o pagamento parcial
preserva o saldo não atendido. O perfil não cria contrato ou direito.

O controle de [R10](<../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>)
admite até doze propostas, contando os passeios. Compara todas as
cestas viáveis. Prioriza pontos de alimentação, depois a soma de pontos,
o menor custo e a sequência canônica de fatos. Para cada pessoa e
recurso, o ganho de `x` unidades é a parte inteira de
`importance × x / (halfSat + x)`. O ganho adicional é a diferença
para a quantidade anterior. Interesses, escala de saciedade e limites
de gasto são hipóteses sintéticas. O lazer usa os pontos de benefício
pessoal antes de descontar o ingresso, que já disputa o mesmo orçamento.

## Abertura e autoridade

O [ADR 0071](<../architecture/adr/0071-village-budget.md>) define o
perfil. O motor expõe `runVillageBudget(context, request)` em
[`@ai-fantasy/engine`](<../../packages/engine/src/village/budget.ts>).
O resultado contém `ok` e `value` ou `error.code`. O pedido externo usa
[esquema estrito](<../../packages/engine/src/village/budget-schema.ts>)
na versão 1. O contexto reúne revisões internas já validadas.

O coordenador conserva a fundação atual, um único livro, a agenda e as
provas de origem. O motor verifica novamente a fundação, o calendário,
o livro e, quando presentes, a agenda e os direitos de moradia. As
autorizações, direitos de contratar o serviço, ofertas acessíveis e
dados de cada trabalho, mercado ou preferência vêm da revisão confirmada
pelo coordenador. O orçamento usa apenas as propostas que poderiam ser
conhecidas pelos participantes. Não calcula motivos de terceiros a
partir de fatos privados e não publica o relatório doméstico como
conhecimento dos moradores.

Conforme LAR-04, uma conta `RESIDENT` guarda patrimônio pessoal.
Uma conta `HOUSEHOLD` guarda o patrimônio do lar. Uma segunda conta
do mesmo lar está impedida de figurar como fornecedora. Uma pessoa
da casa pode ter estoque próprio e receber por uma entrega. O repasse
interno preserva a soma de moeda das duas contas e fica fora de
`income`. Somente um comprovante da folha conciliado com um crédito
na conta do lar comprova renda salarial. A poupança aqui acompanha o
caixa comum. Uma consolidação patrimonial de pessoas e lar precisa
eliminar repasses entre os titulares agregados.

O período de conciliação vai de `from` a `at`, inclusive, em segundos.
O próximo período de conciliação começa após esse corte. Use um único
fechamento por período e por conta do lar. Aberturas sobrepostas contam
os mesmos recebimentos em relatórios diferentes. A data do livro não
pode ultrapassar `at`. O contexto aceita uma folha com várias jornadas,
uma rodada de mercado e vários rascunhos de lazer. O coordenador entrega
todos os comprovantes aplicáveis. A conferência local de recibos não
detecta a ausência de uma jornada omitida pela origem.

| Entrada | Condição | Efeito |
| --- | --- | --- |
| `household`, `account`, `currency` | Conta do lar na fundação, moeda declarada | Define um caixa para todos os proponentes |
| `authorizations` | Até 300 moradores distintos do lar com um teto cada | O conjunto escolhido respeita o teto acumulado por proponente mesmo quando outros se beneficiam |
| `housing` | Serviço autorizado com casa, conta credora e chave, ou `null` sem serviço | Projeta o custo da ocupação registrada em [LAR-05](<village-rights.md>) |
| `payments` | Uma cobrança por obrigação do lar, com chave e valor pedidos | Amortiza em ordem de obrigação pelo menor de pedido, dívida e caixa livre |
| `offers` | Preços e quantidades inteiros positivos, evento e operação únicos | Abre a comparação de refeições e bens de uso comum |
| `leisure` no contexto | Escolhas de [PSI-07](<village-leisure.md>) sobre a mesma agenda e o mesmo caixa | Reconstitui as estadias viáveis e, quando houver, a transferência pelo ingresso |

Ao fornecer direitos com uma ocupação onerosa, é obrigatório indicar
o serviço dessa casa. Outra casa cobrada ou a omissão do serviço dá
`INVALID_HOUSING`. Sem registro fornecido, só se admite pedido sem
serviço. O coordenador só usa essa abertura quando não há cobrança a
projetar. O credor do serviço é um dado do contrato. O motor não
deduz uma relação de aluguel a partir da titularidade. Uma casa
indicada sem ocupante do lar dá `UNAVAILABLE`. Salário maior não
cria uma vaga. A parte não paga em `SHORTFALL` é o déficit observado
na abertura. Cobrança posterior exige um contrato próprio.

## Caixa e conciliação

A [folha](<village-payroll.md>) distingue `earned`, `income` e
`arrears`. O motor confere os minutos, a proporção paga e o movimento
entre empregador e conta do lar. Duas provas da mesma jornada ou uma
operação de preço usada como salário invalidam a conciliação. As
transferências de grão e moeda do [mercado](<village-market.md>) precisam
concordar com lote, preço, contas e instante da negociação. O perfil
separa a aquisição e venda de estoque da renda salarial. Uma pendência
de mercado que vença até o fim do maior intervalo de lazer proposto
exige liquidação pelo coordenador antes de abrir o orçamento.

| Campo em `cash` | Unidade e regra |
| --- | --- |
| `opening` | Moeda já presente após os recebimentos e pagamentos anteriores |
| `reserved` | Parte indisponível segundo [LAR-04](<village-ledgers.md>) |
| `credit` | Total recebido em `LOAN` na moeda e no período |
| `priorPrincipal` | Principal amortizado no período antes desta decisão, descontada a parcela dos encargos |
| `priorCharges` | Encargos quitados no período em [ECO-06](<village-credit.md>), presente apenas se positivo e já refletido no caixa de abertura |
| `principal` | `priorPrincipal` mais cobranças efetivamente pagas nesta decisão |
| `stockPurchases`, `stockSales` | Fluxos comerciais da rodada comprovados em moeda |
| `available` | `opening` menos reserva, serviço pago e novos pagamentos de principal |
| `consumption` | Serviço pago, compra final de bens e lazer escolhido |
| `savings` | `income` menos `consumption`, inclusive quando negativo |
| `closing` | `opening − (principal − priorPrincipal) − consumption`, sempre pelo menos `reserved` |

## Cesta, entrega e benefício

Uma proposta de refeição identifica o alimento por `food`. No piloto
com moeda 0 e alimento 4, o fornecedor deve ter o recurso 4 disponível
como `GOODS` no livro. A entrega movimenta a soma de `units` e a
baixa usa `LOSS` nessa quantidade na conta compradora. Em `SHARED`
a quantidade adquirida vem de `quantity` e os pesos de uso vêm das
porções individuais. O recurso é outro, distinto do alimento. O grão
com lote controlado pela rodada de mercado fica reservado ao contrato
de estoque. O perfil de compra direta atende itens controlados em
unidades no livro. Deslocamento, cozinha, reavaliação e conversão
de lotes ficam a cargo dos sistemas de origem.

Cada beneficiário só aparece uma vez por proposta. Importância,
meia satisfação e unidades variam de 1 a 10.000. Importância e meia
satisfação permanecem iguais para a mesma pessoa e recurso dentro da
abertura. A enumeração contém a cesta vazia. Ela verifica o estoque
livre acumulado por fornecedor e recurso, o caixa comum, os tetos e a
agenda conjunta dos passeios. Propostas recusadas indicam falta de
autorização, caixa, estoque ou preferência por outra cesta. A agenda
recebe apenas os passeios efetivamente escolhidos. A prática futura
exige o recibo de confirmação de PSI-07.

`preferences` registra a melhor pontuação de cada beneficiário entre
as alternativas viáveis. No empate prevalecem o menor custo e a
primeira máscara em ordem crescente dos eventos. `decisions` informa
o proponente, preço, operações de pagamento, entrega e consumo e a
melhor cesta viável sem aquele evento em `alternative`. Compare o
custo, os pontos de alimento e os pontos totais com os da escolhida
para auditar a renúncia. Casa e amortização são compromissos anteriores
à comparação. A parcela paga de cada um indica quanto deixou de ficar
disponível para a cesta. `benefits` identifica quem se abrigou,
comeu, usou o bem ou saiu. O rateio apenas atribui custos. O livro
contém um único pagamento pelo valor total de cada compra.

## Adoção e retomada

Mercadorias e serviços liquidam em `at`. Cada ingresso escolhido
liquida no fim da atividade. O perfil admite atividades completas
com início em `at` e sem transferência pessoal pendente. O coordenador
precisa confirmar que nenhuma interrupção ou outro vencimento externo
invalida a revisão até o fim desses intervalos. Se houver mudança,
reabra a decisão a partir da última revisão confirmada.

O coordenador reserva as chaves de entrada e adota `ledger` e `visits`
juntos. A operação de entrega e a de consumo usam chaves acima de todas
as operações já vistas, propostas e pendentes conhecidas. `nextOperation`
indica a próxima chave ou `null` por esgotamento. Operação incompatível,
duplicada ou impossível descarta o rascunho inteiro. Guarde a abertura,
os documentos e o resultado no mesmo corte. Usar simultaneamente o
livro pessoal de PSI-07 e o resultado doméstico cobraria duas vezes.

Para investigar uma divergência, repita o [caso](<../../eval/village/economy/budget.md>)
e compare as operações, o beneficiário e os hashes da
[medição](<../evaluation/2026-12-22-eco-05-village-budget.md>).
