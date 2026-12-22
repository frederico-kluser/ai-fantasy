# ADR 0082 — Manter um saldo bilateral por contrato de crédito

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [ECO-06](<../../planning/prompts/ECO-06.md>),
  [livros](<0043-village-ledgers.md>), [acesso local](<0063-village-market.md>),
  [ato percebido](<0076-village-exchanges.md>) e
  [avaliação pessoal de risco](<0079-village-risk.md>)

## Contexto

Uma pessoa pode prometer dinheiro, a outra aceitar e o desembolso
falhar. Sem distinguir os três eventos, a fala permitiria gastar
dinheiro ainda indisponível. Já um atraso pode alterar a avaliação
da credora mesmo quando ambas mantêm integralmente o contrato.

## Decisão

Usar a proposta de DIL-01 com moeda, principal e duração como origem
dos termos. Cada representante aceita o conteúdo comum, incluindo
prestações, encargos e eventual garantia. O credor decide o limite a
partir de seus próprios recibos, caixa livre, exposição bilateral e
avaliação da tarefa. Manter essa informação privada na cotação.

O desembolso provado no livro cria uma única obrigação. Acrescentar ao
perfil 1 do livro a marca opcional do contrato, a alocação por parcela e
as linhas nominais de encargo e perdão. Vincular a marca ao recibo do
empréstimo e validar a dívida reproduzindo as alocações de cada parcela.
Preservar a forma dos empréstimos avulsos anteriores. Toda movimentação
de uma prestação protegida passa pelo serviço de crédito. A reserva
integral só sai quando o direito se extingue.

Preservar o prazo original para a prova de desembolso. Conservar a
sequência de versões no diário de crédito, inclusive a mora histórica.
O aceite de uma proposta de prorrogação ou perdão vincula sua alteração
exata à posição anterior daquela prestação. Exigir as duas autorizações
e conferir a revisão ao efetivá-la.

## Consequências

- Credor e devedor consultam o mesmo nominal. Uma revisão privada da
  expectativa de recuperação preserva os direitos de cobrança.
- É possível verificar o caixa e as alocações em um livro reaberto.
  Para verificar os termos exigíveis e os aceites, guardar também a
  abertura, a proposta e as ações. Consultar o diário vigente no
  inventário patrimonial.
- Leitores atuais continuam aceitando livros antigos. Um leitor
  anterior sem o perfil de crédito rejeitará documentos protegidos.
  Reproduzir desde o corte anterior ao contrato se for necessário
  reverter a implementação.
- O custo da reprodução cresce com o histórico. O perfil limitado a
  uma negociação, 120 prestações e 4.096 eventos exige coordenação
  externa para conciliar alterações de contexto entre negociações.

## Alternativas consideradas

Abrir uma nova dívida a cada extensão duplicaria o risco de cobrança
e perderia a ligação com a garantia. Manter todos os eventos em um
livro paralelo permitiria divergência de saldos. Imputar a baixa
a uma notícia de quitação permitiria que um relato extinguisse
direitos sem contrapartida financeira.

## Verificação

Repetir o [caso de crédito](<../../../eval/village/economy/credit.md>)
nos dois sentidos de entrada. Verificar o exemplo de R10, as mudanças
de teto com informação escassa, a preservação de mora e a rejeição de
alterações unilaterais. Ver o [contrato](<../../engineering/village-credit.md>)
e a [medição](<../../evaluation/2026-12-22-eco-06-village-credit.md>).
