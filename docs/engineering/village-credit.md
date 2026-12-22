# Crédito, pagamentos e mora na vila

## Plano e lista de testes anteriores à coleta

O perfil 1 de ECO-06 parte da revisão
`1488becabea703ff0974692a17fab78958a32897`. A
[ficha de R10](<../studies/AI-Fantasy-Pesquisa.md#ficha-de-conservação-crédito-e-inventário>)
define a identidade bilateral de cada dívida. Usar o livro
[LAR-04](<village-ledgers.md>), a representação local de
[ECO-04](<village-market.md>), uma promessa recebida de
[DIL-01](<village-exchanges.md>) e o painel de risco pessoal de
[MEN-04](<village-risk.md>). A conta de caixa, o direito e a dívida
são medidos em unidades inteiras da mesma moeda.

1. Partir de caixas 100 e 20, dois titulares diferentes e o encontro 19
   da pessoa 0 com a 4 no segundo 86.400. Um pedido ou oferta com termos
   financeiros e dois aceites ainda não move caixa. Exigir prova do
   desembolso de 30, prazo de dez dias e vínculo com o fato da emissão.
   Recusar promessa afetiva, outra pessoa, conta sem mandato, prazo ou
   assinatura de termos trocados e tarefa de risco de outro titular.
2. Cobrar uma vez o encargo contratado de 3. Conferir o exemplo de R10
   depois do pagamento parcial de 13. Caixas 83 e 37, direito e dívida
   20, patrimônios líquidos 103 e 17, moeda total 120. A cobrança vencida
   e a estimativa privada de recuperação de 8 preservam o nominal. O
   perdão bilateral de 5 mantém 15 em ambos os lados.
3. Dividir 30 em 20 e 10 com vencimentos nos dias absolutos 6 e 11.
   Antecipar uma parcela e a quitação integral, inclusive a liberação
   de duas unidades de garantia. Conferir a fronteira no vencimento.
   Um pagamento tardio guarda o registro da mora.
4. Prorrogar só a parcela atrasada até o dia 14, com duas assinaturas
   novas sobre o mesmo texto e referência à versão anterior. Conservar
   a outra parcela, o encargo já incorrido, a mora passada e a garantia.
   Invalidar proposta desatualizada por pagamento interveniente. Impedir
   perdão unilateral, reabertura e operação com ID reaproveitado.
5. Comparar caixa livre, teto fixo 29 e teto ajustável 32. Na tarefa 20
   da pessoa 0 a perda esperada é 4, sem penalidade adicional. O limite
   variável começa em 28. Um relato de quitação acrescenta 2, pagamento
   observado acrescenta 5, atraso ou perda observada do credor retira 5,
   perda do devedor retira 3. Comparar a cópia privada com a observação
   compartilhada e com a notícia futura. Só o recebimento pelo credor até
   o corte muda a oferta. Nenhum relato altera o razão ou liquida a dívida.
6. Reordenar a entrada, repetir operações idênticas, reabrir o livro em
   JSON, conferir cada saldo e recusar adulteração de contrapartida.
   Duas ordens de 13 sobre os últimos 13 devem produzir um pagamento e
   uma recusa. Uma colisão de conteúdo com o mesmo ID invalida o lote.
   A origem deve permanecer imutável.

O caso usa elenco 11, cena 23 e o controle de percepção de DIL-01, a
formação 101/202 e a reflexão 17/23 de MEN-04. Nenhum sorteio adicional
é consumido pelo crédito. Cronometrar vinte repetições depois do
aquecimento fora do motor, comparar média e p95 pelo posto superior
e obter hashes idênticos em entradas diretas e invertidas. Parar no
primeiro desvio de conta, data, identidade, sigilo ou versão.

## Controles complementares antes da medição

A primeira execução dos nove testes isolados passou. Antes de medir,
reforçar os seguintes controles de reabertura.

1. Uma revisão numérica igual com pagamento anterior trocado de 13 para
   12 deve invalidar as assinaturas da renegociação. Vincular cada
   alteração à posição anterior completa.
2. Um relato que usa o código de pagamento observado continua relato.
   Uma variação exclusiva do caixa privado do devedor deixa a oferta
   intacta. Recusar uma linha nominal reescrita junto com o saldo sem
   o recibo correspondente.
3. Conferir pela API pública o conjunto de exportações e repetir o
   exemplo de R10 em arquivo de ensaio, com o mesmo resultado por ordem
   direta e inversa, conferindo também o que uma notícia não liquida.

## Controles de integração antes da coleta final

Os 119 testes da primeira integração não cobriam ordens diretas de LAR-04
apresentadas depois da publicação contratual. Antes da coleta, conferir
que uma ordem comum não consegue alterar uma prestação protegida ou
liberar unilateralmente sua garantia. Reabrir a janela de ECO-05 para
separar os 3 de encargo pago e os 10 de amortização, sem novo débito.
Priorizar o encargo devido dentro da parcela escolhida. Ao quitar,
a estimativa em vigor não pode ultrapassar o saldo nominal remanescente.
Preservar os valores e recibos de operações antigas sem contrato.

A segunda integração passou com a reserva referida pela obrigação.
Como controle separado, apagar apenas essa referência na reabertura
deve falhar mesmo antes do primeiro encargo. Uma relação com dívida
anterior de 30 deve conservar somente 29 de um limite de 59. Exigir
que o risco e a autoridade se mantenham próprios do credor, preservar
o ramo sem garantia e recusar aplicação fora do limite autorizado.

## Contrato de execução

O [ADR 0082](<../architecture/adr/0082-village-credit.md>) separa a
proposta particular, a autorização bilateral e o movimento de caixa.
A [entrada do ensaio](<../../eval/village/economy/credit.md>) descreve
os comandos. O [relatório do caso](<../evaluation/2026-12-22-eco-06-village-credit.md>)
registra os valores medidos.

### Abertura e autoridade

`quoteVillageCredit(context, proposal)` recebe uma proposta externa de
versão 1, validada por esquema fechado. O coordenador fornece o contexto
tipado a partir de saídas do motor. A fundação e o livro anterior à
emissão passam pelas verificações de consistência e usam o mesmo
calendário. A troca vem de `recordVillageExchange`, o painel de
`assessVillageRisk` e os mandatos do registro local de representantes.
O coordenador vincula o lugar ao encontro, atribui a autoria das
operações e verifica que esses mandatos permanecem válidos no período.
O arquivo passa por `parseVillageArchive`. Em uma reabertura, validar
as fontes e reproduzir os eventos a partir do corte inicial.

Cada parte usa uma conta pessoal própria ou uma conta de seu domicílio
com mandato explícito. Exige-se acesso ao lugar pela regra de ECO-04,
duas pessoas e dois titulares distintos. A oferta parte do credor e o
pedido parte do devedor. O outro tem de ser o único destinatário, com
percepção direta do conteúdo no instante da emissão. Uma promessa
afetiva, inclusive assinada, carece do objeto `LOAN`. Um relato indireto
não identifica as duas partes contratantes.

Dos termos recebidos vêm moeda, principal e prazo em dias. O plano tem
de uma a 120 prestações de principal positivo. Ordenar pelos IDs positivos
distintos deve produzir vencimentos estritamente crescentes, à meia-noite
e posteriores à emissão. A soma deve fechar o principal. A última vence
no início do dia da oferta acrescido do prazo acordado. O contrato
pode incluir uma reserva indivisível de bens do devedor, com chaves
distintas para constituição e liberação. O fato de emissão liga o
encontro à abertura e só pode originar uma obrigação.

### Quanto oferecer

A avaliação usa a tarefa declarada de MEN-04, elegível para o credor no
instante da emissão. O diagnóstico conserva o resultado esperado, a
exposição à perda e a penalidade. O perfil usa uma unidade de limite
por ponto de exposição ou penalidade. É um parâmetro de ensaio.
O caixa livre vem da conta de origem. A exposição contratada soma o
saldo nominal na mesma moeda entre os dois titulares na mesma direção,
inclusive em outras contas da relação. O cálculo evita consultar o
caixa privado do solicitante e as dívidas dele com terceiros.

| Política | Limite disponível |
| --- | --- |
| `CASH` | Caixa livre |
| `FIXED` | Menor entre caixa livre e teto por relação descontada a exposição contratada, com piso zero |
| `KNOWN` | Mesmo cálculo, ajustando antes o teto pela soma de sinais menos exposição à perda e penalidade de MEN-04 |

Ler apenas notícias recebidas pelo credor até a emissão na projeção
individual de ARQ-01. O perfil lê quatro campos de histórico direto em
uma cópia, com `FLAG = 806`, `TERM` igual ao morador devedor, `COUNT`
igual ao identificador positivo do episódio e `VALUE` conforme a tabela.
O produtor dos registros preserva uma chave por episódio. Repetições
idênticas contam uma vez, com a primeira data. Sinais contraditórios
para o mesmo episódio impedem a cotação até conciliação.

| Código | Evidência na perspectiva do credor | Ajuste |
| --- | --- | ---: |
| 1 | Observação direta de `PAYMENT` | +5 |
| 2 | Atraso observado diretamente em `OCCURRENCE` | −5 |
| 3 | Perda observada do credor | −5 |
| 4 | Perda observada do devedor | −3 |
| 5 | Relato de quitação | +2 |

Ouvir a afirmação de que alguém pagou, inclusive codificada como 1,
tem o peso do relato. Somente observações diretas de ocorrências
qualificam os códigos 2 a 4. Os pesos são hipóteses locais. A cotação
e o diário financeiro completos ficam com o motor. Para as partes, o
objeto compartilhado é `offer.terms`. Seu identificador
`seal = hashState(terms)` exclui painel, teto e notícias privadas.
Serve à reprodução do conteúdo. A autoridade vem das identidades e
dos mandatos conferidos pelo motor.

### Diário, direitos e prazos

`runVillageCredit(context, request)` recebe versão 1, proposta, instante
de fechamento inclusivo `until` e até 4.096 ações. Cada uma tem autor,
segundo e ID de operação u32. A ordem é por segundo e depois por ID.
Repetição do mesmo evento é idempotente. Conteúdo divergente ou chave
já usada no livro ou destinada à garantia invalida o lote. Cada ação
precisa ocorrer entre emissão e fechamento. Para avançar, reproduzir
a série completa desde a abertura imutável, acrescida das ações novas.
Nunca somar o resultado reproduzido ao saldo já publicado.

| Ato | Condição e efeito |
| --- | --- |
| `ASSENT` inicial | Cada representante aceita uma vez o mesmo `seal` com `proposal = null`. Dois aceites levam de `PROPOSED` a `AUTHORIZED`. |
| `FUND` | O credor verifica limite suficiente, reserva os bens e transfere o principal uma vez. A prova DIL-01 precisa reconciliar o lançamento e o prazo no mesmo dia da oferta. |
| `CHARGE` | O credor aplica uma única vez o encargo positivo previsto em uma prestação aberta. O direito e a dívida aumentam juntos. |
| `PAY` | O devedor escolhe a prestação e pode antecipar. Extingue primeiro encargos já lançados nela. Insuficiência de caixa livre ou excesso sobre o saldo registram `REFUSED`, sem pagamento parcial implícito. |
| `COLLECT` | A partir do vencimento, o credor registra a cobrança de prestação aberta, sem retirar caixa. |
| `ESTIMATE` | O credor registra a expectativa de recuperação. O valor é limitado pelo saldo nominal corrente. |
| `PROPOSE` | Uma das partes indica prestação aberta, revisão corrente e novo prazo ou valor a perdoar. |
| `ASSENT` para revisão | Cada lado aceita o ID da proposta e `hashState({ contract: offer.seal, proposal, prior })`. `proposal` inclui a ação completa e `prior` inclui o estado integral da prestação. |
| `AMEND` | Uma das partes efetiva a alteração com os dois aceites. Exigir a mesma revisão e condições ainda válidas. |

O desembolso cria a primeira versão de cada prestação. O saldo da
prestação é principal mais encargo lançado, menos pagamentos e perdões.
A cada alteração, `versions` guarda operação, segundo, versão anterior e
novos termos. Uma prorrogação só pode levar a uma meia-noite posterior
ao ato e ao vencimento atual, mesmo além do fim original do contrato.
O perdão parcial ou integral reduz o saldo, primeiro os encargos
lançados. A revisão de uma prestação preserva todas as demais. Pagar
ou perdoar o saldo integral de uma prestação impede encargos posteriores.

`offer.terms.fact` e `proof.obligation` identificam a relação durante todo o
histórico. O `deadline` em LAR-04 é o original, necessário para comprovar
o desembolso. Consultar `installments` para os prazos exigíveis após cada
revisão. Antes de cada ato e no fechamento, registrar em `misses` a
primeira passagem estritamente posterior a cada prazo ainda em aberto,
com a revisão e o valor então devido. Pagar no segundo do vencimento
evita mora. Uma prorrogação pode mudar o estado de `OVERDUE` para
`OPEN`, preservando cada atraso já apurado. Saldo total zero leva a
`SETTLED` e libera a reserva integral no mesmo ato.

### Reconciliação e limites

Para cada ação o diário compara `before` e `after`, inclusive na recusa.
O direito é a soma das parcelas abertas e precisa igualar o nominal de
LAR-04. Os patrimônios parciais são caixa do credor mais o direito e
caixa do devedor menos a dívida. Medem apenas estas contas e este
contrato. O saldo da garantia permanece na conta de origem até liberação.
As linhas `CHARGE` e `FORGIVENESS` são nominais. Somente `LOAN` e
`PAYMENT` transferem moeda nesta relação. A conciliação de
[ECO-05](<village-budget.md>) separa principal e encargo já pagos.

Na reabertura do livro, o recibo de origem vincula a marca do contrato,
as parcelas iniciais e a garantia. Os recibos das mudanças nominais e
dos pagamentos vinculam a alocação. A validação recompõe cada saldo por
prestação e verifica se a garantia continua retida pelo valor inteiro.
Uma ordem avulsa não pode pagar a obrigação protegida nem soltar essa
reserva. Para verificar autorização, mora e prazos vigentes também é
necessário reproduzir a proposta e as ações desde o contexto original.

Dados externos inválidos, autoridade insuficiente, prova ausente, limite
excedido, revisão vencida ou falha de escrituração retornam erro tipado
sem publicar resultados parciais. Um coordenador deve serializar cortes
e gerir as chaves globais. Este perfil resolve uma negociação por chamada
com contexto estável. Não executa a garantia, altera titularidade de bem,
determina herdeiros, aplica tributação ou projeta o diário bruto a NPCs.

## Posição do lançamento na reabertura

Uma operação de valor no livro v1 admite um único lançamento. A posição
desse lançamento dentro da operação é zero. O identificador global do
lançamento pode ser diferente. Ao reabrir, rejeitar a troca da posição
por um valor positivo, mesmo que origem, destino e valor coincidam.
Conferir também as aberturas com posição nula e a reabertura do registro
intacto. Esse controle se aplica ao empréstimo, ao encargo e ao pagamento.
