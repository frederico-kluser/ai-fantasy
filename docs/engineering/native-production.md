# Produção de alimentos e pagamento de uma jornada

[MER-01](<society-dag.md#mer-01>) fecha uma jornada em um posto de trabalho. A GPU registra em conjunto os insumos gastos, as porções produzidas e a transferência do salário. O [exemplo físico](<../../crates/engine/examples/check_production.rs>) usa o estoque da [ocupação](<native-occupation.md>) e eventos do [relógio](<native-timeline.md>).

## Plano de testes

1. **T1** · Ocupar a vila com 100 moradores e 105 porções. Das cinco porções que sobraram na fonte, chegar a nove ao produzir quatro. Conferir o gasto de três insumos por porção e a passagem de um instante além de 32 bits.
2. **T2** · Trabalhar 120 segundos. Comparar duas e quatro porções no mesmo intervalo, ambas com salário de 240. Emendar outro turno de 60 segundos. Recusar pagamento antecipado, disputa perdida, ator trocado, jornada incompleta e reaplicação.
3. **T3** · Pedir 12 insumos com apenas 11 em estoque e preservar todos os saldos. Repetir com a quantidade certa, testar caixa insuficiente e conferir os limites aritméticos.

## Como fechar o turno

Na [API de produção](<../../crates/engine/src/production.rs>), `Workshop` guarda a revisão, a hora da última liquidação, o estoque de um insumo, o alimento disponível e o caixa da oficina. Para iniciar na fonte de uma vila pronta, use `occupation.supply.place` e `occupation.remaining`. As porções já distribuídas às casas ficam fora da oficina.

Monte um `Shift` com a revisão da reserva, a conta do trabalhador, as condições combinadas e a `Resolution` do evento de trabalho. Passe o instante do corte em segundos inteiros. A integração identifica qual evento corresponde ao turno. Reserve a fase `production::WORK_PHASE` (1) para jornadas. Use o identificador do local da oficina em `event.resource`. A API recusa uma fase de viagem ou o recurso de outra oficina com `Error::Shape` antes da submissão. O recurso zero é independente no relógio. Se o local tiver ID zero, serialize as reservas na origem. A GPU confere se o evento foi concedido ao titular da conta e se já terminou.

```rust
use hermeneutic_core::{
    LocalGpu, clock::{Clock, Resolution},
    production::{Production, ProductionError, Shift, Worker, Workshop},
};

fn fechar(
    gpu: &LocalGpu,
    oficina: Workshop,
    pessoa: Worker,
    trabalho: Resolution,
    corte: &Clock,
) -> Result<Production, ProductionError> {
    let turno = Shift {
        revision: oficina.revision,
        worker: pessoa,
        work: trabalho,
        seconds_per_portion: 30,
        inputs_per_portion: 3,
        wage_per_second: 2,
    };
    gpu.produce(oficina, turno, corte.now, 64)
}
```

O exemplo supõe uma única reserva para a revisão corrente. Se a agenda guardar várias propostas, conserve a revisão usada na reserva de cada uma até o fechamento. Em caso de sucesso, publique juntos `Production.workshop` e `Production.worker`. A oficina avança uma revisão e registra o prazo do evento em `closed_at`. A mesma proposta fica desatualizada e um intervalo que se sobreponha ao último encerramento também é recusado. O turno seguinte pode começar exatamente no fim do anterior.

Cada linha recebe um estado independente. O consumidor serializa as liquidações da mesma oficina ou da mesma conta. Reenviar cópias de um estado antigo reproduz uma simulação daquele estado. A API não mantém um livro global nem autentica a origem de uma resolução fornecida pelo jogo.

## Cálculo e recusas

A duração é o prazo do evento menos o início. A jornada precisa durar um número inteiro positivo de ciclos. Por exemplo, um período de 31 segundos em 120 segundos resulta em recusa do turno inteiro. O motor não arredonda a produção nem paga uma fração. Cada ciclo consome o custo de uma porção. O salário usa os segundos de trabalho, mesmo que mude o rendimento por ciclo. As taxas são positivas e os saldos e movimentos são inteiros sem sinal de 32 bits.

| Situação | Resultado da GPU |
| --- | --- |
| Revisão antiga ou ator diferente do titular | `Conflict` |
| Evento sem concessão | `Denied` |
| Turno sobreposto, vazio, invertido, futuro ou fracionário | `Time` |
| Estoque de insumo insuficiente | `Missing` |
| Caixa insuficiente para o salário integral | `Funds` |
| Taxa nula ou estouro da duração, custo, salário, saldo ou revisão | `Range` |
| Pedido truncado ou com campos a mais | `Invalid` |

Em uma recusa, a GPU não publica valores. O chamador conserva os dois saldos, a revisão e os estoques anteriores. A ficha cobre produção e pagamento imediatos. Venda, crédito e consumo pertencem a [MER-02](<society-dag.md#mer-02>).

## Interrupção antes da publicação

No M1 o supervisor mede a memória também antes de liberar a resposta. O comando pode ter terminado no dispositivo e o processo ainda aguardar essa última autorização. Se a amostra falhar por pressão de memória e o filho sair porque perdeu o canal, o driver conserva `Pressure`. A API de produção entrega `Transport(Worker)` e nenhum saldo. O consumidor deve manter os valores da revisão anterior. A mesma proteção vale para as operações que precedem o turno, como a ocupação e o avanço do relógio.

## Formato e reprodução

[Production](<../../kernels/src/history/production.rs>) é a regra 18 da família History. Cada entrada tem 23 palavras e cada sucesso tem 15. Os instantes e o ID do evento usam duas palavras de 32 bits, parte baixa primeiro. Os demais campos usam uma palavra.

| Bloco | Campos em ordem |
| --- | --- |
| Estado inicial e final | Revisão, último encerramento, local, porções disponíveis, insumos, caixa da oficina, ID do trabalhador, saldo pessoal |
| Depois do estado inicial | Revisão da reserva, ID do evento, ator, concessão 0 ou 1, início, prazo, instante atual, segundos por porção, insumos por porção, salário por segundo |
| Depois do estado final | ID do evento, segundos pagos, porções produzidas, insumos consumidos, salário transferido |

O host confere o formato, as identidades e as igualdades do recibo. Uma resposta inconsistente causa `Error::Reply`. Os [vetores de referência](<../../eval/native/history.txt>) incluem um sucesso e duas recusas. O consumidor usa as larguras 64, 128 e 256 e testa lotes de 1, 31, 32, 33 e 1.025 linhas, com IDs distintos e falhas isoladas. Para a prova física, aplique o [protocolo por perfil](<multiplatform-qualification.md>) e execute apenas uma carga supervisionada por vez.

```bash
cargo test --frozen -p hermeneutic-core --lib production
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_production
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_production" "$target_dir/release/hc-guard"
```
