# Venda da última porção

Em [MER-02](<society-dag.md#mer-02>), duas pessoas com fome tentam comprar a mesma porção. O [relógio](<native-timeline.md>) decide a disputa. A [regra de comércio](<../../kernels/src/history/trade.rs>) transfere a porção, registra a forma de pagamento e só reduz a fome quando o titular come. A [API Rust](<../../crates/engine/src/trade.rs>) recebe o estoque e os saldos de [MER-01](<native-production.md>).

## Plano de testes

1. **T1** · Produzir uma porção. Permutar os lances de dois moradores, conferir o mesmo vencedor e recusar o perdedor, estoque vazio e revisão antiga. Verificar o próximo plano de quem ficou sem comida.
2. **T2** · Conferir débito e crédito iguais na compra à vista. No fiado, emitir a dívida sem mover dinheiro. Tentar pagar sem fundos, ganhar outro salário, quitar com atraso e recusar novo pagamento.
3. **T3** · Consumir em ato próprio. Preservar o resto de fome, a dívida e os demais dados do morador. Recusar outro titular e o segundo consumo. Conferir a saturação em zero e recusas intercaladas em cinco tamanhos de lote.

## Como usar a biblioteca

1. Reserve um balcão por local da oficina. Cada pedido é um evento do mesmo relógio. Use o par `(phase, resource)` de `sale_slot(place)` para todos os interessados no local. Isso mantém a disputa exclusiva inclusive no local zero, pois o relógio trata o recurso zero como independente. Reserve a fase 2 para os locais positivos e a fase 3 com recurso 1 para o local zero.
2. Informe a `Order` a revisão observada, o comprador, a [intenção privada](<native-planning.md>) de procurar comida ali, a resolução do lance, o preço positivo e os termos aceitos. O instante do plano deve coincidir com o prazo do lance. `LocalGpu::buy` aceita apenas a concessão do titular com `SeekFood`. Um pedido de ajuda por si só não autoriza a venda. Na falta de fundos, a compra à vista falha. A autorização de fiado é uma entrada própria.
3. Guarde o `Trade` publicado. A oficina perde uma porção e o comprador passa a segurá-la. Em `Terms::Cash` o saldo pessoal diminui e o caixa aumenta pelo preço. Em `Terms::Credit { due }` o preço inteiro fica em `sale.debt()`, com prazo futuro e `paid_at() == None`. Cada venda ou pagamento confirmado avança a revisão da oficina e ocupa o balcão naquele segundo. Agende a operação seguinte depois de `workshop.closed_at`.
4. Avance o [morador](<native-resident.md>) até o instante em que comeu. `Activity::Meal` representa o tempo da refeição. `LocalGpu::consume` exige o recibo da porção e o estado do titular. Guarde o novo morador e substitua `trade.sale` por `meal.sale`. O desconto é de 1.200 pontos, pelo [perfil doméstico](<../../packages/engine/src/village/needs-book.ts>). O resto em 1/3.600 de ponto permanece até a saturação em zero. O consumo não altera os saldos nem a dívida.
5. Para quitar, passe a `LocalGpu::repay` o recibo mais recente, as contas atuais da oficina e do comprador no mesmo `Trade` e o instante do pagamento. Atualize essas contas com os resultados de jornadas posteriores. A transferência integral conserva a quantidade de porções. Compare `paid_at()` e `due()` para distinguir pagamento pontual, atraso e dívida em aberto. Os dois instantes continuam disponíveis depois da quitação. O vencimento por si só não movimenta dinheiro.

O coordenador conserva a versão vigente de cada conta, recibo e morador no ramo. Agrupe todas as propostas simultâneas antes de avançar o relógio. Preserve os fatos na ordem de confirmação, com o identificador do evento ganhador, o local credor, o titular e os instantes. Reenviar um recibo já consumido ou pago para o mesmo ato resulta em `Duplicate`. Executar sobre cópias antigas simula outra continuação. A biblioteca não mantém um registro global de cópias e não autentica a origem dos dados. O estado completo do morador pertence ao responsável pela simulação. Quem soube da dívida e como reage é matéria de [FAL-03](<society-dag.md#fal-03>).

## Exemplo com duas continuações

O [consumidor](<../../crates/engine/examples/check_trade.rs>) ocupa uma vila de 100 pessoas com sete porções já distribuídas. Os moradores 7 e 8 começam sem porção. O 7 trabalha 120 segundos e ganha 240. A oficina recebe uma porção. Às seis horas, ambos decidem procurar comida. Com a mesma prioridade, o 7 ganha pela ordem estável do relógio. A tabela mostra duas continuações independentes desse corte.

| Corte | Saldo do 7 | Caixa | Porções na oficina | Dívida |
| --- | --- | --- | --- | --- |
| Após a primeira jornada | 250 | 260 | 1 | 0 |
| Alternativa à vista por 10 | 240 | 270 | 0 | 0 |
| Alternativa a crédito por 300 | 250 | 260 | 0 | 300 |
| Após comer no fiado | 250 | 260 | 0 | 300 |
| Após nova jornada | 490 | 20 | 1 | 300 |
| Nove segundos após o vencimento, ao quitar | 190 | 320 | 1 | 0 |

A fome de ambos chega a 1.500 pontos e 250/3.600 de ponto. Após o consumo, o 7 tem 300 pontos e o mesmo resto. Seu próximo plano é esperar. O 8 continua com fome e procura comida. A soma dos dois saldos da tabela permanece em 510.

## Formato e recusas

A regra `Trade` tem etiqueta 24 na família History. A primeira palavra de cada pedido e resposta identifica a operação. Os campos são palavras de 32 bits, exceto IDs de evento e instantes de 64 bits, parte baixa primeiro. Valores monetários usam unidades inteiras sem sinal.

| Operação | Pedido em ordem | Resposta de sucesso |
| --- | --- | --- |
| 0 à vista ou 1 a crédito | Operação, contas, evento, preço, instante, vencimento, revisão observada, ator do lance, concessão, ator do plano, instante do plano, local do plano, intenção | Operação, contas atualizadas, evento, preço, vencimento, valor transferido, dívida |
| 2 quitar | Operação, contas, evento, preço, instante, vencimento, local credor, titular, instante da venda, último instante do recibo, dívida | Mesmo formato da venda |
| 3 consumir | Operação, evento, titular, último instante do recibo, porção em mãos, ator, instante, fome e resto | Operação, evento, titular, instante, zero porções em mãos, fome e resto |

As contas têm nove palavras em ordem de revisão, último fechamento, local, porções, insumos, caixa, comprador e saldo pessoal. O vencimento é zero na venda à vista. Os indicadores de concessão e de posse usam 0 ou 1. Uma recusa da GPU não publica valores. Preserve todo o estado anterior.

| Motivo | Exemplos de recusa |
| --- | --- |
| `Denied` | O lance perdeu, a intenção é outra ou alguém tentou comer a porção do titular |
| `Conflict` | Revisão antiga, credor ou titular divergente |
| `Time` | Instante fora de ordem, prazo inicial já vencido ou plano de outro instante |
| `Missing`, `Funds` | Estoque vazio ou saldo insuficiente |
| `Duplicate` | A porção já foi consumida ou a dívida já foi quitada |
| `Range`, `Invalid` | Estouro, preço zero, indicador fora da faixa ou pedido truncado |

O host rejeita uma resolução de outra fase ou recurso e um morador sem inicialização com `Error::Shape`. A [validação do transporte](<../../crates/engine/src/trade/wire.rs>) confere identidades, datas, saldos e estrutura do recibo antes de publicá-lo. Em caso de falha, nenhuma atualização parcial é entregue.

## Reprodução

Os [vetores fixos](<../../eval/native/history.txt>) cobrem uma venda à vista, uma disputa perdida e um consumo repetido. O [lote de controle](<../../crates/engine/examples/check_trade/batch.rs>) combina as quatro operações com linhas recusadas. Use uma carga supervisionada por vez, conforme o [protocolo de qualificação](<multiplatform-qualification.md>).

```bash
cargo test --frozen -p hermeneutic-core --lib trade
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_trade
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_trade" "$target_dir/release/hc-guard"
```
