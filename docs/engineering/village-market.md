# Mercado local de grãos

O perfil 1 de ECO-04 compara o preço anunciado e um leilão duplo periódico
com os quatro livros do [estudo R10](<../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>).
Segue a separação de proposta, autorização e transferência de R03.
O motor recebe a fundação e a situação validada do [inventário](<village-economy.md>),
da [produção](<village-production.md>) ou de outra rodada. A escrituração
pertence ao [livro de LAR-04](<village-ledgers.md>).

## Lista de testes antes da implementação

1. Abrir o livro de vendas 6, 9, 12 e compras 13, 10, 5. Negociar os
   pares 3 com 0 e 4 com 1 por 9. Conferir reservas, liberações, uma
   transferência de moeda e uma de grão por par, titular, proveniência
   do lote, conservação, ausência de dupla baixa e imutabilidade da abertura.
2. Com três compras de 10 e vendas 6, 13, 14, entregar o último lote à
   prioridade 3 por 8. Comparar a espera e o sorteio para propostas do
   mesmo instante. Inverter a entrada e preservar os recibos.
3. Conferir 720 + 720 + 720 + 6 permutações dos quatro livros em R10.
   Ordenação e índice devem produzir os mesmos pares e os preços 9, 8,
   ausente e ausente. Com livro vazio, apenas compradores ou sem cruzamento
   não há negócio, transferência ou cotação realizada.
4. Recusar saldo insuficiente, estoque reservado, lote de outro titular,
   local ou padrão e lote vencido. Proteger reservas externas. Registrar
   vencimento de proposta inclusive na hora de fechar. Exigir a liberação
   explícita de moeda e alimento.
5. Impedir duas ordens da mesma pessoa ou titular, inclusive com contas
   diferentes, e a negociação consigo próprio. Recusar representação
   alheia, versão, preço, janela, ID ou campo externo inválido. Uma
   consulta local não revela expectativas privadas ou carteiras.
6. Separar preço anunciado, preço pedido, expectativa e cotação realizada.
   Comparar anúncio, ponto médio inferior e alternância de arredondamento.
   Medir a espera, as recusas e o excedente em valores sintéticos.
7. Negociar o grão real da colheita de ECO-02. Preservar as propostas
   de pagamento e os IDs das operações. Refazer a rodada a partir da
   abertura e comparar hashes. Impedir um segundo fechamento a partir da
   situação já liquidada.

## Hipóteses do perfil

`runVillageMarket({ foundation, stock }, document, method?)` opera no
instante `at`. A fundação, a vida útil dos lotes e os recibos do livro
vêm da mesma revisão autorizada pelo coordenador. O método de ordenação
é `SORT` por padrão ou `INDEX` para usar as 14 faixas inteiras de R10.
Cada conta pertence a um morador ou a um lar. Para este ensaio, um membro
registrado pode representar o lar. A mesma pessoa e o mesmo titular podem
participar uma só vez, mesmo com várias contas. As ordens em duplicidade
são recusadas em conjunto.

O ponto de negociação é o lugar onde o lote permanece. A pessoa precisa
ter entrada autorizada e conhecer a oferta de encontro ou de trabalho do
lugar. A proposta atesta o acesso ao anúncio datado e a intenção de
negociar nos termos declarados. A rodada não infere conhecimento de outros
preços, não move pessoas e não altera o lugar de guarda do grão.

A abertura `opensAt` ocorre depois ou no corte da situação de estoque.
Cada lance informa `submittedAt`, `until`, `account`, `agent`, `id`, `side`,
`limit` e `expected`. Venda inclui `lot`. Os preços entre 1 e 14 são por
lote indivisível, com expectativa opcional representada por `null`.
A quantidade de quilos `lotKg` é comum a todos os lotes da rodada. O perfil
aceita somente grão do recurso declarado com qualidade e conservação plenas
até o fechamento. As unidades de moeda e grão são distintas. O teto de
300 ordens acompanha o maior número de fundadores do caso da vila.

## Negociação, autorização e liquidação

A janela de submissão inclui a abertura e exclui o fechamento. Cada
proposta elegível reserva no envio todo o limite de compra ou o lote de
venda. O vencimento inclui o próprio instante de expiração na recusa.
Ao vencer, a proposta perde a reserva. O livro conserva a operação de
liberação. Ordens restantes mantêm a reserva até a fixação dos pares.

O desempate usa o maior lance de compra ou menor pedido de venda. No
mesmo preço, a proposta mais antiga vem primeiro. Em empate exato, a
permutação Fisher–Yates de TEM-02 parte dos IDs em ordem crescente.
Os sorteios usam `TIE_BREAK`, finalidade 63, local, instante de fechamento,
número da rodada e posições distintas. Os dois métodos compartilham
as mesmas prioridades. O ID da ordem é local à rodada.

Em `AUCTION`, o maior índice com lance suficiente define o par marginal.
O preço soma ao pedido marginal a metade truncada da diferença entre
o lance e esse pedido. Todos os pares pagam esse valor. Em `ALTERNATE`,
as rodadas pares arredondam a diferença para cima. As ímpares preservam
o piso. Em `POSTED`, somente pares compatíveis com `advertised` são
autorizados, ao valor anunciado. Uma rodada sem pares devolve
`realized: null` em qualquer política.

A autorização identifica as ordens, o lote e o preço pactuado. As
reservas da rodada são liberadas por inteiro e os dois lançamentos
de cada venda alcançam o livro no instante da liquidação. A sobra do
lance continua na conta. Qualquer falha na liquidação descarta o rascunho.
O inventário e o livro fecham juntos. O comprador recebe o mesmo lote,
com raízes, autor e validade preservados. Uma nova rodada precisa abrir
no corte do estoque liquidado ou depois dele.

## Extrato, perspectiva e retomada

O extrato privado inclui as ordens por ID, os motivos das recusas, as
reservas com operações de criação e liberação, os sorteios, os pares
autorizados e os pares liquidados. Cada troca identifica os lançamentos
distintos de grão e moeda. A lista de lotes e o livro atualizado formam
a base da próxima rodada. Os demais componentes da economia continuam
com o coordenador. Uma folha futura de ECO-02 mantém o vencimento e
os IDs das operações. O mercado aloca os seus IDs depois dos recibos
existentes e dos pagamentos já programados.

`readVillageMarketQuote(foundation, market, observer)` exige a mesma
autorização local da negociação. A consulta devolve instante, lugar,
recurso, peso do lote, moeda, anúncio, preço observado e número de vendas.
Sem acesso local devolve `null`. O consumidor deve usar a fundação
vigente na rodada. Pedidos, expectativas individuais, sorteios e saldos
permanecem fora dessa consulta.

| Recusa da rodada | Condição |
| --- | --- |
| `INVALID_MARKET` | Documento, método, janela, preço ou identificador inválido |
| `INVALID_CONTEXT` | Fundação, calendário, recurso, titular ou estoque incompatível |
| `PAST_MARKET` | O estoque ou o livro já avançou além da abertura |
| `PENDING_PAYMENT` | Um pagamento programado vence até o fechamento |
| `DRAW_FAILURE` | Não foi possível registrar o sorteio de desempate |
| `LEDGER_FAILURE` | Um lançamento ou a conferência do rascunho falhou |

O coordenador deve resolver uma pendência antes de abrir a próxima
rodada. Se o rascunho falhar, a situação anterior continua válida.
Uma proposta individual sem autorização, sem cobertura, fora do prazo,
vencida, incompatível ou sem par fica registrada no extrato bem-sucedido.
Uma ordem sem autoridade para representar a conta não elimina propostas
legítimas por duplicidade.

## Custo e verificação

Com `n` propostas e `P` preços, a ordenação dos dois lados custa
O(n log n). O índice distribui e percorre as ordens em O(n + P) e
ordena os empates dentro de cada preço. As permutações dos empates de
preço e instante partem dos IDs crescentes. Os grupos com empate exato
são percorridos pela menor identificação de cada grupo. A linha do tempo
das reservas, a ordenação do extrato e a verificação dos lançamentos
são custos comuns aos dois métodos.

O [caso de quatro livros](<../../eval/village/economy/market.md>)
e o [relatório](<../evaluation/2026-12-22-eco-04-village-market.md>)
comparam os extratos inteiros e as medidas de R10.
