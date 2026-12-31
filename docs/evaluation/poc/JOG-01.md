# JOG-01

Perfil host

A [ficha](<../../engineering/society-dag.md#jog-01>) foi verificada na revisão `4fa4beedf2a0e7d8f6d49da4b45886992f3d629b` com Rust 1.100.1 em macOS arm64. Os [testes do consumidor](<../../../crates/engine/tests/game.rs>) usam somente a [API pública](<../../../crates/engine/src/game.rs>) da biblioteca.

- T1 · O jogo leu o ramo 2, a revisão 17 e a ação 41. O morador 43 parte no segundo 600 em direção ao local 9. A duração prevista de 90 segundos resulta em chegada prevista no segundo 690.
- T2 · Em cenários separados, a correlação devolveu `Arrived` no segundo 690 e `Blocked` no segundo 615. O pedido de caminhada permaneceu intacto.
- T3 · Trocar apenas o ramo, a revisão ou a ação produziu, respectivamente, `WrongBranch`, `WrongRevision` e `WrongAction`. Uma resposta em 599 produziu `BeforeDeparture`. Duração zero e soma acima de `u64::MAX` produziram `ZeroDuration` e `TimeOverflow`. O intervalo que termina exatamente no limite foi aceito.

## Contrato e limites

O consumidor recebe uma `PendingWalk` e devolve uma `WalkReply` com a mesma `ActionKey` e uma observação de chegada ou bloqueio. Ator e destino são identificadores de 32 bits. A chave tem três inteiros de 64 bits. Os instantes usam segundos simulados de 64 bits desde a época do mundo.

A duração prevista é uma estimativa. O host verifica a forma do intervalo e a correspondência da resposta. Uma resposta correlacionada ainda depende da simulação para produzir efeitos. A prova não executa a GPU nem altera o mundo. [JOG-02](<../../engineering/society-dag.md#jog-02>) verificará a aplicação única, as interrupções e a recusa de resultados conflitantes após reabertura.

## Reprodução

A primeira execução falhou com `E0432` pela ausência de `hermeneutic_core::game`. Na versão que apenas transportava dados, os seis controles negativos falharam. Após as validações, passaram os dez testes do consumidor e o exemplo de Rustdoc. Formatação, Clippy e geração de documentação passaram sem avisos.

```bash
export PATH="$(dirname "$(rustup which --toolchain 1.100.1 rustc)"):$PATH"
cargo test --frozen -p hermeneutic-core --test game
cargo test --frozen -p hermeneutic-core --doc game
cargo fmt --all -- --check
cargo clippy --frozen -p hermeneutic-core --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --frozen -p hermeneutic-core --no-deps
```
