# Relógio de eventos na GPU

[Objetivo de RIT-01](<society-dag.md#rit-01>) · [Contrato da sociedade](<../architecture/adr/0097-living-society.md>)

## Plano de teste

1. Permutar a entrada mantendo o mesmo estado inicial. Exigir a mesma ordem e o mesmo vencedor para um recurso exclusivo, inclusive com empate de prioridade e ator. Alterar instante, recurso ou fase para comprovar a independência entre grupos.
2. Interromper uma viagem após a partida. Exigir a identificação da ação ativa, o prazo original e o sorteio seguinte preservado até o vencimento. Um mês vazio requer um único envio.
3. Comparar avanço direto e dividido. Concatenar as decisões e comparar estado, cursor e próximo bloco de sorteios. Verificar vencimento no corte, repetição do corte, alta de 32 bits e recusa de retrocesso, duplicação, excesso de capacidade, intervalo inválido e estouro do cursor.

## Uso pela aplicação

`LocalGpu::advance_clock` avança uma agenda de eventos já definidos até o segundo pedido. A aplicação mantém o valor de `Tick::clock` para continuar. `active` lista as ações em andamento nesse corte. `resolved` contém as decisões do trecho. `next` permite comparar a continuação sem consumir um sorteio.

```rust
use hermeneutic_core::{LocalGpu, clock::{Clock, ClockError, Event}};

fn viagem(gpu: &LocalGpu) -> Result<(), ClockError> {
    let walk = Event {
        id: 41, actor: 43, phase: 1, resource: 0,
        priority: 1, start: 600, due: 690,
    };
    let start = Clock { now: 600, seed: 123, cursor: 0, events: vec![walk] };
    let pause = gpu.advance_clock(&start, 615, 64)?;
    assert_eq!(pause.active, [41]);
    assert!(pause.resolved.is_empty());
    let end = gpu.advance_clock(&pause.clock, 690, 64)?;
    assert_eq!(end.resolved[0].event, walk);
    assert_eq!(pause.next[0], end.resolved[0].draw);
    Ok(())
}
```

Para usar uma [caminhada pendente](<../../crates/engine/src/game.rs>), o jogo pode passar `key().id`, `actor()`, `departure()` e `expected_arrival()` nos campos `id`, `actor`, `start` e `due`. Deve manter um único contexto de ramo e revisão e garantir IDs exclusivos nessa agenda. Neste exemplo o motor recebe o prazo de 690. O cálculo da duração a partir dos caminhos pertence a MAP-02. Uma ação ativa não implica que o jogo já confirmou sua chegada. A integração física cabe a JOG-02.

## Ordem e disputa

A [regra da GPU](<../../kernels/src/history/timeline.rs>) atende os eventos pendentes com vencimento entre o instante atual e o destino, incluindo as duas pontas. Uma viagem iniciada no instante do corte já está ativa se o prazo ainda não venceu. Uma chegada ocorre uma única vez ao continuar com a agenda devolvida. O [diário de comandos](<native-journal.md>) conserva as decisões de cada trecho e permite reabrir uma pausa.

As chaves de ordenação são prazo, fase, recurso, prioridade decrescente, ator e ID. Em uma disputa pelo mesmo recurso não nulo no mesmo segundo e fase, ganha o primeiro. Os demais recebem a decisão de recusa. O recurso zero deixa os pedidos independentes. Essa disputa é por uma unidade exclusiva no instante. Reservas de intervalos, preços e saldos pertencem às regras de domínio. Uma disputa deve caber inteira na agenda. O chamador não pode dividir pedidos concorrentes entre linhas ou acrescentar novos concorrentes após fechar o instante.

Cada decisão, inclusive a perda de uma disputa, consome um bloco Philox4x32-10. A chave de 64 bits é dedicada ao fluxo do relógio. O contador tem as duas palavras do cursor e duas palavras zero. A primeira palavra do bloco vai para o recibo do evento. A leitura do próximo bloco e uma pausa sem vencimentos preservam o cursor. O cursor registra a posição da decisão na ordem canônica. Alterar os eventos anteriores pode alterar os sorteios posteriores desse fluxo.

A [API Rust](<../../crates/engine/src/clock.rs>) só empacota a chamada e valida o formato e a correspondência dos resultados. O relógio devolvido leva os eventos futuros e ativos na ordem da GPU. Não há laço por segundo. A seleção usa uma máscara local de posições já emitidas e no máximo 16 eventos em uma linha. O custo por agenda cresce com o quadrado do número de eventos. Esse limite de uma chamada não estabelece o tamanho máximo de uma vila.

## Formato e isolamento

A operação 14, `Timeline`, usa o lote `History`. Cada inteiro de 64 bits ocupa duas palavras de 32 bits, a menos significativa primeiro. Uma linha tem até 169 palavras de entrada e 201 de resposta além dos respectivos campos de transporte.

| Parte | Conteúdo |
| --- | --- |
| Entrada | instante atual, destino, chave e cursor de 64 bits, quantidade, eventos |
| Evento | ID de 64 bits, ator, fase, recurso, prioridade, início e prazo de 64 bits |
| Resposta | destino e cursor de 64 bits, quatro palavras do próximo bloco, quantidade, registros |
| Registro | evento, estado e primeira palavra do sorteio, zero quando pendente |
| Estado | 0 futuro, 1 em andamento, 2 concedido, 3 perdeu a disputa |

Cada thread lê uma única entrada imutável. A linha é o único destino dessa thread. A [interface de dispositivo](<../../kernels/src/device.rs>) verifica os limites de leitura e de gravação e a [verificação do lote](<../../crates/driver/src/device/probe/batch.rs>) confere guardas dos dois lados, eco das entradas, proprietário e marca de conclusão. Uma resposta corrompida invalida o transporte. Uma agenda inválida na GPU retorna a recusa daquela linha sem valores.

O relógio recusa destino anterior ao instante atual, início após o prazo e vencimentos no passado com `Time`. ID repetido produz `Duplicate` e estouro do cursor produz `Range`. A API tipada recusa o 17º evento com `Shape` antes do envio. A biblioteca verifica se o avanço do cursor corresponde ao número de decisões, inclusive as recusas por disputa. Se os valores divergirem ou a soma estourar, descarta toda a resposta. Na operação bruta, a GPU recusa uma tabela completa com mais de 16 eventos com `Capacity` e uma incompleta com `Invalid`.

## Reprodução

Com o [perfil de execução Metal](<native-metal.md#execução-local>) e margem disponível, executar em sequência. O [consumidor](<../../crates/engine/examples/check_clock.rs>) confere as três larguras de bloco. Os [vetores de referência](<../../eval/native/history.txt>) também entram em lotes mistos.

```bash
bash kernels/metal/check.sh
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_clock
target/release/examples/check_clock target/release/hc-guard
```

Para comparar os mesmos vetores com a RTX, siga a [coleta por perfil](<native-clock-profiles.md>).
