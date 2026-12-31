# FAL-01

Perfil host

## Plano de testes registrado antes da implementação

- T1 · Ler o evento de representação da saudação em [play.txt](<../../../eval/native/play.txt>) e um pedido com destinatário explícito. Conferir instante, autor, alvo, ato, tom, assunto, intensidade e volume.
- T2 · Ler uma perspectiva autorizada e distinguir escuta direta, fragmento e ausência. Verificar que a leitura nunca usa a escolha privada, mesmo quando falta o tom.
- T3 · Recusar intensidade acima de 10.000, códigos desconhecidos, máscara inválida e registro truncado. Decodificar sinais aparentes sem exigir emoções, causas ou memórias privadas.

## Resultado observado

Revisão testada `b86e4b7fce3bc6d410cedaa265b5b697f4681656`, Rust 1.100.1, macOS, um job e uma thread de testes. A primeira compilação dos testes falhou pela ausência de `dialogue`, `hearing` e `ApparentSignal`. O teste de ouvinte inválido revelou depois que o leitor aceitava o ID 8 em uma tabela bem dimensionada. A validação passou a conferir também os IDs e os canais dessa tabela.

- T1 · No quarto passo do diário, a fala de número 1 começa no tick 0. O autor 0 cumprimenta o grupo em tom caloroso, com assunto `SmallTalk`, intensidade 5.000 e volume normal. No pedido de dinheiro simulado pelo teste, o autor 3 sussurra no tick 75 para o participante 1, com máscara 2, intensidade 10.000 e assunto `Person(1)`.
- T2 · A perspectiva registrada do observador 2 devolveu tom neutro no fato 2. Os controles mantiveram ausentes o tom omitido e o episódio não percebido. Um fragmento identificou apenas fato e instante. Um tom presente em fragmento e um canal desconhecido produziram `Failure::Format`.
- T3 · O leitor recusou o evento errado, o corpo truncado, a intensidade 10.001, a máscara 256, o ouvinte 8, canais e códigos inválidos. Acrescentar uma memória do autor conservou a mesma fala. O sinal 1 corresponde a `shakyVoice` sem apontar sua causa. O código 18 foi recusado.

## Uso e limites

A [descrição da fala](<../../../crates/engine/src/scene/dialogue.rs>) usa o evento `Render` emitido pela GPU. O consumidor autorizado a encenar a fala chama `Speech::try_from(event)`. O assunto pode nomear uma emoção sem confirmar o estado emocional de quem fala. O consumidor de uma perspectiva individual recebe apenas o resultado de `observation.hearing()`. A [projeção Witness](<../../../kernels/src/play/witness.rs>) atual identifica o fato, o instante, o canal e o tom percebido quando presente. Cabe à aplicação autenticar o observador.

O [catálogo](<../../../crates/engine/src/scene/catalog.rs>) permite nomear um sinal já autorizado. O evento bruto de sinal contém causas privadas e permanece restrito à sessão. Estes testes de contrato usam gravações e dados sintéticos. A integração do diálogo à agenda e a emissão em uma execução física continuam em [FAL-02](<../../engineering/society-dag.md#fal-02>).

## Reprodução

Na raiz do projeto, com a [cadeia Rust](<../../engineering/native-build.md>) disponível, executar em ordem. Os [13 testes de diálogo](<../../../crates/engine/src/scene/tests/dialogue.rs>) e os 138 testes da biblioteca, incluindo esses 13, passaram. Formatação, Clippy, Rustdoc, grafo e auditoria passaram.

```bash
cargo test --frozen -p hermeneutic-core --lib scene::tests::dialogue
cargo test --frozen -p hermeneutic-core --lib
cargo fmt --all -- --check
cargo clippy --frozen -p hermeneutic-core --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --frozen -p hermeneutic-core --no-deps
cargo xtask graph
cargo xtask roadmap audit
```
