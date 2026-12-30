# Medir as cinco fases de memória no Apple M1

[VRM-01](<../planning/prompts/VRM-01.md>) · [Desenho da sonda](<native-memory.md>) · [Supervisão](<native-metal.md#supervisão>)

## Plano anterior à coleta

1. Conferir a posição e o preenchimento das três colunas em cinco linhas com bloco de 64. Verificar no host e na placa a permutação, o passo e a cópia para o leitor.
2. Rejeitar antes do executor zero linhas, o máximo mais um nos dois modos e bloco inválido. Repetir os testes aritméticos de estouro, 400 e 6.100 MiB e margem de um byte. Injetar preço insuficiente, divergência no índice, saída, fila e liberação incompleta em testes separados.
3. Medir 1, 31, 32, 33, 4.096, 65.536 e o máximo admitido de cada modo. Cruzar com blocos 64, 128 e 256, sem leitor e com leitor. Cada uma das 42 execuções requer cinco leituras de fase, duas ou três submissões concluídas, reservas abaixo da previsão, identidade das colunas e liberação. Comparar o conjunto de casos com a [conferência](<../evaluation/2026-12-28-vrm-01-sim.md>).

## Reproduzir no Mac

Use o [perfil físico Metal](<multiplatform-qualification.md#medição-física>) em um Apple M1. Execute um comando de cada vez. O supervisor da própria revisão deve estar disponível em `target/debug/hc-guard`. As verificações da ponte e os controles usam cópias temporárias da compilação. O diretório de coleta precisa ser novo.

```bash
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
cargo test --frozen -p hermeneutic-memory
cargo test --frozen -p hermeneutic-driver
python3 -B kernels/metal/test_build.py -v
bash kernels/metal/check.sh
out=$(mktemp -d)
bash kernels/metal/memory.sh "$out/matrix"
python3 -B docs/evaluation/2026-12-30-vrm-01-metal-controls.txt
```

Para inspecionar uma única linha da matriz, use `target/debug/hc-guard metal-memory 4096 128 --reader`. Retire o último argumento para observar o perfil de dois despachos. O comando exige macOS. A prova CUDA usa sua [própria receita](<native-memory.md#reproduzir-na-placa>).

O [coletor](<../../kernels/metal/memory.sh>) cria 49 registros em `cases.tsv` e os respectivos logs. Começa com cinco linhas em ambos os modos. Seguem as quatro recusas de contagem, uma de geometria e a matriz principal. Uma falha inesperada suspende a série. Preserve a pasta e examine a primeira diferença.

## O que cada leitura permite concluir

O [ensaio HCVM](<../../crates/driver/src/device/metal/runtime/pricing.rs>) aplica o plano comum com granularidade de 2 MiB nas reservas do dispositivo e 16 KiB na RAM do perfil. Cada recurso tem um intervalo exclusivo. `Index` gera na GPU toda a permutação inversa. `Step` usa essa permutação e o temporário para escrever a candidata. Com leitor, `Read` copia a revisão publicada após a confirmação do passo. A fila permanece intacta até essa cópia. O executor confere cada coluna, alinhamento, índice, época temporária e os cabeçalhos. O acesso compartilhado permite validar a saída mapeada diretamente. Os custos de cópias para resposta permanecem como limite conservador do plano comum.

| Campo | Interpretação |
| --- | --- |
| `context`, `pipeline`, `queue` e `baseline` | Leituras de `currentAllocatedSize` ao abrir o dispositivo, criar o pipeline, criar um comando sem submetê-lo e drenar o conjunto de objetos temporários. Essas quatro leituras precisam caber em 512 MiB. O primeiro comando pode inicializar armazenamento do driver. A última leitura fixa o custo em repouso antes dos buffers. |
| `requested`, `allocated`, `reserved` | Bytes solicitados pelo desenho das colunas, tamanho reportado pelo recurso e teto arredondado. O validador recalcula os três tamanhos de coluna e as vidas previstas em cada fase. |
| `price`, `live`, `delta`, `current` | Teto simultâneo, soma de `allocatedSize` dos recursos vivos, variação sobre a linha de base e total do dispositivo. Os dois indicadores de uso precisam caber separadamente no preço. Somá-los contaria recursos compartilhados duas vezes. A variação pode ser zero se o driver já dispunha de espaço. |
| `host_price` e `staging` | Preço de RAM e capacidade da cópia de entrada ainda viva na amostra de upload. As fases posteriores usam diretamente os buffers compartilhados. |
| `grant`, `rss`, `available`, `elapsed_us` | Amostra do supervisor em cada autorização, incluindo 90 a 94 para as cinco fases. RSS soma pai e filho e pode incluir páginas comuns duas vezes. Disponibilidade projetada após as margens. Tempo desde a transmissão do pedido, incluindo verificação no host. O prazo do comando em voo é medido separadamente pelo executor. |
| `after` | Após descartar os recursos próprios, a leitura deve coincidir com a linha de base da mesma sessão. As amostras de fase e o RSS observado limitam o alcance do parecer. O total Metal não revela toda a memória privada do driver. |

A [ponte de recursos](<../../crates/driver/src/device/metal/runtime/ffi/indirect.rs>) usa buffers compartilhados inicializados, intervalos alinhados e disjuntos do mesmo dispositivo, cabeçalho reconstruído a partir dos endereços vivos e declaração dos acessos indiretos ao codificador. Antes de ler dados mapeados, confirmar a conclusão do comando. Nenhum endereço entra no relatório. A primeira falha impede a confirmação da carga e preserva a revisão de entrada.

## Controles negativos

O [roteiro de controles](<../evaluation/2026-12-30-vrm-01-metal-controls.txt>) trabalha em cópias temporárias separadas do código. Para cada campo ele altera uma operação e usa as identidades previamente registradas do Rust, do LLVM e da biblioteca desse teste. O restante da compilação continua validado. Nenhuma cópia substitui o artefato do produto. Os controles de `tag`, `epoch` e `level` exigem primeira divergência nos deslocamentos 0, 40 e 304 da candidata de 33 linhas. O anexo do simulador incluía mais 104 bytes de telemetria antes dessas colunas. Um quarto controle injeta a resposta nula da fábrica de dispositivos e exige recusa antes de qualquer buffer ou fase. A suíte da ponte confere também alteração de fonte e de biblioteca.
