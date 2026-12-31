# MAP-01

Perfil host

[Critérios](<../../engineering/society-dag.md#map-01>) · [Contrato](<../../engineering/world-map.md>) · [Testes de consumidor](<../../../crates/engine/tests/world_map.rs>)

Revisão ensaiada `8b61e423763bb7080237541b97b61f1cf2632eb5`, com Rust 1.100.1 no macOS arm64. A revisão seguinte registra apenas esta prova e o estado no roteiro.

- T1 · Os locais 41, 0 e 17 mantiveram a ordem. As fatias de locais, construções e rotas conservaram o endereço e o conteúdo de origem. Os percursos de ida e volta mantiveram 90 e 4.294.967.296 segundos, respectivamente.
- T2 · Os sete controles negativos receberam os erros esperados. As três duplicatas identificaram o ID na tabela afetada. A construção e as duas pontas de rota apontaram os respectivos locais ausentes. A rota 8 com zero segundos recebeu `InvalidDuration(8)`.
- T3 · A importação preservou o pedido de 100 pessoas em crise mesmo com uma única construção de capacidade dois. O host manteve a lotação declarada.

## Reprodução

Na raiz da revisão ensaiada, com a [cadeia de compilação](<../../engineering/native-build.md>) preparada, executar em série.

```bash
export CARGO_BUILD_JOBS=1
cargo test --frozen -p hermeneutic-core --test world_map
cargo test --frozen -p hermeneutic-core --doc world_map
cargo clippy --frozen -p hermeneutic-core --lib --test world_map -- -D warnings
cargo fmt --all --check
```

O primeiro teste encontrou a ausência do módulo (`E0432`). Com a leitura sem validação, os dois pedidos válidos passaram e os sete controles falharam ao receber uma resposta de sucesso. Após a validação, passaram os nove testes de integração e o exemplo Rustdoc. Clippy e formatação terminaram com código zero.

A prova se limita à estrutura do mapa e à preservação dos dados. Nenhuma GPU foi acionada. Não houve tentativa de esgotar a memória do host. A geração de rotas, a ocupação e a viabilidade do cenário exigem as etapas seguintes.
