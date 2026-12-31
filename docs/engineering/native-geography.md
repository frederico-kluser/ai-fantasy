# MAP-02 • Geração e viagem

## Plano de testes

1. **T1** — Repetir a geração por semente e conferir o vetor fixo, a variação
   da semente, os limites e a reimportação das mesmas tabelas.
2. **T2** — Preservar os dados importados, inclusive IDs esparsos, e obter o
   menor custo mesmo em empates e tabelas permutadas. Conferir trânsito e
   chegada no relógio de RIT-01.
3. **T3** — Recusar desconexão, prazo irrepresentável, formato e capacidade
   inválidos sem publicar viagem. Verificar os limites de despacho e a
   independência das linhas nas três larguras.

## Mapa e relógio

A [ficha MAP-02](<society-dag.md#map-02>) usa o [contrato de importação](<world-map.md>).
O método `LocalGpu::generate_map` recebe uma semente de 64 bits, a quantidade de
locais, o cenário e a largura de bloco. O valor `GeneratedMap` possui as tabelas.
Sua visão `view()` e a saída de `WorldMap::import` têm o mesmo tipo. O jogo pode
conservar o mapa original enquanto avança o tempo. O cenário mantém a população
pedida e o indicador de crise para [MAP-03](<society-dag.md#map-03>).

`LocalGpu::route` recebe essa visão, o par de IDs de origem e destino, o instante
de partida em segundos e a largura. O resultado inclui os IDs das rotas na
ordem de passagem e o prazo de chegada. A aplicação conserva o itinerário junto
ao ID único que passar a `Itinerary::event`. O [relógio](<native-timeline.md>)
aceita esse evento independente, de fase, prioridade e recurso zero.
A chegada pertence ao instante de vencimento. O jogo continua responsável pelo
movimento físico e pelo [retorno da ação](<../../crates/engine/src/game.rs>).

```rust
use hermeneutic_core::{LocalGpu, clock::Clock, world_map::Scenario};

fn viajar(gpu: &LocalGpu) {
    let pedido = Scenario { population: 100, crisis: true };
    let mapa = gpu.generate_map(0, 2, pedido, 64).unwrap();
    let ida = gpu.route(mapa.view(), [0, 1], 10, 64).unwrap();
    assert_eq!(ida.arrival, 116);
    let agenda = Clock {
        now: 10, seed: 5, cursor: 0, events: vec![ida.event(91, 42)],
    };
    let pausa = gpu.advance_clock(&agenda, 115, 64).unwrap();
    assert_eq!(pausa.active, [91]);
    let fim = gpu.advance_clock(&pausa.clock, ida.arrival, 64).unwrap();
    assert_eq!(fim.resolved[0].event.id, 91);
}
```

## Geração e seleção na GPU

Cada linha do [kernel Rust](<../../kernels/src/history/geography.rs>) gera entre 1
e 16 locais de IDs consecutivos a partir de zero. Cada um tem uma construção
de mesmo ID com capacidade para 8 a 15 pessoas. Para cada novo local de ID
`i > 0`, a GPU escolhe um local anterior, cria a rota de ida e a de volta e
atribui de 30 a 541 segundos a cada sentido. A árvore resultante é conexa.
Mapas importados também admitem ciclos, ruas de sentido único, rotas paralelas,
ilhas e IDs esparsos, inclusive zero e o maior `u32`.

A chave de Philox é a semente do mapa. O contador `[i - 1, 0, 0, 0]` fornece
quatro palavras. Os 32 bits altos do produto da primeira por `i` escolhem o local
anterior. Os três bits baixos da segunda determinam a capacidade acima de oito.
Os nove bits baixos das duas últimas dão os acréscimos acima de 30 segundos.
A primeira construção usa os três bits baixos da primeira palavra do contador
zero. Esses endereços independem do cursor da agenda.

Para viajar, a [biblioteca](<../../crates/engine/src/world_map/travel.rs>)
converte IDs de locais em índices nas tabelas originais. Preserva os IDs de
rotas e só envia a parte geográfica necessária ao cálculo. Cada linha aceita
até 16 locais e 32 rotas. A GPU aplica Bellman-Ford a partir do destino,
propagando os menores custos aos antecessores. Como os custos são positivos,
bastam até 15 passagens. O desempate escolhe a sequência lexicograficamente
menor de IDs de rota. Origem igual ao destino produz um caminho vazio com
chegada imediata.

A GPU distingue os locais alcançáveis daqueles com custo representável.
Uma alternativa cujo tempo excede `u64` pode coexistir com um caminho válido.
O maior `u64` é um prazo aceito. Os rótulos temporários ficam na saída privativa
da linha, com três palavras por local. A publicação compacta o resultado e zera
a sobra. A recusa zera a área usada e devolve o motivo sem itinerário.

## Formato de Geography

O código 15 de [History](<native-rules.md>) usa palavras de 32 bits.
Cada par de 64 bits começa com a palavra baixa.

| Operação | Palavras |
| --- | --- |
| Gerar | 0, semente de 64 bits, quantidade de locais |
| Mapa gerado | 0, quantidade e IDs dos locais, quantidade e triplas de construções, quantidade e quíntuplas de rotas |
| Construção | ID, local, capacidade |
| Rota | ID, origem, destino, segundos de 64 bits |
| Viajar | 1, origem, destino, partida de 64 bits, quantidade de locais, quantidade e quíntuplas de rotas |
| Viagem calculada | 1, partida e chegada de 64 bits, IDs de rota até o final da resposta |

Os locais na consulta de viagem usam índices de base zero. A API tipada recusa
um ID ausente com `UnknownPlace` e tabelas grandes demais com `Shape`. A GPU
devolve `Missing` para destino inalcançável ou índice inexistente, `Range` para
tempo excedido, duração zero ou ausência de locais, `Capacity` para excedentes,
`Duplicate` para ID de rota repetido e `Invalid` para uma tabela truncada.
A biblioteca confere formato, referências e continuidade sem calcular caminhos.

## Reprodução

Com o [perfil Metal](<native-metal.md#execução-local>) e os limites atendidos,
execute em sequência. O [consumidor](<../../crates/engine/examples/check_routes.rs>)
verifica os três tamanhos de bloco e os [controles de lote](<../../crates/engine/examples/check_routes/batch.rs>).
O corpus de [história](<../../eval/native/history.txt>) inclui a geração de dois
locais com semente zero, um caminho mínimo de dois trechos e duas recusas.

```bash
bash kernels/metal/check.sh
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_routes
target/release/examples/check_routes target/release/hc-guard
```
