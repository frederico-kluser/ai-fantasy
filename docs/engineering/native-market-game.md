# Jogar o dia 15 no mercado

## Plano de testes de JOG-03

1. Rodar a vila até o dia 30 sem consultas. Em outra execução, entrar no mercado no dia 15, ler os atos e sair sem intervir. Exigir igualdade do histórico completo, dos sorteios e dos arquivos.
2. Partir da mesma compradora no mesmo instante. Usar a mesma entrada de abastecimento em ambos os ramos. Interromper a caminhada, salvar e reabrir. Localizar a primeira diferença entre chegada e porta trancada, comparar a próxima intenção e provar que repetição, conflito e resposta de outro ramo preservam o resultado.
3. Consultar a negociação, o pedido anterior e o que ficou registrado após o vencimento. Conferir a leitura de quem ouviu, a memória privada, a dívida, a quitação tardia e o isolamento de um estranho.

## O que o consumidor faz

O [exemplo Rust](<../../crates/engine/examples/check_market.rs>) usa apenas a biblioteca pública e a biblioteca padrão. O primeiro avanço de [LIN-02](<native-chronicle.md>) leva 100 pessoas até o dia 30 sem observação. A segunda execução para no mercado 42 no dia 15. Após a leitura, segue até o dia 30 com as mesmas entradas. A comparação inclui o diário, cada corte individual e o arquivo HCF1.

O consumidor representa o coordenador de confiança. Na [consulta privada](<../../crates/engine/examples/check_market/market.rs>) distingue a pergunta pública da compradora 7, a audição de 8 e a [resposta de crédito](<native-credit.md>). O dia 10 contém o pedido de comida, a compra e o consumo. O pagamento vence no dia 12. Para explicar a recusa no dia 15, o teste confere as lembranças e o medo de 8. Esses detalhes privados não são falas da cena. Uma testemunha autorizada recebe somente sua cópia. A quitação no dia 20 é verificada na continuação do mês.

## Intervenção

A [tentativa física](<../../crates/engine/examples/check_market/door.rs>) parte do dia 15. Com a distribuição inicial, a única porção em casa pertence à pessoa 0. O plano de 7 é procurar alimento no local. Para testar a porta com a mesma compradora, o jogo informa em ambos os ramos um novo total disponível de oito porções no ponto 42. É uma entrada externa da demonstração. A venda do dia 10, o caixa e o estoque da oficina permanecem intactos.

O consumidor chama [MAP-03](<native-occupation.md>) com o mesmo mapa. A GPU volta a distribuir as porções no intervalo de moradores da casa 77. O teste exige que o prédio, a primeira pessoa e o número de ocupantes permaneçam iguais. Oito é o menor total que atende 7, pois a numeração começa em zero. A [escolha de refeição](<native-planning.md>) passa a indicar uma caminhada de 30 segundos pela rota 1.

| Segundo do mundo | Operação confirmada |
| --- | --- |
| 1.296.000 | Emissão da tentativa 32, revisão 15 e chave própria de cada ramo |
| 1.296.010 | Interrupção solicitada durante o percurso, com a tentativa em aberto |
| 1.296.030 | Espera pela observação do jogo |
| 1.296.030 | Confirmação de chegada ou descoberta da porta trancada e escolha seguinte |

Na pausa, o jogo guarda em memória o arquivo HCF1, a entrada de abastecimento, a chave e os bytes [HCW1](<native-walk.md>). Para reabrir, recupera a vila, reapresenta o abastecimento e pede o plano de origem na GPU. Só então reabre a tentativa, confere os bytes e continua.

O teste procura a primeira divergência nos cortes de partida, interrupção, espera e confirmação. Compara o diário, a pessoa, o plano e a observação física. As chaves identificam ramos distintos e são verificadas pelo protocolo de resposta. A chegada permite pedir a refeição em casa. A porta trancada produz uma busca de comida ali perto. Nenhuma intenção consome a porção. O teste confere que os dois ramos preservam os eventos pendentes e gastam um sorteio cada um. A tentativa acompanha somente essa pessoa até a próxima escolha. Os dois futuros físicos terminam nesse instante. A comparação de 30 dias pertence às execuções sem intervenção.

## Reprodução

Use `cargo test --frozen -p hermeneutic-core --example check_market` para testar a localização da primeira diferença. Execute `cargo test --frozen -p hermeneutic-core --lib recorded_visit` para repetir a visita e as duas caminhadas sem dispositivo. Os dois testes usam o mesmo [consumidor](<../../crates/engine/examples/check_market/consumer.rs>) da execução física.

A [gravação de transporte](<../../crates/engine/src/local/history/market.txt>) contém 393 lotes capturados no M1 com largura 64, incluindo duas recusas por conflito. Uma chave isolada reutiliza uma resposta anterior deste arquivo ou da [gravação do mês](<../../crates/engine/src/local/history/chronicle.txt>). Os registros completos seguem o [formato de LIN-02](<native-chronicle.md#reprodução>), com `Conflict` para a recusa. O teste exige todas as ocorrências. Uma entrada sem resposta gravada interrompe o teste. A reprodução fica restrita à compilação de teste da biblioteca.

Para o ensaio físico, prepare o [perfil Metal](<native-metal.md#execução-local>) e execute os comandos na raiz.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo run --frozen --release -p hermeneutic-core --example check_market -- "$PWD/target/release/hc-guard"
```

Cada largura, 64, 128 e 256, repete a visita e os dois retornos. Os arquivos finais de cada ramo devem ser iguais entre as larguras. Mantenha uma única carga física sob supervisão.
