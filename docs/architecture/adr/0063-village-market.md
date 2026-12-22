# ADR 0063 — Autorizar e liquidar vendas locais de grão

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [ECO-04](<../../planning/prompts/ECO-04.md>),
  [livros](<../../engineering/village-ledgers.md>),
  [produção](<../../engineering/village-production.md>),
  [R03 e R10](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

Uma venda exige um comprador com saldo disponível e um vendedor com um
lote livre nas condições anunciadas. Copiar o preço pedido para o extrato
do dia daria uma cotação até quando ninguém vendeu. Resolver as propostas
pela ordem de chegada ao programa decidiria quem leva o último lote.

## Decisão

1. Abrir uma rodada em um único lugar, com moeda, recurso e peso fixos.
   Admitir uma ordem unitária por pessoa e titular. Exigir conhecimento
   e acesso locais, representação do titular e reserva no livro. Preservar
   as recusas e as datas das liberações.
2. Separar a expectativa privada, o preço limite, o anúncio e o preço
   observado. Usar o anúncio como política de referência. Comparar o
   leilão com ponto médio inferior e o controle de arredondamento
   alternado. O [contrato](<../../engineering/village-market.md>) define
   a ordem por preço, espera e permutação registrada.
3. Calcular os pares sobre o mesmo conjunto reservado com ordenação
   completa ou índice de preços inteiros. A autorização registra os dois
   proponentes e o lote. A liquidação usa as reservas e transfere moeda
   e quantidade uma vez em um rascunho conferido.
4. Manter o grão no lugar, preservando a identificação e a origem física
   do lote. Publicar a cotação apenas quando a rodada registrar uma troca.
   O extrato completo é privado do coordenador.

## Consequências

As duas formas de apuração permitem verificar a independência da ordem
de entrada. O lote inteiro evita restos incompatíveis, mas restringe
a negociação de lotes maiores até uma divisão explícita. O comprador
pode ter fundos disponíveis para o preço final e não para seu lance.
Nesse caso a proposta não é admitida. O arredondamento por piso favorece
o comprador em diferenças ímpares. O controle alternado mede o efeito.

A rodada isolada pressupõe uma revisão estável e propostas já decididas.
Não estima sinceridade, incentivos, crescimento, riqueza ou valor de
mercado de uma vila real. Transporte, lotes heterogêneos e crédito para
negociar exigem regras próprias.

## Alternativas

Executar cada oferta ao receber impediria arbitrar a disputa em conjunto.
Mover apenas a titularidade sem a conta física permitiria vender o mesmo
estoque de novo. Uma cotação carregada da véspera confundiria o último
negócio efetivo com o que ocorreu nesta rodada.

## Verificação e reversão

Repetir o [ensaio dos quatro livros](<../../../eval/village/economy/market.md>)
e conferir a [medição](<../../evaluation/2026-12-22-eco-04-village-market.md>).
Qualquer divergência de par, preço ou saldo bloqueia a integração.
Para reverter, conservar a abertura, os pedidos e os recibos, retirar a
rodada e retomar a revisão anterior à primeira venda.
