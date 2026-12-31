# Ocupação da vila e escassez inicial

[MAP-03](<society-dag.md#map-03>) usa a mesma visão de [mapa](<world-map.md>) para uma vila gerada e para uma geografia fornecida pelo jogo. A API conserva a população pedida, mesmo quando o cenário é impossível. A ocupação e a distribuição inicial ficam em um resultado separado.

## Plano de testes

1. Ocupar casas em ordem estável, conferir a capacidade de cada uma e recuperar os dados originais. Inverter as tabelas de entrada e conferir as mesmas atribuições.
2. Pedir uma crise para 100 pessoas com 100 vagas e 60 porções. Conferir 100 moradores e a falta de 40 porções. Comparar com o pedido de abastecimento completo sobre a mesma geografia.
3. Recusar a publicação de uma ocupação parcial quando faltarem vagas ou faltar o caminho de volta. Distinguir as causas e conservar o estoque.

## Uso pelo jogo

O método `LocalGpu::occupy` recebe um `WorldMap`, uma fonte de alimento e a largura do bloco. Com um [mapa gerado](<native-geography.md>), passe `GeneratedMap::view()`. Em um mapa do jogo, passe a visão devolvida por `WorldMap::import`. O local da fonte tem um ID do próprio mapa.

```rust
use hermeneutic_core::{LocalGpu, world_map::{FoodSupply, Occupation, RouteError, WorldMap}};

fn preparar(gpu: &LocalGpu, mapa: WorldMap<'_>, mercado: u32)
    -> Result<Occupation, RouteError>
{
    gpu.occupy(mapa, FoodSupply { place: mercado, portions: 60 }, 64)
}
```

## Regras do cenário

O primeiro cenário usa uma origem de alimento e a necessidade inicial de uma porção por pessoa. O jogo escolhe a quantidade disponível. A GPU distingue lotação física de capacidade com acesso. Uma casa no próprio local da fonte tem acesso direto. Para outras casas, precisa haver caminhos dirigidos nos dois sentidos. A preparação verifica conectividade. O instante de partida e a duração efetiva pertencem à consulta de [viagem](<native-geography.md>).

A GPU considera as casas acessíveis em ordem de ID e atribui faixas contínuas de moradores a partir do ID zero. Cada casa ocupada fica cheia até chegar à última, que pode ter vagas restantes. As porções seguem essa mesma ordem, uma por pessoa até o estoque acabar. A ordem fixa é uma política inicial para reproduzir o cenário. A [disputa comercial posterior](<society-dag.md#mer-02>) exige decisões próprias. Distribuir uma porção ainda não comprova que o morador comeu.

| Situação | Resultado |
| --- | --- |
| Capacidade e comida suficientes em cenário regular | Vila pronta, com a sobra registrada |
| Acesso e moradia para todos, menos porções do que pessoas e crise solicitada | Vila pronta em crise, com a falta registrada |
| Menos vagas físicas do que moradores | Diagnóstico de lotação com número de vagas que faltam |
| Vagas suficientes, porém poucas com acesso de ida e volta | Diagnóstico de acesso com a quantidade de moradores sem vaga acessível |
| Comida insuficiente em cenário regular | Diagnóstico de abastecimento |
| Crise solicitada e comida para todos | Diagnóstico de ausência da escassez pedida |

Se a vila não estiver pronta, o diagnóstico conserva o pedido e o estoque inteiro, sem casas ocupadas. O chamador pode mudar o cenário e repetir a preparação com o mesmo mapa. Neste perfil a crise é alimentar. Fichas futuras poderão distinguir outras condições sociais.

## Protocolo

A operação 2 de `Geography` aceita até 16 locais, 32 rotas e 16 construções. A tabela de locais preserva a correspondência entre índices do transporte e IDs esparsos do jogo. Cada linha física é independente.

| Trecho | Campos em palavras de 32 bits |
| --- | --- |
| Pedido | 2, população, indicador de crise, índice do local da fonte, porções, total de locais |
| Conexões | Quantidade e registros com ID, índices de partida e destino e os dois segmentos de duração de 64 bits, menor primeiro |
| Construções | Quantidade e registros com ID, índice do local e capacidade |
| Resposta | 2, população, indicador de crise, índice da fonte, porções iniciais, diagnóstico, vagas faltantes, distribuídas, restantes, carência, quantidade de casas ocupadas |
| Por casa | ID original, primeiro morador, número de moradores e porções |

O diagnóstico usa os códigos `0` (pronta), `1` (crise pedida), `2` (moradia), `3` (acesso), `4` (falta de comida sem pedido de crise) e `5` (crise pedida sem escassez). Se houver mais de uma incompatibilidade, o primeiro motivo informado é a falta de vagas físicas. Em seguida vem o acesso, depois a oferta de alimento.

## Reprodução

No [ambiente Metal](<native-metal.md#execução-local>), execute o [consumidor](<../../crates/engine/examples/check_occupation.rs>) com o supervisor da mesma revisão. Preserve as margens e mantenha uma única carga por vez.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_occupation
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_occupation" "$target_dir/release/hc-guard"
```
