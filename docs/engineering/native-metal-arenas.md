# Arenas de memória compartilhada no Apple M1

[VRM-02](<../planning/prompts/VRM-02.md>) · [Mapa e valores esperados](<native-arenas.md>) · [Perfil](<multiplatform-qualification.md>)

## Plano antes da medição

1. Na sonda de uma linha, comparar os intervalos, o índice, a revisão publicada, a candidata e cada byte de alinhamento das três páginas de 2 MiB. O desenho independente de VRM-02 precisa detectar uma alteração no byte 17 da página temporária e na palavra de contagem.
2. Manter a última fatia ocupada e exigir a recusa de um byte adicional sem alteração do mapa. Verificar uma fatia em espera e sua geração anterior a cada reutilização. Conferir as quatro parcelas da ocupação, os dois mapas temporários e os deslocamentos contra a conferência funcional. Recusar uma reserva fora do preço mesmo com os outros contadores normais.
3. Em blocos de 64, 128 e 256, medir cinco fases e confirmar um índice, um aquecimento e dez mil passos, um de cada vez. Acompanhar as chamadas de reserva de dados no adaptador, o tamanho das páginas e as leituras do dispositivo durante o laço. Rejeitar subida de preço, falha de autorização, comando faltante, liberação incompleta ou contador adulterado. Cada comando precisa da confirmação da GPU e da licença do processo supervisor.

A prova mede chamadas de criação de buffers pelo adaptador, como o contador de páginas do caminho CUDA. O contexto, a fila e o pipeline têm custo separado. O Metal usa objetos transitórios para codificar comandos. O sensor de bytes do dispositivo não conta operações internas do driver. A qualificação de transferências com empréstimos tem prova própria em VRM-04.

## Verificação de integração

Em 30/12/2026 a revisão `05ed514` passou nas três larguras no M1. Os [registros dos três processos](<../evaluation/2026-12-30-metal-arenas.txt>) mostram cinco fases com 6.291.456 bytes de páginas em cada uma. O indicador do Metal passou de 393.216 para 6.684.672 bytes e retornou a 393.216 após a liberação. O contador de chamadas para criar buffers foi três antes e depois de cada sequência de 10.000 passos. Cada processo completou 10.002 comandos contando o índice e o aquecimento.

Para repetir no [perfil M1](<native-metal.md#execução-local>), usar a versão fixada do Rustup e executar os comandos em sequência, interrompendo ao primeiro erro.

```bash
set -e
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
cargo build --frozen -p hermeneutic-driver --bin hc-guard --release
for largura in 64 128 256
do
  target/release/hc-guard metal-arenas "$largura"
done
```

O [supervisor](<../../crates/driver/src/device/metal/supervisor/arenas.rs>) resume as 10.000 autorizações de avanço pela maior leitura de RSS e a menor estimativa de memória disponível. O [executor](<../../crates/driver/src/device/metal/runtime/arenas.rs>) coleta 20.009 amostras por série, duas por lançamento e cinco nas fronteiras de fase. Ele verifica sentinelas, endereços, mapa de ocupação e valores finais. A leitura de pico cobre esses instantes. A camada de comandos pode usar recursos transitórios entre duas leituras.

A verificação de integração preserva o estado de [VRM-02](<../planning/prompts/VRM-02.md>). O aceite formal ainda requer a matriz de controles negativos, o confronto com a conferência, os controles cumulativos e o recibo da revisão ensaiada.

## Matriz de quitação no M1

Repetir os 12 casos da [conferência de VRM-02](<../evaluation/2026-12-30-vrm-02-sim.txt>) na revisão identificada pelo recibo. T1, T2 e T3 têm um caso de host e uma observação por largura na mesma série física. A prova cobre as reservas feitas pelo adaptador e as leituras do dispositivo. Cada largura usa um processo novo.

| Caso | Host | GPU com blocos de 64, 128 e 256 |
| --- | --- | --- |
| T1 | `given_interleaved_sizes` deve produzir os inícios 0, 8 e 512. | Conferir a candidata de 24 bytes, os intervalos da página inteira, a marca em 776 e as bordas. |
| T2 | `given_the_last_byte` deve manter intacto o mapa cheio. | Negar um byte em cada espera, manter os marcadores, confirmar a lacuna de 15 bytes e fechar os quatro mapas em 2.097.152 bytes cada. |
| T3 | `given_a_warm_temporary_arena` e `given_a_warm_arena` verificam reúso e devolução. | Exigir 10.002 comandos concluídos, três reservas antes e depois do laço, pico adicional até 6.291.456 bytes, liberação das três páginas e retorno à linha de base. |

Antes da série, executar `cargo test --workspace --frozen`, `cargo xtask graph`, `python3 -B kernels/metal/test_build.py -v` e `bash kernels/metal/check.sh` em sequência. Comparar os SHA-256 das bibliotecas da construção de distribuição com o manifesto e localizar cada imagem uma única vez no binário. Aplicar os [limites do perfil](<native-metal.md#supervisão>) a todos os comandos e suspender a coleta em caso de pressão, diagnóstico inesperado ou prazo vencido.

### Controles negativos

1. Repetir os sete controles de host em ordem de identificação na conferência. São o evento alheio, a fatia estrangeira, o orçamento insuficiente, a permissão negada, a falha de reserva, a falha de evento e a contagem incompleta.
2. Executar `target/release/hc-guard metal-arenas 63`. A interface exige um dos três blocos e deve retornar código 2 sem iniciar o executor.
3. Usar três cópias temporárias independentes da revisão para as falhas após a última confirmação da GPU. Em cada cópia, compilar o supervisor de distribuição e usar bloco 64. No método `Trial::execute`, depois de `self.phase(4)?` e antes de `report`, introduzir uma única divergência e exigir a recusa do verificador original. Guardar a amostra final do supervisor antes de encerrar o processo com erro. O controlador deve recusar a operação sem publicar sucesso.

| Controle | Alteração isolada | Diagnóstico necessário |
| --- | --- | --- |
| 9 | Inverter o bit baixo do byte 1 da página temporária e chamar `check_page`. | `Gap(1)` e `Verification`. Na conferência, os 104 bytes de leituras e 24 da candidata deslocavam a posição para 129. |
| 10 | Inverter o bit 56 da contagem final de alocações e chamar `counts`. | `Verification` por alteração do último byte da palavra em ordem little-endian. |
| 11 | Repetir o controle 9 no byte 17 previsto no plano Metal. | `Gap(17)` e `Verification`. |

Preservar a revisão de produção, as bibliotecas e as saídas de cada processo. A interrupção deliberada do executor no fim dos três controles deve resultar em código 1 com `Dispatch` no supervisor. Guardar tentativas e medições no anexo da revisão, incluindo máximos de RSS, menor margem estimada e tempos por fase.

## Matriz de quitação de VRM-03 no M1

Repetir [os 21 casos funcionais e os 15 controles](<../evaluation/2026-12-30-vrm-03-sim.txt>) em uma revisão com a conferência de VRM-03 preservada. Cada teste usa um caso de host e as duas disposições de memória nas larguras 64, 128 e 256.

| Teste | Host | Coluna temporária em 776 | Coluna temporária em 6.824 |
| --- | --- | --- | --- |
| T1 | Recusar as chaves antigas de uma faixa e de uma coluna realocadas. | A posição 3 deve voltar aos mesmos oito bytes sem alterar as bordas nas 10 mil substituições. | A posição 4 deve voltar ao mesmo endereço. Conferir todas as 257 linhas após cada passo, com rearme antes do segundo. |
| T2 | Trocar a base de um mapa vinculado e a chave de uma página. | A troca de arena ou base, a soma que transborda e a leitura após retirar direitos devem falhar. | Recusar a soma fora do intervalo e a leitura tipada com chave exclusiva de escrita antes de B. |
| T3 | Esgotar uma posição e confirmar o uso de outra. | Começar em `u64::MAX - 10_000`, exigir o máximo após o laço e a aposentadoria da posição. | Usar as duas últimas gerações. A chave de B deve expirar e a posição sair de uso. |

Repetir os oito negativos de host nomeados no anexo funcional, recusar bloco 63 e executar seis cópias isoladas em bloco 64. Após a última fase de cada cópia, inverter um bit de um único campo. Usar os bytes 1, 775 e 784 da página, o bit 56 do contador final de alocações e o bit baixo das palavras 19 e 21 do histórico. As três mudanças na página devem indicar o primeiro byte alterado. Todas exigem `Verification` no filho e `Dispatch` no pai. Preservar a última amostra de saída do supervisor. Repetir o controle cumulativo da fábrica nula.

### Testes da medição complementar

- Em processo sem a opção de rastreamento, manter os diagnósticos originais. Com a opção, limitar a coleta à operação 2. Rejeitar ausência da página principal, cobranças acima da granularidade de 16 KiB por recurso e retornos incompletos.
- Rejeitar uma página além das sete admitidas. Exigir uma única reserva principal até o segundo passo e seis buffers de transferência para as sete cópias. Em todos os casos exigir autorização, pressão normal e os [limites do perfil](<native-metal.md#supervisão>).
- Conferir a ordem das amostras de abertura, submissão e liberação. Registrar separadamente os bytes alocados pelo Metal e as leituras do conjunto recomendado, o RSS do grupo e o disponível estimado. Repetir a [verificação da instrumentação](<native-metal.md#conferir-a-instrumentação-da-gpu>) sem a opção para preservar a comparação histórica.

### Reproduzir a quitação de VRM-03

Usar o ambiente Rustup do [perfil físico Metal](<native-metal.md#execução-local>) e conferir uma carga de cada vez. Parar ao primeiro erro. Os comandos abaixo incluem a validação cumulativa da ponte, dos controles e da [instrumentação do dispositivo](<native-metal.md#conferir-a-instrumentação-da-gpu>).

```bash
set -e
cargo test --workspace --frozen
cargo xtask graph
python3 -B kernels/metal/test_build.py -v
bash kernels/metal/check.sh
bash kernels/metal/validate.sh "$(mktemp -d)/audit"
for largura in 64 128 256
do
  target/release/hc-guard metal-arenas "$largura"
done
HC_METAL_LEASE_TRACE=1 target/release/hc-guard metal
```

No último comando, a variável ativa o [registro de memória](<../../crates/driver/src/device/metal/runtime/leases.rs>) da sonda de duas gerações. Os demais comandos mantêm a saída histórica. O supervisor publica RSS, margem estimada e tempos relativos em cada autorização da operação 2. O executor mede a abertura, o pipeline, a criação de uma fila vazia e a linha de base antes dos buffers. A soma dos sete recursos pode ocupar até 114.688 bytes. As leituras do dispositivo também incluem despesas de contexto e de filas, cobradas à parte. O valor de `after` precisa reencontrar a linha de base após a liberação das referências e dos objetos transitórios.

Nas linhas `Metal leases`, `upload` precede o índice, `index` antecede A, `first` antecede B e `second` segue a verificação das duas gerações. As fases `copy` e `copied` enquadram o ensaio das sete cópias. O recurso principal continua vivo até a leitura da resposta. Aplicar a comparação lógica das posições e dos intervalos sem gravar endereços do dispositivo.

## Matriz de quitação de VRM-04 no M1

**Plano da prova física após a retomada.** O [DAG de sociedade](<society-dag.md>) mantém a quitação de memória em ordem. O [registro da pausa](<../planning/archive/ROADMAP-native.md#estado-do-desenvolvimento>) identifica a revisão que preservou as sondas. O aceite requer o recibo da ficha.

Para cada T usar um caso de host e seis casos em hardware. Fixar a ordem em uma linha por largura crescente e depois 257 linhas nas mesmas larguras. Na comparação, verificar separadamente os dois prefixos de 16 bytes por revisão, pois a carga de dados difere entre os dois formatos. O contador de operações cobre 48 bytes de envio e 64 de leitura por anel. Exigir o retorno à linha de base e contabilizar a página principal apenas se permanecer viva.

Numerar os controles de host de 1 a 12 conforme a conferência funcional. O caso 13 rejeita a largura inválida. Os casos 14 a 19 repetem as alterações de arena. Os casos 20 a 26 invertem uma palavra do recibo de transferência por processo. O caso 27 retira o dispositivo. Construir os controles em cópias isoladas da revisão de prova, uma alteração por vez. Verificar o módulo incorporado e preservar os erros e as medições de cada execução. Não substituir resultados que falharam.

Comparar os [21 casos e 26 negativos funcionais](<../evaluation/2026-12-30-vrm-04-sim.txt>) aos resultados do M1. Repetir os [eventos do anel](<native-arenas.md#anel-de-transferências-em-vrm-04>) em blocos de 64, 128 e 256 threads. Usar duas entradas físicas distintas em cada largura.

- Na operação 10, capturar os primeiros 16 bytes da linha publicada e da candidata após a verificação do último passo. Exigir a devolução das três páginas antes de autorizar os seis buffers do anel. A extensão opcional do protocolo deve usar as autorizações 106 a 113. A operação padrão conserva a sequência anterior.
- Na operação 2, ler as oito primeiras marcas e a primeira época de cada revisão após o segundo passo de 257 linhas. Manter a página principal viva durante as sete cópias. Conferir as amostras de VRM-03 e os novos campos de transferência.
- Para os dois formatos, confrontar as 16 palavras do recibo com os bytes das duas fontes na ordem original, o custo observado e os contadores esperados. Rejeitar fontes trocadas, uma palavra de resposta corrompida, custo adulterado, mudança de ordem, lacuna silenciosa e confirmação tardia aceita. Recusar uma fonte curta antes de criar o anel.
- Em cada largura, exigir os dois blocos emprestados, três empréstimos e confirmação com cursor 40 (T1), revisões observadas na ordem 42 e 41 e ambas as amostras corretas (T2), cancelamento seguido por uma única devolução e recusa do evento antigo (T3). Repetir também os testes de host de cada cenário.
- Repetir os doze negativos de host, a largura 63 e as seis adulterações de VRM-03. Em processos separados de bloco 64, inverter o bit baixo de uma palavra por vez nas posições 0, 3, 7, 10, 11, 12 e 14 do recibo de transferência. Exigir `Verification` no executor e `Dispatch` no supervisor. Repetir o controle da fábrica nula.

### Reproduzir a quitação de VRM-04

Usar a [preparação de VRM-03](#reproduzir-a-quitação-de-vrm-03) até a validação cumulativa de shaders. Executar as cargas abaixo em sequência, com pressão normal e supervisor ativo. Parar no primeiro erro e guardar as saídas de cada processo.

```bash
set -e
HC_METAL_ARENA_TRANSFERS=1 target/release/hc-guard metal-arenas 64
HC_METAL_ARENA_TRANSFERS=1 target/release/hc-guard metal-arenas 128
HC_METAL_ARENA_TRANSFERS=1 target/release/hc-guard metal-arenas 256
HC_METAL_LEASE_TRACE=1 target/release/hc-guard metal
```

Em `Metal transfer`, as fontes fornecem os 16 bytes de cada revisão. A resposta contém o total de bytes dos seis buffers, os bytes enviados e recebidos, as duas revisões observadas, a quantidade de posições e empréstimos, o cursor, os contadores de confirmação, cancelamento, devolução e recusa tardia. As quatro últimas palavras guardam dois inteiros de 64 bits por revisão, em ordem de bytes do menos para o mais significativo. Comparar cada uma das duas metades com a sua fonte.

O ensaio de uma linha preserva o mesmo teto das três arenas ao copiar os dois prefixos para o host e liberar as páginas antes da reserva de transferência. Com 257 linhas, a página principal permanece viva até a leitura final. A pré-verificação cobra 16 KiB por buffer nas duas disposições. Os seis buffers de 4 KiB são compartilhados entre CPU e GPU no M1. O tamanho lógico das três posições corresponde às três páginas fixadas pelo [caminho CUDA](<native-arenas.md#anel-de-transferências-em-vrm-04>).
