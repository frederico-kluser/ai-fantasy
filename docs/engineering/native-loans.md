# Promessas, crédito e reparação

## Plano de teste de FUT-11

O consumidor público `check_loans` verifica os mesmos fatos nas larguras
64, 128 e 256. O diário conserva os atos e os resultados originais.

1. **T1, promessa.** Obter um acordo ouvido pelos dois participantes de
   FUT-10. Exigir caixas inalterados, direito e dívida nulos antes da
   entrega. Conferir titular, conta, bem, quantidade, prazo e valor na
   transferência da compra financiada de FUT-08.
2. **T2, pagamentos.** Pagar duas de cinco moedas e conferir três em cada
   lado. Comparar quitação no último segundo com quitação tardia. Conservar
   a mora histórica e o recibo original após reenvio e reabertura.
3. **Renegociação e trabalho.** Aceitar uma prorrogação bilateral sobre a
   revisão aberta. Recusar versão vencida, conta estranha e alteração de
   conteúdo. Bifurcar antes do salário e deixar a GPU decidir o pagamento.
4. **T3, juízo privado.** Comparar os perfis antigo e novo. Só o credor
   recebe a justificativa. Conferir a revisão de −1.200 para −300, o
   controle desinformado, a repetição e a separação entre perdão, reparação
   e pagamento. Conferir o acumulador antes do limite visual.
5. **Limites.** Recusar excesso de saldo e de capacidade, prazo inválido
   e alteração do diário. Exercitar quadros fixos dos codecs offline.

## Do acordo à entrega

O [contrato financeiro](<../../crates/engine/src/loans.rs>) acompanha uma venda de uma porção, em moeda inteira. A chave social é o fato do pedido original de [FUT-10](<native-turns.md>). A proposta aceita e o aceite ouvido têm IDs próprios na mesma cena. A GPU recebe esses fatos em `Agreement`, os termos e uma observação do livro de [FUT-08](<native-pickup.md>). O produto do ensaio tem o ID da oferta. Cada pessoa possui uma conta individual de mesmo ID e o empregador é um terceiro titular.

1. Abra o contrato com `Contract::promise`. O [kernel](<../../kernels/src/society/loans.rs>) confere os fatos, a versão social, as partes, a conta autorizada, o bem, a quantidade, o preço e a validade. A revisão financeira zero tem os caixas observados e nenhum principal. O livro de compras conserva a autoridade sobre o dinheiro.
2. Entregue a continuação confirmada com `Contract::deliver`, identificando a operação de reserva e a de retirada. O coordenador extrai o `Voucher` imutável. A GPU vincula os dois recibos à mesma oferta, versão e pessoa. Exige reserva após o acordo ou no mesmo segundo, retirada posterior bem-sucedida, porção recebida ou já consumida, crédito pelo valor integral ainda aberto e vencimento idêntico. As três contas precisam estar livres de bloqueios e conservar a soma observada.
3. No sucesso, a revisão 1 cria simultaneamente o direito do vendedor e a obrigação do comprador, preservando o segundo da entrega. O coordenador arquiva o livro de compra e retira sua via de quitação. A continuação passa a ser o único dono dos três saldos. A API recebe o livro por valor. A aplicação deve garantir uma única transferência por venda e ramo, inclusive quando guarda cópias para bifurcar ou se recuperar de uma falha.
4. Registre operações posteriores com `Contract::post`. A GPU confere identidade do titular, ID local, revisão financeira e instante antes de publicar. Cada comando novo confirmado fecha um segundo estritamente posterior e incrementa a revisão. O recibo guarda o estado resultante daquele passo. Repetir o mesmo comando integral devolve esse recibo, mesmo depois de outros lançamentos ou de reabrir o diário. Trocar um campo sob o mesmo ID é conflito de identidade.

## Pagamento, atraso e prazo novo

O vencimento admite pagamento até o próprio segundo final. A GPU avalia a mora no primeiro segundo posterior com principal aberto, antes de aplicar qualquer pagamento ou prorrogação tardia. Mesmo se o relógio saltar vários segundos, `first_late` guarda o primeiro segundo da mora. A situação corrente e a história são independentes.

| Operação | Efeito e condição |
| --- | --- |
| `Pay` | O devedor paga de uma moeda até o principal restante. A transferência reduz os dois lados pelo mesmo valor. |
| `Decide` | No vencimento ou depois, a GPU escolhe quitar tudo se a parte disponível após os compromissos protegidos cobrir o saldo. Caso contrário, preserva o caixa e registra adiamento. |
| `Wage` | O empregador transfere ao devedor um salário confirmado pela integração de trabalho. A origem é a conta de folha do próprio livro. |
| `Extend` | O credor submete um novo acordo mutuamente ouvido no segundo do comando. A GPU exige a revisão financeira aberta, as mesmas partes, conta, produto e quantidade, o saldo exato e um prazo posterior. |
| `Review` | Credor ou devedor fecha um instante e verifica a mora sem movimentar moedas. |

Os controles seguem a [contabilidade bilateral da vila](<village-credit.md>). A GPU soma os três caixas em 64 bits e verifica a igualdade entre direito e dívida depois de cada operação. Valores individuais e datas cabem em 32 bits sem sinal. O último segundo representável fica reservado para a verificação de mora. Os salários precisam de autorização externa à operação de crédito. O coordenador de FUT-16 deve vincular cada lançamento ao fato de trabalho confirmado pelo motor, entregar a mesma política de saldo protegido aos dois ramos e manter uma única decisão por comando.

## O que cada pessoa percebe

A [opinião](<../../crates/engine/src/loans/opinion.rs>) recebe só a perspectiva privada. A chave reúne observador, avaliado e proposição percebida. Em FUT-12, o coordenador encaminha cada mudança observável da crença local uma vez, com o segundo de recebimento. O livro, o saldo do devedor, a situação de outras pessoas e a fonte oculta do relato ficam fora dessa mensagem. O coordenador deve encaminhar somente evidências recebidas e escolhas pessoais autorizadas. A repetição exata tem variação zero.

O ensaio conserva a confiança estável recebida na abertura. O acumulador soma essa confiança a uma contribuição ativa. Substituir a contribuição aplica somente a diferença entre os valores. A exibição vai de −10.000 a 10.000. A GPU calcula dois perfis paralelos para a próxima consulta. A regra de disposição do [piloto](<../../kernels/src/history/trade.rs>) aceita uma nova solicitação acima de −3.000 e recusa no limiar ou abaixo. A disposição para negociar ainda depende de proposta, aceites e validação econômica para criar outra obrigação.

| Evidência pessoal | Perfil do piloto | Perfil revisável |
| --- | --- | --- |
| Sem informação ou retirada do apoio | 0 | 0 |
| Cumprimento no prazo | +1.000 | +1.000 |
| Atraso conhecido | −3.000 | −1.200 |
| Justificativa recebida | −3.000 | −300 |
| Reparação percebida pelo ofendido | −3.000 | +500 |
| Escolha de perdoar | Conserva a parcela anterior | Conserva a parcela anterior |

Esses coeficientes são hipóteses do perfil local. A comparação controla o efeito de revisar uma notícia sem somar penalidades dos dois perfis. Como nas [relações dirigidas](<village-relationships.md>), só o credor que percebeu a ofensa pode registrar o próprio perdão ou reconhecer reparação. O perdão é pessoal. A reparação percebida encerra a dívida moral. A lembrança do dano permanece. Nenhuma dessas observações quita dinheiro ou altera o prazo. A liquidação financeira também não informa automaticamente terceiros.

## Continuação e limites

O programa 11 de HCS1 usa 64 palavras de cabeçalho e 20 por operação, com até 64 operações por diário e uma posição temporária para verificar reenvio. Os IDs são consecutivos a partir de 1 em cada diário. A versão atual exige um único comando financeiro por instante. A ordem de recebimento privada admite vários atos no mesmo segundo. Cada julgamento cobre uma proposição e uma direção. O exemplo usa uma venda sem encargos, juros ou contas coletivas.

O [diário HCF1](<../../crates/engine/src/loans/wire.rs>) começa pela assinatura de formato e conserva entradas em palavras de 32 bits com o byte menos significativo primeiro. Termina com a soma de verificação de 64 bits do diário nativo contra dano acidental. O modo distingue o histórico privado de opinião do financeiro. O coordenador protege autenticidade, cópias, ramo e gravação durável. Reabrir confere o formato, reexecuta a história na GPU e [valida os vínculos](<../../crates/engine/src/loans/reply.rs>) dos recibos devolvidos.

Execute `cargo test --frozen -p hermeneutic-core --lib loans::` para os [vetores de transporte](<../../crates/engine/src/loans/tests.rs>). O [consumidor](<../../crates/engine/examples/check_loans.rs>) inclui duas conversas, compra, retirada, oferta e pagamento. O [plano de coleta](<../../scripts/metal/plans/loans.py>) usa um despacho de geografia e 69 de sociedade por largura, uma linha por chamada. Em revisão técnica limpa e sob [supervisão Metal](<native-metal.md#execução-local>), use `bash scripts/metal/qualify.sh loans DIRETORIO_NOVO SHA_BASE` e confira com `python3 -B scripts/metal/record.py loans DIRETORIO_NOVO`.
