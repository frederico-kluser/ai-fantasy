# NPC-02

Perfil gpu

A [ficha NPC-02](<../../engineering/society-dag.md#npc-02>) foi ensaiada na revisão `26023680453aba0dfd93c87468fb4fa50d76816a` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_planning.rs>) usa a API pública de [planejamento individual](<../../engineering/native-planning.md>).

- T1 · O morador saciado esperou. Após seis horas sem comer, com 1.500 pontos de fome e uma porção em casa, escolheu caminhar até a casa 8. A lembrança privada de uma ajuda levou um morador sociável a pedir comida à pessoa 0. O controle sem essa lembrança continuou para casa.
- T2 · A viagem pelas rotas 9 e 0 ainda estava em curso após 29 segundos e terminou no segundo seguinte. Ao aumentar o custo da ida para 1.500 segundos, o morador com um contato conhecido preferiu pedir ajuda. A consulta sem caminho devolveu Missing.
- T3 · Na chegada com acesso livre, o plano pediu a refeição em casa. A descoberta da porta trancada mudou a escolha para procurar comida por perto. A fome ficou em 1.502 pontos mais 300/3.600. A tentativa antecipada recebeu Time, a repetição no plano revisto recebeu Conflict e a observação de outro ator recebeu Denied.

## Evidência física

A sequência de referência em cada largura de bloco contém 47 consultas de uma linha, duas consultas de duas linhas e uma consulta de três linhas, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 165 despachos com 3.528 linhas por execução. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 8.718.539 | 165 despachos com resposta conferida. |
| Validação de shaders | 8.295.761 | A instrumentação foi confirmada nos 165 despachos. |
| Balanço de objetos | 8.500.603 | 165 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 8.573.809 | Os 165 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.325.632 bytes e a estimativa mínima disponível ficou em 11.242.076.897 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 644 µs e o maior tempo até a autorização final foi de 266.899 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | Com o mesmo contato, o medo de 4.500 pontos mudou a escolha de pedir ajuda para seguir para casa. No cenário de escassez, quem ficou sem porção buscou comida localmente ou recorreu a alguém de quem se lembrava. |
| A2 | Os quatro modos conservaram a posição na chegada, a fome, a fração pendente e a escolha. Uma intenção de comer não debitou comida nem reduziu a fome. |
| A3 | Por modo, a GPU devolveu 3.429 resultados e 99 recusas. Cada lote de 1.025 linhas manteve 1.018 respostas válidas, ao lado de sete recusas nas posições previstas. |

O transporte conferiu a ordem das respostas após separar comandos de bibliotecas distintas. Os testes do host também cobriram a rejeição de respostas inconsistentes. A regressão geral registrou 1.458 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

O teste inicial registrou a ausência da API de planejamento. A ponte também recusou a alteração até a revisão da fonte, da entrada especializada e dos dez blocos terminais de falha. Uma tentativa de iniciar a construção fria de PTX foi suspensa antes da compilação por pressão de memória. A máquina virtual foi desligada. Depois da normalização, a retomada confirmou novamente as 439 entradas das duas cópias.

A prova cobre o primeiro plano de refeição para a ocupação inicial e a descoberta de uma porta trancada no instante da chegada. O consumidor conserva o vínculo entre o mapa e a ocupação. A escolha usa a história de quem recebeu a informação. Os limiares de escolha são hipóteses do cenário. O movimento delegado ao jogo, a resposta do contato e o consumo têm verificações próprias no DAG.

Na primeira coleta da revisão `f7502ca9b0ea758bfbbbf2e2d556a241e90a9bdc`, a série comum completou os 165 despachos e reproduziu a previsão. No início da série com validação de shaders, a primeira ocupação do mapa, de uma linha na largura 64, terminou com `Dispatch`. O consumidor encerrou sem publicar resultado dessa série. O registro original não permite atribuir a causa ao dispositivo ou à comunicação.

Uma cópia isolada de diagnóstico manteve os mesmos bytes das bibliotecas e registrou permissões e estados de conclusão. Os 165 comandos instrumentados chegaram ao estado 4 e receberam a permissão final. A saída coincidiu com a série comum original. O anexo preserva a falha e o diagnóstico. A segunda coleta da mesma revisão completou os quatro modos sem as marcas extras do diagnóstico.

A regressão posterior ainda esperava o catálogo de nove operações. O teste registrou a diferença de uma única operação, `Planning`. A revisão da tabela principal acrescentou a operação ao resultado esperado em `crates/driver/src/device/metal/tests.rs`. Esse foi o único arquivo alterado entre as duas revisões técnicas. A verificação dirigida do catálogo passou e os quatro modos foram executados novamente.

## Identidade dos módulos

A biblioteca Metal `planning` carregada no M1 tem SHA-256 `503fd70f609d11097d1bbd2a1103797d7c569737953dc210224e2d6a0b9fcf6c`. Em Linux x86-64, as duas construções frias geraram os mesmos 50 pares de imagens e manifestos. O PTX de `history` mede 866.318 bytes e tem SHA-256 `d03685afa38be53e1cbace0ca824e5cd92fb5ee30afd30f9acf3c730d5562cad`. A nova operação mudou o esquema compartilhado. O controle inicial detectou a divergência com o registro anterior. A revisão conferiu a ABI, as fontes e os novos artefatos antes de publicar 48 imagens e 50 manifestos.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO` duas vezes em destinos novos. A prova física aqui cobre o M1. A execução em uma placa NVIDIA continua pendente.

## Repetição

O [anexo](<NPC-02.txt>) possui SHA-256 `93a678c91d6de718e1328803bea6e96d130c3ff9b026e4310525154d9d06e85b` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para executar o exemplo, seguir os [comandos de compilação e execução](<../../engineering/native-planning.md>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `planning.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
