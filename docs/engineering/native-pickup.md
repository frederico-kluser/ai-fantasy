# Compra, retirada e consumo na GPU

## Plano de teste antes da implementação

O consumidor público `check_pickup` compara os mesmos casos nas larguras
64, 128 e 256. Os valores congelados abaixo definem o aceite.

1. **T1, últimas reservas.** Obter permissões com objetivo e agenda.
   Disputar o último pão com dois compradores, inverter as entradas e
   conferir os três caixas. Com mais pão, disputar o último par de moedas
   da mesma conta. Vencer uma reserva sem gastar nem alimentar.
2. **T2, custódia.** Conferir uma unidade e quinze moedas após cada passo.
   Com cinco e dez antes da compra a dois, pagar deixa três e doze.
   Salvar, bloquear a porta, reabrir, reagendar e retirar uma única vez.
   Somente comer reduz a fome em 1.200 pontos. Conferir a fração.
3. **T3, compensação.** Disputar cancelamento e retirada no mesmo segundo,
   alternar o vencedor e exigir um desfecho terminal. Sem autorização ou
   saldo do vendedor, conservar custódia e direito sem devolução parcial.
4. **Crédito e limites.** Verificar fiado, prazo, quitação e recusa de
   pagamento repetido. Testar preço zero, titular e versão incorretos,
   expiração, ID repetido, relógio fechado e diário corrompido.
5. **Transporte.** Exercitar offline formas, códigos e referências das
   mensagens e a integridade do diário com vetores fixos.

## Um dono por lote

A [API Rust](<../../crates/engine/src/pickup.rs>) abre uma oferta de uma versão e de um vendedor, com duas a dezesseis contas distintas. O titular identifica também a sua conta. A quantidade por compra é uma porção. A oferta identifica a raiz do lote e o ID da reserva identifica a unidade separada. O preço inteiro vai de 1 a 10.000. O ensaio separa a custódia do direito de retirada, seguindo a contabilidade dos [lotes](<../../kernels/src/inventory/lots.rs>) e os bloqueios do [livro de mercado](<../../kernels/src/market/ledger.rs>).

O coordenador preserva a autenticidade das entradas. Entrega permissões de compra de [FUT-07](<native-goals.md>), termos previamente aceitos, observações físicas, autorizações e resoluções da [agenda](<native-agenda.md>) do mesmo ramo. Agrupa em um único `Ledger::advance` as operações que concorrem no mesmo segundo. Um lote vazio também permite fechar o intervalo e liberar reservas vencidas. O conjunto de contas deve ter um só livro ativo. Ao bifurcar, o coordenador mantém cada continuação isolada.

O [kernel](<../../kernels/src/society/pickup.rs>) de programa 8 ordena as operações por segundo, titular e ID crescente. Para cada operação a GPU conta as chaves anteriores na entrada imutável e escreve uma referência na posição calculada. O ensaio inclui uma única reserva, uma conta ausente e duas reservas concorrentes em ordens opostas. Fase, recurso e prioridade são comuns no lote. A emissão de um direito e a ação que dele depende ocupam segundos distintos. Uma operação sem autorização não consome a unidade disputada. A primeira transição elegível em uma disputa entre retirada e estorno impede a outra. Cada pedido recebe o seu resultado original, inclusive o perdedor.

## O que muda em cada operação

| Operação | Efeito confirmado na GPU |
| --- | --- |
| `Reserve` | Confere o titular e a permissão de compra, incluindo objetivo, revisão, lugar, preço, janela e conclusão do atendimento. Separa uma unidade e congela o preço dentro do saldo, ou registra o acordo de fiado. |
| `Pay` | Até o último segundo inclusivo, descongela e transfere o preço. No fiado, registra o principal integral sem criar dinheiro. Move o pão para a custódia e emite o evento local. |
| Vencimento | No segundo seguinte ao prazo, a reserva em aberto libera dinheiro e pão. O recibo `Expired` permite ao coordenador pedir nova avaliação do objetivo. |
| `Collect` | Confere o evento, a concessão, o lugar e o acesso. A unidade passa ao inventário do titular. Se a porta estiver fechada, a compra continua em custódia no estado `Blocked`. |
| `Retry` | Após bloqueio, emite novo evento preservando o pagamento. Uma resposta do evento antigo perde a validade. |
| `Cancel` | Antes da retirada, exige autorização do vendedor. Devolve o dinheiro ou anula o principal junto com a liberação da porção. Com caixa insuficiente emite `RefundFunds` e mantém o direito. |
| `Eat` | Move uma unidade da posse para o consumo. Aplica o efeito de 1.200 pontos com piso zero, em unidades de 1/3.600 de ponto. |
| `Repay` | Após a retirada, transfere o principal inteiro uma vez, mesmo que o comprador já tenha comido. |
| `Send` | Registra uma despesa autorizada entre duas contas do livro. Só pode gastar o saldo livre. |

O primeiro evento de retirada e cada nova tentativa duram um segundo a partir da emissão. O ID tem nos 32 bits altos o ID da operação de pagamento ou de nova tentativa. Os bits baixos valem `0x80000000`. A fase é 5, com recurso e prioridade zero. O coordenador reserva esses IDs na agenda e conserva o sorteio no relógio. Uma chegada tardia pode informar o estado físico em um segundo posterior ao vencimento, após fechar os instantes intermediários. A tentativa de retirada aceita a resolução exata pendente e preserva o direito em caso de recusa. A extensão física de FUT-13 vincula cada execução delegada ao ramo e à revisão de emissão.

A GPU verifica em acumulador de 64 bits que os caixas somam o valor inicial e que cada bloqueio cabe no respectivo caixa. Também verifica a soma das quantidades livres, reservadas, em custódia, transportadas e consumidas. Uma falha de capacidade, de aritmética, de referência obrigatória ou de identidade repetida interrompe a publicação inteira. O código de recusa distingue o reenvio com ID repetido de uma nova tentativa inelegível com ID próprio. Para consultar o resultado anterior, use `Ledger::receipt`.

## Crédito e continuidade

A versão inicial usa o [fiado da PoC](<../../kernels/src/history/trade.rs>) com vencimento pactuado após a validade da reserva. O fiado pode substituir o desembolso de uma compra autorizada. A regra de planejamento de FUT-07 continua exigindo meios disponíveis para obter essa permissão. O livro conserva a fome inicial e aplica apenas o efeito das porções efetivamente consumidas. O avanço das necessidades pelo tempo decorrido pertence ao relógio corporal da integração.

Para FUT-09, cada recibo da tentativa de reserva conserva objetivo, versão, oferta, cotação e termos. Os recibos posteriores apontam para a reserva. O coordenador protege o livro privado e transmite ao domínio de conhecimento apenas as observações autorizadas.

Para FUT-11, `Ledger::voucher(reserva, retirada)` copia dois recibos identificados e os termos de uma mesma raiz confirmada. A GPU receptora verificará se os dois resultados são `Applied`, a reserva pactuou crédito, a retirada corresponde à reserva e ao titular, a unidade foi entregue e o principal integral continua aberto. O comprovante informa o preço, o comprador, o vendedor, as contas, os IDs, o segundo da entrega, o prazo e o corte. A integração precisa retirar a via de quitação da PoC para essa venda no ato de transferência ao novo dono único. Obter uma cópia para leitura preserva a autoridade original.

## Formato, limites e reprodução

O diário privado `HCP1` guarda apenas os dados de entrada na ordem publicada pela GPU. Depois da assinatura de formato vêm as palavras de 32 bits em ordem de bytes menos significativo primeiro e a soma de verificação de 64 bits do diário nativo. Essa verificação detecta danos acidentais. Autenticidade, ramo, continuidade do relógio e gravação durável ficam a cargo do coordenador. A [leitura](<../../crates/engine/src/pickup/input.rs>) valida a forma antes de submeter um replay integral. A [decodificação](<../../crates/engine/src/pickup/reply.rs>) confere limites, posições dos registros e códigos da resposta.

A entrada HCS1 ocupa 12 palavras de cabeçalho, quatro por conta e vinte por operação. Há até 64 operações, incluindo tentativas recusadas. Com dezesseis contas o máximo é 1.356 palavras. A resposta usa cinco contadores, cinco palavras por conta e sete por operação. Cada instante cabe em 32 bits sem sinal. Este ensaio qualifica um balcão de retirada local e uma revisão de oferta, sem rotação automática de diários ou integração entre livros.

Os [testes offline](<../../crates/engine/src/pickup/tests.rs>) rodam com `cargo test --frozen -p hermeneutic-core --lib pickup::`. O [consumidor](<../../crates/engine/examples/check_pickup.rs>) gera três permissões de serviço em segundos diferentes e disputa as reservas em um só lote. O [plano físico](<../../scripts/metal/plans/pickup.py>) inclui por largura três despachos de geografia e 62 de sociedade, uma linha por despacho. Em uma revisão técnica limpa, siga o [procedimento Metal](<native-metal.md#execução-local>) sob supervisão com `bash scripts/metal/qualify.sh pickup DIRETORIO_NOVO SHA_BASE` e `python3 -B scripts/metal/record.py pickup DIRETORIO_NOVO`.
