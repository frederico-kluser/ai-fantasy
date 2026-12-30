# Arenas de memória do dispositivo

[VRM-02](<../planning/prompts/VRM-02.md>) · [VRM-03](<../planning/prompts/VRM-03.md>) · [VRM-04](<../planning/prompts/VRM-04.md>) · [Cálculo e admissão](<native-memory.md>) · [Qualificação v2](<functional-qualification.md>)

## Plano de testes anterior à coleta

Usar uma linha da sonda `hc_memory_v1` com blocos de 64, 128 e 256 threads. Reservar uma página de 2 MiB para cada classe, persistente, temporária e de transferência. Comparar as cinco fases com 6 MiB de buffers próprios, sob os [limites da máquina](<gpu-qualification.md#máquina-e-limites-de-memória>). Em VRM-02 a VRM-04, manter o PTX revisado de VRM-01. A [publicação de VRM-05](<native-publication.md>) acrescenta um formato ao mesmo kernel e repete os controles com o novo módulo.

1. **T1.** Na página temporária, intercalar 1, 255 e 257 bytes com alinhamentos de 1, 8 e 256. Esperar intervalos semiabertos [0, 1), [8, 263) e [512, 769). Usar marcadores distintos e preservar 0xd3 no alinhamento. O kernel escreve oito bytes em [776, 784). Comparar a página inteira após a execução com o desenho independente, inclusive o valor da coluna intermediária e a revisão produzida.
2. **T2.** Ocupar de 784 até o fim da página e negar mais um byte. A região de trabalho fica retida até o fim do evento. Exigir mapa inalterado na recusa e conservação dos marcadores. Em cada classe a soma de bytes úteis, alinhamento, fragmentação e livres deve ser 2.097.152.
3. **T3.** Depois de criar o índice e aquecer com um passo, repetir 10.000 passos sintéticos. Contar três alocações do driver antes do laço e as mesmas três ao final. Exigir 10.002 lançamentos confirmados, cinco permissões, o mesmo intervalo temporário a cada passo e nenhuma reserva viva na saída.

Nos controles negativos, recusar geometria inválida, margem insuficiente, evento errado, liberação precoce, contagem alterada, byte de alinhamento adulterado e lançamento faltante. Simular falha de reserva e de sincronização. Conferir que apenas bases são liberadas, uma vez por reserva, após drenagem. A falta de prova ou a primeira divergência suspende a fila. A medição do pico real e das alocações físicas permanece para a RTX.

## Mapa da reserva

O [mapa de cada arena](<../../crates/memory/src/arena.rs>) guarda até `N` blocos em ordem de deslocamento. A primeira lacuna compatível recebe a fatia e o espaço que a antecede para alinhamento. Quando a capacidade ou os descritores acabam, o pedido falha antes da mudança. A identidade privada da arena impede devolver a fatia em outra instância. Descartar a fatia sem devolvê-la mantém o espaço ocupado. A devolução transfere a posse ao evento. Só a confirmação do evento e da fila permite chamar `complete` com esse identificador.

A [sonda](<../../crates/driver/src/device/probe/dispatch/memory/arenas.rs>) usa o [plano fixo](<../../crates/memory/src/probe.rs>) e guarda as três páginas até a leitura final. O mapa distingue a lacuna reutilizável no interior da página da área livre no fim.

| Classe e instante | Regiões em bytes | Úteis | Alinhamento | Fragmentação | Livres |
| --- | --- | ---: | ---: | ---: | ---: |
| Transferência | Registro raiz [0, 112) | 112 | 0 | 0 | 2.097.040 |
| Persistente | Publicada [0, 24), candidata [24, 48), índice [48, 52) | 52 | 0 | 0 | 2.097.100 |
| Temporária com evento pendente | T1, oito bytes em [776, 784) e bloco final | 2.096.889 | 263 | 0 | 0 |
| Temporária após conclusão | T1 e bloco final, lacuna [769, 784) | 2.096.881 | 256 | 15 | 0 |

O laço solicita apenas a fatia de oito bytes. Exige que volte à posição 776 antes de reaproveitar o registro de comando. O índice é fixo e cada passo parte da mesma linha publicada. São operações sintéticas sobre a mesma entrada. A conferência inclui a saída final e os eventos dos 10.002 lançamentos. Uma falha aborta o laço. O supervisor conserva o último estado publicado.

## Referências e gerações em VRM-03

A fatia detém a posse do intervalo. Uma [referência](<../../crates/memory/src/arena/access.rs>) identifica a arena, a posição estável, a geração e o comprimento. Copiar a referência mantém a identidade, sem prolongar a reserva. A posição lógica permanece estável mesmo quando a ordenação dos blocos muda. Reduzir permissões só pode remover direitos. Converter uma chave exclusiva de escrita em chave de leitura deixa a referência sem direitos.

O driver vincula a arena a uma única base antes de formar endereços. Acesso novo requer uma posição viva da geração correspondente. O intervalo deve ser não vazio e caber na fatia. A operação tipada verifica também produto, tamanho e alinhamento. O limite da página, os intervalos e as somas de endereços usam aritmética verificada. A camada de aplicação nunca recebe endereços nem referências físicas.

| Ensaio | Entrada e prova de falha | Resultado exigido |
| --- | --- | --- |
| T1 | A ocupa [776, 784) na posição 3. Pedir nova leitura durante a espera. Confirmar o evento e reutilizar os mesmos bytes em B. Tentar escrita, leitura indireta e acesso tipado pela referência antiga. | Recusa durante a espera e após o reúso. Apenas B pode ser resolvida. Conferir a página e as duas bordas. |
| T2 | Solicitar dois bytes a partir de `u64::MAX`, trocar arena, trocar base, remover direitos e tentar restaurá-los com uma conversão. | Recusar antes da construção do endereço, sem tocar no destino. |
| T3 | Iniciar a posição com `u64::MAX - 10_000`. Reutilizá-la dez mil vezes e completar a última transferência. | Registrar a geração máxima e aposentar a posição. A próxima reserva falha por falta de descritores, mesmo com espaço livre. |

A devolução inicia a espera e veda novos acessos. A operação autorizada mantém o intervalo reservado até a conclusão do evento e da fila. Um evento alheio não o libera. A geração avança uma vez por conclusão. No limite, outra posição ainda utilizável pode ocupar o intervalo. Reconstruir a arena cria uma identidade distinta.

No [Metal](<native-metal.md#supervisão>), a prova complementar de T1 a T3 usa a coluna temporária de 257 épocas na posição 4, deslocamento 6.824. A primeira geração é a penúltima de 64 bits. Duas execuções físicas por largura bastam para exercitar a transição. Repetir `target/debug/hc-guard metal` no Mac e exigir três registros com as mesmas gerações e a aposentadoria confirmada. A matriz completa de dez mil ciclos abaixo se refere ao programa de arenas CUDA.

## Anel de transferências em VRM-04

O [anel](<../../crates/memory/src/ring.rs>) acompanha duas posições de dados e uma terceira exclusiva para confirmações. Cada posição ocupa uma página de 4 KiB de RAM fixada. A construção arredonda cada bloco para páginas inteiras, soma o controle e recusa mais de 256 MiB antes de reservar os metadados. O [plano](<../../crates/memory/src/probe.rs>) cobra 12.288 bytes de RAM fixada apenas em `download`. Essa fase também exige 4.218.880 bytes de RAM comum para as duas cópias das leituras, candidata, página temporária e registro final. O pico próprio previsto em RAM é 4.231.168 bytes. Os 6 MiB de VRAM das três arenas permanecem nas cinco fases. O supervisor soma os demais consumos e aplica os limites de admissão a cada tentativa.

A primeira posição livre recebe a cópia. A [identificação da transferência](<../../crates/memory/src/ring/transfer.rs>) associa anel, posição, geração, revisão, direção e evento. Um evento em uso não pode identificar outra cópia em voo. O resultado pronto admite vários [empréstimos independentes](<../../crates/memory/src/ring/lifecycle.rs>). Cada leitura exige seu próprio token, que não pode ser clonado. Só a devolução explícita do último token libera o bloco. Uma posição devolvida muda de geração ou é aposentada ao atingir o limite de 64 bits. A tabela tem tamanho fixo durante todo o ciclo.

O [ensaio](<../../crates/driver/src/device/probe/dispatch/transfers.rs>) usa os primeiros 16 bytes da linha publicada como revisão 41 e os primeiros 16 da candidata como revisão 42. A ordem observada é a ordem em que o host aguarda os eventos. O teste independe de qual cópia terminou primeiro no dispositivo.

| Eventos lógicos | Cópias de 16 bytes | Verificação |
| --- | --- | --- |
| 1, 2 | Enviar 41 e 42 às posições 0 e 1. | Confirmar as duas escritas antes das leituras. |
| 4, 3 | Pedir 41 e 42 nessa ordem e aguardar 42 antes de 41. | T2 exige `Gap { cursor: 40 }` ao tentar avançar direto a 42. A sequência 40, 41, 42 deve passar. Cada resposta preserva a revisão de origem. |
| 5 | Enviar 16 bytes 0xac pela posição 2. | T1 mantém dois empréstimos de 41 e um de 42. A fila de dados devolve `Full { cursor: 40 }` e a confirmação passa. Devolver o primeiro empréstimo de 41 ainda mantém a fila cheia. |
| 6, 7 | Após a segunda devolução de 41, pedir outra leitura de 41, cancelá-la e ler 42 na posição reciclada. | T3 mantém o leitor original de 42. O cancelamento só libera a posição ao confirmar 6. Repetir a confirmação de 6 durante 7 deve produzir `Stale`. Conferir os dois resultados de 42. |

As três escritas totalizam 48 bytes do host para a placa. As quatro leituras, incluindo a cancelada, totalizam 64 bytes de volta. Essas contagens cobrem apenas o anel. A verificação da candidata e da página temporária continua separada.

## Fronteira do driver e operações inseguras

O [adaptador](<../../crates/driver/src/device/bindings/context/execution/arenas.rs>) exige bases alinhadas a 256 bytes e confere limites, extensão e alinhamento de cada coluna antes de enviar o registro. Somente as bases entram na tabela de liberação. O endereço passado ao kernel corresponde ao início do registro raiz. A reserva de transferência tem 2 MiB, mas o registro expõe só 112 bytes.

- O preenchimento da página e dos marcadores usa a fila padrão. A cópia inicial tem o tamanho da fatia publicada. A sincronização do contexto precede o primeiro lançamento. Os marcadores de T1 valem 0x11, 0x22 e 0x33. O último bloco usa 0x44.
- Cada passo escreve exclusivamente na candidata e no temporário. A confirmação do evento e da fila antecede o reúso. A cópia de volta lê a candidata e a página temporária inteira para dois destinos exclusivos. Na falha com operação pendente, a [drenagem](<../../crates/driver/src/device/probe/dispatch.rs>) antecede a liberação. Se a drenagem falhar, o contexto é invalidado.
- Após o último lançamento, o [adaptador de cópias](<../../crates/driver/src/device/bindings/context/execution/pinned.rs>) reutiliza os três intervalos de 16 bytes em [0, 48) do registro raiz. Cada origem exige uma escrita confirmada nessa região. Assim, os endereços anteriores nunca entram na resposta. Cada via tem uma página obtida por `cuMemAllocHost_v2`, uma fila e um evento próprios. `cuEventSynchronize` e `cuStreamSynchronize` precisam confirmar a cópia antes da leitura ou devolução.
- Em falha de envio, registro ou espera, suspender a reutilização e drenar o contexto. Se a drenagem não comprovar o fim das operações, deixar os recursos incertos para a destruição do contexto e do processo. Em encerramento normal, destruir cada evento e fila e devolver cada página uma única vez com `cuMemFreeHost`. O total das páginas devolvidas precisa coincidir com o das alocadas.

## Formato da resposta CUDA

A resposta de `--arenas` tem 2.097.600 bytes. Os primeiros 128 bytes seguem o [formato de VRM-01](<native-memory.md#kernel-e-oráculo>) com 13 leituras de 64 bits e a candidata de 24 bytes. A página temporária ocupa os próximos 2.097.152 bytes. A partir do deslocamento 2.097.280 vêm 40 palavras de 64 bits em ordem little-endian. O [oráculo](<../../crates/driver/src/device/probe/memory/arena.rs>) confere todas as palavras e todos os bytes da página.

| Palavras a partir de zero | Conteúdo na ordem de gravação | Valor esperado |
| --- | --- | --- |
| 0 a 2 | RAM fixada em bytes, bytes enviados, bytes recebidos | 12.288, 48, 64 |
| 3 a 4 | Ordem de observação das revisões | 42, 41 |
| 5 a 7 | Posições de dados retidas, empréstimos, cursor na recusa | 2, 3, 40 |
| 8 a 11 | Confirmação pela via reservada, cancelamento, retorno após evento, confirmação tardia recusada | 1, 1, 1, 1 |
| 12 a 15 | Amostras de 16 bytes das revisões 41 e 42 | Entrada e candidata em ordem de revisão |
| 16 a 31 | Mapas da persistente, transferência, temporária pendente e temporária liberada | Quatro contagens por mapa na [ordem da tabela](<#mapa-da-reserva>) |
| 32 a 37 | Posição, deslocamento, gerações inicial e final, recusas, aposentadoria | 3, 776, `u64::MAX - 10_000`, `u64::MAX`, 10.000, 1 |
| 38 a 39 | Chamadas explícitas a `cuMemAlloc_v2` antes e depois do laço | 3, 3 |

O relatório mostra as amostras em hexadecimal na ordem dos bytes em memória. Ambas começam por `79d3d3d3d3d3d3d3`. A época de 41 é `b979379e157c4a7f`. A de 42 deve ser `e92f37efc6b3c24f`, `e92f37efc6b3024f` ou `e92f37efc6b3824e` para 64, 128 ou 256 threads, respectivamente. A sobrecarga interna do driver e o pico físico exigem medição na RTX.

## Reproduzir

No Linux, usar as [ferramentas fixadas](<native-build.md>) e executar em sequência.

```bash
cargo test --frozen -p hermeneutic-memory
cargo test --frozen -p hermeneutic-driver --lib arena
cargo test --frozen -p hermeneutic-driver --lib transfers
cargo test --frozen -p hermeneutic-driver --lib pinned
cargo test --frozen -p hermeneutic-driver memory
```

Para a prova funcional, exportar o commit ensaiado para um diretório vazio. Somente nessa cópia, aplicar em ordem a [adaptação de teste](<../evaluation/2026-12-30-vrm-02-harness.txt>), os [controles de VRM-03](<../evaluation/2026-12-30-vrm-03-controls.txt>) e os [controles de VRM-04](<../evaluation/2026-12-30-vrm-04-controls.txt>).

```bash
set -eu
git apply docs/evaluation/2026-12-30-vrm-02-harness.txt
git apply docs/evaluation/2026-12-30-vrm-03-controls.txt
git apply docs/evaluation/2026-12-30-vrm-04-controls.txt
cargo build --frozen -p hermeneutic-driver --bin hc-sim
```

Na [instalação isolada](<../evaluation/2026-12-28-vrm-01-preview.md#como-repetir>), montar essa árvore somente para leitura em `/trial`. Manter as variáveis do simulador da receita. Rodar um caso de cada vez. Conferir `pinned_previsto=0` em `upload`, `index`, `warm` e `step`, seguido por `pinned_previsto=12288` em `download`. Conferir também a linha `ring` com os dados das 16 primeiras palavras.

```bash
set -eu
bin=/trial/target/debug/hc-sim
modules=/trial/kernels/probe/reviewed
for block in 64 128 256; do
  timeout 180 "$bin" arenas "$modules" "$block"
done
```

Executar separadamente o bloco 63 e depois o bloco 64 com `--gap` ou `--counter`, uma alteração por ensaio. Os três comandos devem sair com código 1 e indicar respectivamente `Block`, `Gap(129)` e `Completion`.

Para VRM-03, testar separadamente o bloco 64 com `--left`, `--right`, `--generation` e `--retired`. Os dois primeiros alteram as bordas da posição de trabalho e devem retornar `Gap(903)` e `Gap(912)`. Os dois últimos alteram uma palavra do histórico de gerações e devem retornar `Completion`. Todos devem sair com código 1.

Para VRM-04, executar um controle por processo na mesma instalação. Cada um deve sair com código 1. Os cinco primeiros mudam o registro de controle e devem retornar `Completion`. Os dois últimos alteram o primeiro byte da época de cada revisão. Exigir `Field(2097384)` para 41 e `Field(2097400)` para 42.

```bash
for flag in --peak --order --cursor --cancel --late --rev41 --rev42; do
  case "$flag" in
    --rev41) expected='Field(2097384)' ;;
    --rev42) expected='Field(2097400)' ;;
    *) expected=Completion ;;
  esac
  status=0
  output=$(timeout 180 "$bin" arenas "$modules" 64 "$flag" 2>&1) || status=$?
  printf '%s\n' "$output"
  test "$status" -eq 1 || exit 1
  printf '%s\n' "$output" | grep -Fq "recusado $expected block=64" || exit 1
done
```

Na RTX, quitar as fichas em ordem a partir de VRM-01. Usar o código original com o supervisor da [receita física](<native-memory.md#reproduzir-na-placa>), os mesmos limites, o monitor independente e um processo por caso.

```bash
set -eu
for block in 64 128 256; do
  "$guard" memory "$proof/a" 1 "$block" --arenas
done
```

Exigir autorizações para transferência, persistente, temporária, índice e passo. Comparar as cinco leituras de ocupação com a previsão e registrar margens, contexto, amostras e tempos. Exigir os dois contadores iguais a três, confirmação, 10.002 lançamentos e zero recursos vivos. Confrontar o registro do anel com os eventos e as cópias das duas revisões. Medir a RAM fixada durante as operações e conferir sua liberação, pois uma amostra após a devolução pode perder o pico. Parar na primeira diferença, preservar o rastro e restaurar o adaptador e o módulo da última revisão comprovada antes de repetir a matriz.
