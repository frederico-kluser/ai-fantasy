# Lotes e bens singulares na vila

A ECO-01 usa a fundação de [LAR-01](<village-foundation.md>),
o [livro de LAR-04](<village-ledgers.md>) e os
[direitos de LAR-05](<village-rights.md>). O [ADR 0054](<../architecture/adr/0054-village-economy.md>)
registra a escolha de reconstruir o inventário por fato efetivo.

## Lista de testes anterior à implementação

1. Fracionar dez sacas em sete e três, conservar recurso, unidade, origem,
   lugar, validade e autor. Conferir a perda de uma saca no saldo e no histórico.
2. Reunir origens distintas compatíveis e fracionar outra vez. Localizar a
   origem da perda sem contar a mesma unidade duas vezes.
3. Recusar mistura de qualidades, unidades, contas, lugares, conservação,
   autoria ou prazos diferentes. Impedir criar estoque na abertura ou pelo
   reuso de um lote extinto.
4. Dar autorização para partilhar uma ferramenta herdada. Consultar antes,
   durante e depois da liquidação e do uso temporário. Manter 10.000 cotas.
5. Reparar a mesma ferramenta, consumindo uma peça e tempo. Preservar
   identidade, autoria, qualidade, custódia e titularidade.
6. Recusar uma segunda liquidação do mesmo documento e duas transmissões
   incompatíveis da mesma origem. Preservar o estado anterior.
7. Transferir um lote entre contas sem alterar o total. Impedir débito do
   saldo reservado e reaproveitamento da mesma operação.
8. Conferir o imóvel nos dois lados de uma venda registrada por LAR-05,
   com a ocupação e o uso preservados.
9. Inverter eventos, abrir por JSON e comparar os hashes. Recusar versão
   desconhecida, valor fracionário, data inválida, referência inexistente
   e campo de apresentação.
10. Executar o perfil sintético no motor público. Medir conservação por raiz,
    cotas, reparo e direitos no instante escolhido. Verificar os controles
    negativos, a média, o p95 e o primeiro intervalo de divergência.

## Contrato da versão 1

`economyAt({ foundation, ledger, housing }, registry, at)` recebe os três
registros já analisados e um documento estrito de catálogo, abertura e fatos.
O livro é a abertura no segundo zero, admitindo reservas nessa data. Ele
permanece intacto. A leitura aplica somente o prefixo até `at`, inclusive,
por instante e ID de fato. Um erro no prefixo recusa a projeção inteira.
A consulta do último instante valida a história completa. Datas e IDs são
inteiros de 0 a 4.294.967.295, como em TEM-04. Quantidades são inteiras
positivas nesse intervalo. Qualidade e conservação usam 0 a 10.000 pontos-base.

Cada recurso físico tem uma unidade indivisível, `SACK`, `KILOGRAM`,
`LITRE` ou `PIECE`. A conta define o titular. Cada lote de abertura cria
uma raiz para uma parte do saldo dessa conta. A soma por conta e recurso
deve coincidir com o livro. O lugar registra onde a conta guarda o lote.
Validade nula significa sem prazo. A expiração impede uso como peça de
reparo. A baixa de material pede fato explícito, inclusive depois de vencer.

`SPLIT` deixa um resto positivo e cria um filho com ID inédito. `MERGE`
incorpora a origem no destino e aposenta o ID de origem. Exige igualdade
de conta, recurso, lugar, validade, qualidade, conservação e autor. Em
separação ou baixa, consomem-se primeiro as raízes de menor ID. `LOSS`
vincula as porções baixadas à operação de perda no livro. As raízes ativas
e as baixas juntas recompõem as quantidades da abertura.

A ferramenta tem ID próprio, autor, lugar, qualidade, conservação, um
custodiante e 10.000 cotas inteiras. A posse não muda com as cotas.
`GRANT_USE` permite ao custodiante conceder um uso exclusivo no intervalo
do fato até o fim, sem incluir o fim. Um `REPAIR` concluído pelo custodiante
melhora a conservação, consome uma peça livre do próprio estoque no mesmo
lugar e exige duração positiva, sem sobrepor empréstimo ou outro reparo.
A baixa da peça é uma saída física de LAR-04 para o destino `LOSS`, com
causa `REPAIR` no inventário. A capacidade produtiva pertence a ECO-02.

`AUTHORIZE_SHARE` identifica cedente, beneficiário, quantidade e causa
da transmissão. A causa `INHERITANCE` representa uma partilha já decidida.
O motor não escolhe herdeiros nesta etapa. `AUTHORIZE_LOT` identifica contas,
lote inteiro e operação. Negociação fica fora do registro de efeitos. Uma
autorização não altera saldo ou direitos. Só `SETTLE` consome uma autorização
uma vez, reconfere a disponibilidade e efetiva a transmissão. Alterar o
lote depois da autorização exige outra autorização. Não há contraprestação
em moeda nesta etapa.

O imóvel é o próprio lugar de LAR-05. A ficha cadastral só acrescenta
autor, qualidade e conservação. A consulta usa os direitos vigentes de
título, posse, uso e ocupação naquele instante. O inventário é uma consulta
do mundo. Saber de um direito continua dependendo de notícia datada.

## Controles de origem

Um fato de criação de identidade, uma mudança de moradia ou sua notícia já
identificam outro acontecimento. Reutilizar o mesmo ID em uma baixa ou
partilha deve produzir `DUPLICATE_FACT`. A abertura também precisa rejeitar
um livro com uma perda já contabilizada no instante zero, ainda que o saldo
menor coincida com as novas raízes. Essa perda exige sua origem no próprio
diário do inventário. Reservas sem baixa são admitidas.

Ao conferir duas autorizações de uma mesma cota, conferir a disponibilidade
novamente na liquidação. Para confirmar a exclusividade do uso, tentar
emprestar a ferramenta enquanto vigora o primeiro empréstimo. Para o
reparo, tentar gastar uma peça cuja validade termina no instante da baixa.

## Acesso e peças de reparo

Antes da correção motivada pela revisão independente, acrescentar os
seguintes controles ao perfil sintético.

1. Mover ferramenta e peça para a casa 2, que não permite a entrada do
   custodiante. A tentativa de reparo deve devolver `INVALID_REPAIR` no fato
   208 e deixar intacto o livro anterior.
2. Entregar outra ferramenta ao custodiante 1 do mesmo lar. Dois reparos
   simultâneos em ferramentas diferentes por pessoas diferentes podem
   consumir uma peça cada quando já havia duas livres no início do trabalho.
   As baixas preservam a data de disponibilidade do saldo remanescente.
3. Repetir os dois reparos com apenas uma peça restante. Recusar o segundo.
   Recusar também o uso de um lote filho criado depois do início do reparo.

A manutenção requer permissão de entrada no lugar da ferramenta. Conceder
o direito de uso não cria presença nem autorização de entrada. Cada pessoa
e cada ferramenta continuam limitadas a um reparo por intervalo. A separação
ou baixa de uma fração não renova a data do que ficou no lote. O filho, a
reunião de vários lotes e a entrega a uma nova conta têm a data de seu fato.
