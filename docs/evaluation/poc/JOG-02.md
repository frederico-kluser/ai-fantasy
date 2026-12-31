# JOG-02

Perfil gpu

A [ficha JOG-02](<../../engineering/society-dag.md#jog-02>) foi ensaiada na revisão `0e3f72a9fadd4bae225fb0974c0c4edb6b8f3584` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_walk.rs>) usa a API pública de [pausa e confirmação da caminhada](<../../engineering/native-walk.md>).

- T1 · A viagem prevista para 30 segundos parou aos dez com a ação pendente, revisão 2 e cursor 7. A reabertura conservou o corte. No prazo previsto, o avanço aguardou a confirmação da aplicação.
- T2 · A confirmação aos 45 segundos incluiu os 15 de atraso. A fadiga foi a 1.803 pontos com resto de 2.700 sobre 3.600 e a fome a 1.503 com resto de 450. O reenvio preservou a revisão 4, o cursor 8 e a porção.
- T3 · Reabrir e repetir a confirmação preservou todo o registro. Trocar o resultado ou o instante recebeu Conflict. Os controles de integridade, ramo, revisão, ID, rota, antecipação e retrocesso foram recusados.

## Evidência física

A sequência de referência em cada largura de bloco contém 57 consultas de 1 linha, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 186 despachos com 3.537 linhas por execução. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 8.717.615 | 186 despachos com resposta conferida. |
| Validação de shaders | 9.686.378 | A instrumentação foi confirmada nos 186 despachos. |
| Balanço de objetos | 9.321.790 | 186 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 9.152.443 | Os 186 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.620.544 bytes e a estimativa mínima disponível ficou em 11.070.278.205 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 742 µs e o maior tempo até a autorização final foi de 659.225 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | A pausa conservou a tentativa do morador 7 rumo ao local 5. A confirmação pôde chegar depois da previsão, com o custo do intervalo real. |
| A2 | O obstáculo na rua manteve o morador no local 42 tanto antes como depois do prazo. A porta trancada no local 5 exigiu chegar até lá. Um relato prematuro recebeu Time. |
| A3 | Em cada modo, 3.537 linhas incluíram 102 recusas. Nos lotes de 1.025 linhas, 1.018 respostas válidas e sete recusas permaneceram nas posições previstas. |

O transporte conferiu a ordem das respostas após separar comandos de bibliotecas distintas. Os testes do host também cobriram a rejeição de respostas inconsistentes. A regressão geral registrou 1.483 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Comparação de arquivos

O consumidor publicou e reabriu 24 arquivos HCW1. Os 12 registros pendentes de 1.336 bytes coincidiram byte a byte. Os 12 confirmados de 1.649 bytes também coincidiram entre si. O conteúdo pendente difere do confirmado. O anexo contém os hashes e o verificador. Para repetir a comparação depois das quatro execuções, extraia `compare-hcw.py` para a pasta dos coletores e execute `python3 "$D/compare-hcw.py"`. Os arquivos privados permanecem na máquina de teste.

## Tentativas e limites

Os testes iniciais exigiram a sessão de caminhada e a verificação da nova fonte no preparo Metal. A revisão do IR conferiu 15 blocos terminais em planejamento.

A sessão representa uma caminhada. O consumidor conserva a origem usada para reabrir o registro. O bloqueio no trajeto mantém o ponto de partida como último local confirmado. O jogo informa o desfecho físico e o motor aplica seus efeitos.

## Identidade dos módulos

A biblioteca Metal de planejamento carregada no M1 tem SHA-256 `8d86800ed0ebd924cef68760e37abd92fb2c25dc97dd438d17da2a827f7cc6fc`. As duas construções frias de `history` em Linux x86-64 reproduziram os mesmos 900.971 bytes de PTX e o mesmo manifesto. O SHA-256 do PTX é `4064ea4bbbe75766302441bb3046e644a0da4c93c73685392a0fa2470e655d4a`. A comparação inicial com a referência anterior detectou a alteração de planejamento. Foram conferidos a ABI, os símbolos, as fontes e a correspondência byte a byte antes de atualizar os dois arquivos da família. A revisão isolada foi feita sobre as fontes de MER-01 com as três alterações da família de história. A conferência após o merge verificou os mesmos 441 arquivos de entrada antes da promoção.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO history` duas vezes em destinos novos. Compare com a imagem e o manifesto de `history` da construção completa. A prova física aqui cobre o M1.

## Repetição

O [anexo](<JOG-02.txt>) possui SHA-256 `6b5a0c377fdf4d92e2bf8e2b60f0c88d7a8b55d4b10557a1a8597ff84bbe8d5d` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para executar o exemplo, seguir os [comandos de compilação e execução](<../../engineering/native-walk.md>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `walk.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
