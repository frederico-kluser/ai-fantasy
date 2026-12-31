# RIT-01

Perfil gpu

A [ficha](<../../engineering/society-dag.md#rit-01>) foi ensaiada na revisão `f0d99681effc0f1a104997a15ec445cd8d34d0db` em Apple M1 com 16 GiB. O [exemplo Rust](<../../../crates/engine/examples/check_clock.rs>) consome a biblioteca pelos mesmos métodos disponíveis para o jogo. A [receita do relógio](<../../engineering/native-timeline.md>) descreve os campos, os limites e a regra de desempate.

- T1 · Inverter nove pedidos produziu a mesma sequência de IDs 9, 8, 6, 7, 5, 4, 3, 2 e 1 nas três larguras. Na disputa pela unidade 1 no segundo 20 e fase 1, o evento 6 ganhou de 7, 5 e 4. Os independentes, outro recurso, outra fase e outro segundo foram atendidos. O cursor avançou nove posições.
- T2 · A viagem do segundo 10 ao 20 estava ativa no segundo 15. Repetir o corte conservou o prazo, o cursor e o próximo sorteio. Ao chegar no segundo 20, outra ação continuou em andamento. Uma agenda vazia avançou 2.592.000 segundos em uma chamada.
- T3 · O avanço direto e a concatenação dos dois trechos coincidiram nas decisões, no estado final e no próximo bloco Philox. A pausa repetida no vencimento não duplicou a execução. Tanto o instante como o cursor atravessaram o limite de 32 bits. O consumidor verificou os blocos contra a entrada de contador independente.

## Critérios de aceite

| Critério | Resultado |
| --- | --- |
| A1 | T1 confirmou ordem total e vencedor único. T2 fixou o instante de corte. T3 comparou o restante da agenda e o próximo sorteio. |
| A2 | Nas três larguras cada linha devolveu o próprio ID. As recusas não publicaram valores. As sondas independentes reproduziram as violações de limite, inicialização, concorrência e sincronização sob controle. |
| A3 | Nenhum comando incompleto ou recurso próprio aberto nas execuções íntegras. Respostas com contagem de sorteios incompatível foram descartadas antes da publicação. |

## Evidência física e tentativas

Em blocos de 64, 128 e 256 threads os quatro modos de coleta produziram a mesma saída. Os tempos abaixo medem o processo de teste completo com supervisão e transporte. Cada execução contém 63 chamadas de agenda e seis de contador.

| Execução | Tempo total em µs | Verificação |
| --- | ---: | --- |
| Comum | 4.417.623 | Respostas completas e motivos das recusas |
| Validação de shaders | 4.046.252 | Ativação em cada pipeline e ausência de sinal inesperado |
| Balanço de objetos Metal | 4.449.667 | Cada chamada confirmou um comando e devolveu todos os recursos próprios rastreados |
| Medição de memória | 3.423.670 | Mesmas respostas e retorno à linha de base em todos os despachos |

O coletor de memória recompilou o consumidor e o supervisor em uma cópia isolada, com as seis bibliotecas inalteradas. Na revisão intermediária, a primeira compilação desse coletor falhou na verificação de identidade antes do envio. O filtro estático de operações permitiu ao compilador eliminar a biblioteca de vila. Preservamos o filtro de execução e tornamos seu argumento opaco à otimização.

O maior buffer vivo mediu 2.113.536 bytes. O maior acréscimo observado pelo dispositivo foi de 2.113.536 bytes e o teto reservado para a maior operação foi de 2.113.536 bytes. A margem mínima frente ao conjunto recomendado foi de 12.882.395.136 bytes. O monitor independente observou pelo menos 11.413.875.589 bytes de memória disponível no sistema e até 32.194.560 bytes de RSS. Esses sensores podem incluir a mesma memória compartilhada. O comando mais longo durou 859 µs, abaixo do limite de 100.000 µs. O maior tempo até a última autorização foi de 272.246 µs.

O [teste de lotes](<../../../crates/engine/examples/check_clock/batch.rs>) comparou 70.182 palavras em 3.342 linhas íntegras por execução. As outras 24 linhas produziram 12 recusas de capacidade e 12 de entrada incompleta, sempre sem valores publicados. O verificador conferiu as sentinelas e a propriedade de cada linha. A biblioteca recusou lotes com 0 e 1.026 linhas e agendas com 17 eventos antes da submissão. No dispositivo, recusamos destino anterior, intervalo impossível, prazo vencido, duplicação de ID e estouro do cursor. A auditoria cumulativa repetiu a validação de shaders, as cinco sondas de memória nas três larguras e os lotes mistos de regras históricas.

A primeira revisão técnica `931f8e60d868ec7c068c878f52dfc166b2b30b68` passou os três modos. A revisão de código encontrou uma lacuna na validação do cursor de saída. Os três testes acrescentados reproduziram a aceitação de um avanço sem decisão, de um sorteio omitido na disputa e de uma soma que deu a volta em 64 bits. O ajuste em `cc0c34ef958270f641a13e3e9ef745b34196bf8d` corrigiu a validação. Os quatro modos passaram nessa revisão. O Clippy exigiu que o transporte usasse linhas de tamanho fixo em vez de fatias dinâmicas. Repetimos os testes e os quatro modos no commit final. A saída comum permaneceu idêntica nas três revisões.

Antes da implementação, a compilação do consumidor falhou por ausência do módulo e do método. A ponte e o registro recusaram a operação ausente. As referências anteriores recusaram as novas identidades até a revisão das alterações. Na IR do Metal, os 14 blocos terminais verificados são sete asserções, cinco estouros de soma e dois de subtração. Nenhum ponteiro genérico, alocação de pilha ou função auxiliar sobreviveu à tradução. As compilações independentes produziram a mesma biblioteca.

## Artefatos e limites

O SHA-256 de `history.metallib` é `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9`. O coletor conferiu a presença única dos bytes das seis bibliotecas no supervisor. O [anexo](<RIT-01.txt>) contém a identificação das ferramentas, os comandos, os registros de decisão e os diagnósticos. Seu SHA-256 é `72982c6e61514fc1ffe4558e0ba96f2d6f72b734ad38590a552455d952c0ad4a`.

Duas construções frias no Linux x86-64 produziram 50 pares de PTX e manifesto idênticos. As entradas exportadas e os parâmetros permaneceram iguais. A sonda principal e o módulo de memória mantiveram os bytes. Em 45 módulos só mudou a tabela de decodificação da operação 14. Em `play` e `month` mudou também a identificação de sua família. O módulo `history` ganhou a implementação do relógio. Seu PTX tem 605.640 bytes e SHA-256 `28a10138b031612b7df7e9af3ae7be6077f26ea34aac631cae0c4ddb66a9dec3`. A comparação física com a RTX pertence a POR-01.

Passaram 1.369 testes do workspace e a verificação do grafo, formatação, Clippy, Rustdoc e ponte. O [contrato](<../../architecture/adr/0097-living-society.md>) mantém a simulação na GPU. O consumidor usa uma agenda de até 16 pedidos por vez. Ele testa viagens com prazos fornecidos. A geração do mapa, o planejamento dos moradores e a integração da vila com o relógio permanecem nas fichas dependentes.

## Como reproduzir

Na revisão ensaiada use o [ambiente Metal](<../../engineering/native-metal.md#execução-local>) e uma pasta vazia fora do repositório. O anexo separa arquivos por linhas com cinco hifens de cada lado do nome. Copie as seções `ids`, `ready.sh`, `qualify-clock.sh`, `clock.py` e `margins.py` para a pasta. Exporte os caminhos absolutos `D` e `S` apontando para ela. A primeira linha de `ids` é a base integrada à época. Ao reproduzir depois da integração, use essa revisão como referência local da base no lugar de `origin/main` nos dois coletores.

Execute `bash "$D/qualify-clock.sh"` e depois `python3 -B -u "$D/margins.py" "$D/clock" --output "$D/margins-2"`. Repita `cargo test --workspace --frozen` sem outra carga física. Para conferir CUDA use a [receita de PTX](<../../engineering/native-module.md>) em Linux x86-64 com a nightly fixada. Execute `cargo xtask ptx` com um diretório de destino novo por compilação. O anexo registra a divergência inicial dos manifestos com a base e a comparação dos pares antes da promoção. Para repetir a análise das diferenças, aponte a variável `base` de `ptx-review.py` para as imagens da revisão anterior. Execute o script na revisão ensaiada com os caminhos dos dois diretórios de saída como argumentos.
