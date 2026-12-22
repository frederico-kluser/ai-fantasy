# ADR 0071 — Autorizar uma cesta por caixa doméstico

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [ECO-05](<../../planning/prompts/ECO-05.md>),
  [livro](<../../engineering/village-ledgers.md>),
  [moradia](<../../engineering/village-rights.md>),
  [lazer](<../../engineering/village-leisure.md>) e
  [R10](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

Uma família tem três moedas. Um ingresso custa três e uma refeição
para uma criança também. Cada proposta cabe quando consultada sozinha.
Adotar os dois rascunhos consumiria as mesmas moedas duas vezes.
Considerar a criança pagadora esconderia quem abriu mão do ingresso.

## Decisão

1. Fechar uma decisão por lar, conta e período. A abertura é uma
   revisão confirmada do livro. Conciliar a folha, as compras de
   estoque e os empréstimos pelos lançamentos já aplicados. Tratar
   a parte do salário ainda devida como atraso.
2. Preservar as reservas. Projetar o custo da casa ocupada pelos
   direitos ativos. Pagar o que couber e registrar o restante.
   Amortizar as obrigações indicadas com o saldo livre que sobrar.
3. Receber propostas de compra e rascunhos pessoais de PSI-07.
   Exigir autorização por proponente, caixa comum suficiente e
   acesso conjunto aos itens, ao tempo e aos lugares. Comparar todas
   as cestas de até doze propostas pelo perfil descrito no
   [contrato](<../../engineering/village-budget.md>).
4. Para cada escolha, guardar a melhor cesta alcançável sem ela.
   Conservar também as prioridades individuais sob a mesma restrição
   de caixa. Atribuir o benefício a cada usuário e repartir o
   custo em unidades inteiras.
5. Publicar livro e agenda em conjunto. Para mercadorias, distinguir
   preço, entrega e baixa de alimento por identificadores próprios.
   Um bem compartilhado permanece como um único lote de unidades
   na conta compradora. A saída de caixa da compra entra no consumo
   final do perfil, sem lançar consumo adicional a cada uso.

## Consequências

A reserva continua protegida e o mesmo crédito só financia uma vez.
Uma prestação reduz caixa e dívida. O repasse de estoque do mercado
continua visível em rubrica própria. Salário e consumo usam a mesma
moeda. O consumo pode superar a renda recebida se houver dinheiro
guardado ou tomado em empréstimo.

Uma pessoa pode vender estoque privado ao próprio lar. O preço vai
para a conta pessoal e o repasse não gera renda salarial. O orçamento
mede o caixa do titular doméstico. Uma visão que agregue contas pessoais
precisa eliminar as transferências internas.

O coordenador garante a origem dos dados da família, do serviço de
moradia e das propostas, além da confirmação posterior de prática.
O perfil trata uma única moradia onerosa por corte. A hipótese de
priorizar alimentação pode ser refutada em controles de cenário.
A enumeração limita cada abertura a 4.096 combinações. É preciso
medir o custo de replicá-la no piloto anual.

## Alternativas

Creditar um orçamento novo por morador permite duas autorizações
independentes sobre o mesmo saldo. Uma escolha gulosa por ganho por
moeda perde combinações indivisíveis. No controle de R10, o primeiro
item de custo três rende cinco pontos. Dois itens de custo dois rendem
seis juntos. Uma mochila por preço também precisaria representar
salários reservados, estoques distintos, horários e tetos pessoais.

## Verificação e reversão

Repita o [caso](<../../../eval/village/economy/budget.md>) e confira
a [medição](<../../evaluation/2026-12-22-eco-05-village-budget.md>).
Em caso de divergência preserve as propostas, recibos e a revisão
anterior. Descarte a cesta inteira, retome o corte que precede os
débitos e reaplique os eventos confirmados. Para retirar o perfil,
reverta a API e o consumidor no mesmo PR. Os formatos de origem
de LAR-04, LAR-05, ECO-03, ECO-04 e PSI-07 permanecem utilizáveis.
