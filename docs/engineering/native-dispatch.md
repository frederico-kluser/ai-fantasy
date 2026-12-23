# Despacho de diagnóstico na GPU

[RIG-08](<../planning/prompts/RIG-08.md>) · [Módulo](<native-module.md>) · [Prova de ABI](<native-abi.md>) · [Admissão](<native-supervision.md>) · [Protocolo de aceite](<gpu-qualification.md>)

O [executor](<../../crates/driver/src/device/probe/dispatch.rs>) qualifica uma operação inteira e limitada. A entrada Rust `hc_dispatch_v1` lê um vetor fixo e registra o resultado e o dono físico de cada linha. O supervisor só aceita bytes do módulo revisado depois de verificar o encerramento. O teste não recebe uma regra de simulação, código externo ou dados de campanha.

## Reproduzir a série física

Na revisão exata, preparar o [ambiente nativo](<native-build.md>), a [inspeção](<native-device.md>) e as duas construções da [receita de carga](<native-module.md#receita>). Conservar `proof` e `guard` da receita no mesmo shell. Repetir a [matriz de ABI](<native-abi.md#reproduzir>) para a imagem que contém ambas as entradas. Usar o monitor externo e uma única carga por vez. Conservar os rastros desde a primeira tentativa e interromper a série se uma medição ou uma etapa falhar.

Cada comando abaixo tem uma admissão, um filho e um contexto. A seleção automática requer uma única GPU elegível. Para seleção explícita, enviar somente o seletor local por entrada privada e acrescentar `--stdin`. Omitir o seletor de históricos e relatórios. Cada linha do rastro contém a unidade no nome ou representa um número de bytes, um contador ou uma máscara. Os tempos de evento servem para verificar o teto de 100 ms por lote.

### T1 · Verificar a escrita e os limites

```bash
set -eu
out=$(mktemp -d)
for n in 0 1 31 32 33 1025; do
  for b in 64 128 256; do
    "$guard" dispatch "$proof/a" "$n" "$b" >"$out/vector-$n-$b"
  done
done
```

- O comprimento zero admite inspeção, contexto e ligação. Requer `grid=0`, `bytes=0`, `created=3 closed=3`, `launches=0 live=0`. Sem autorização de reserva, vetor, fila, eventos ou dados de retorno.
- Para os outros casos, exigir `grid=ceil(n/b)`, uma cópia de entrada, uma submissão e uma conclusão. O rastro deve ligar `sha256` e `entry=hc_dispatch_v1` às dimensões, à contagem e à tentativa. Conferir `submitted=true confirmed=true`, `fallback=false` e a máscara 63 nas duas colunas. O verificador Rust confere todos os bytes antes de imprimir `readback`. É possível repetir a conferência com a tabela a seguir.
- Em ensaios separados, 1.026 ou 4.294.967.295 itens e bloco 32 devem falhar com código 1. Comprimento decimal fora de `u32`, negativo ou opção não reconhecida deve falhar com 2. Recusar módulo anterior, ausência ou renomeação de cada exportação e lista de entradas divergente antes de selecionar a placa. Com a imagem válida, `CUDA_VISIBLE_DEVICES=-1` deve impedir a operação.

### T2 · Confirmar o aborto

```bash
for n in 1 31 32 33 1025; do
  for b in 64 128 256; do
    log="$out/abort-$n-$b"
    rc=0
    "$guard" dispatch "$proof/b" "$n" "$b" --inject sync >"$log" 2>&1 || rc=$?
    test "$rc" = 1
    grep -Fq 'abort stage=InjectedWait code=-8 cleanup=[0, 0, 0] published=0' "$log"
    grep -Fq 'submitted=true confirmed=false' "$log"
    grep -Fq 'created=63 closed=63 fallback=true sync_control=true' "$log"
    grep -Fq 'release=[0, 0, 0, 0, 0]' "$log"
    grep -Fq 'domain=0 live=0' "$log"
    if grep -Eq '^(readback|load)=' "$log"; then exit 1; fi
  done
done
```

O controle só pode ocorrer após submissão real, marca final e sincronizações bem-sucedidas. O executor introduz a falha local `InjectedWait` com código reservado `-8` antes de aceitar a confirmação, consultar a duração no dispositivo ou baixar bytes. O tempo de GPU zero neste caminho significa que o tempo ficou sem leitura. O controle exercita o aborto e a drenagem sem provocar falha física na placa. Uma falha real de evento ou fila tem prioridade e reprova o ensaio. Os [testes de sequência](<../../crates/driver/src/device/probe/tests/execution.rs>) também simulam erros vindos das próprias chamadas. Para zero itens, `--inject sync` é inválido.

### T3 · Conferir 100 ciclos

```bash
i=0
while test "$i" -lt 100; do
  case $((i % 3)) in
    0) b=64 ;;
    1) b=128 ;;
    2) b=256 ;;
  esac
  i=$((i + 1))
  log="$out/cycle-$i-$b"
  "$guard" dispatch "$proof/a" 33 "$b" >"$log"
  grep -Fq 'created=63 closed=63 launches=1 live=0' "$log"
  grep -Fq 'release=[0, 0, 0, 0, 0]' "$log"
  grep -Fq 'submitted=true confirmed=true' "$log"
done
```

Exigir 100 encerramentos em ordem, 600 aquisições e 600 liberações, sem erro de driver ou resultado divergente. A conferência ocorre no filho, na própria thread, antes que o sistema operacional recupere os recursos do processo. O supervisor aguarda a saída e o fim do coletor antes de confirmar sucesso. O teste físico mede contextos em processos novos. Testes com adaptadores de memória repetem 100 operações no mesmo objeto para verificar a sequência lógica de posse.

## Oráculo v1

O [vetor do host](<../../crates/driver/src/device/probe/vector.rs>) e o [kernel](<../../kernels/probe/dispatch.rs>) usam palavras `u32` little-endian. O único ponteiro transmitido ao kernel indica a base em memória de dispositivo. O segundo parâmetro é a contagem. Para `n` positivo, o quadro ocupa `128 + 16 × n` bytes, até 16.528. Reservar 16 palavras em cada ponta como sentinelas. A linha `i` começa no byte `64 + 16 × i`. Todas as operações de dados a seguir preservam só os 32 bits baixos.

| Posição | Valor esperado |
| --- | --- |
| Palavra global `j` antes dos campos ativos | `0xac5100e7 XOR (j × 0x01234567)` |
| Linha + 0 | Entrada `x`. As quatro primeiras valem 0, `0xffffffff`, `0x80000000` e `0x55aa55aa`. Para `i ≥ 4`, `(i × 0x10203041) XOR 0xdeadbeef` |
| Linha + 4 | Saída `y`. Girar `3 × x + i + 0x13579bdf` sete bits à esquerda e aplicar XOR com `0xa5a55a5a` |
| Linha + 8 | Dono. Somar `grid × 2²⁴`, `largura × 2¹³`, `bloco × 2⁸` e `thread` observados na GPU |
| Linha + 12 | Preservar a sentinela da palavra global |

Antes do envio, gravar em `y` e no dono os complementos dos valores esperados. Assim cada byte de saída precisa ser escrito. A thread ativa só pode escrever seus dois campos. Além do comprimento, encerrar antes de calcular endereços. A única variação permitida entre geometrias fica no dono físico. O teste de 1.025 itens com bloco 64 exige as palavras hexadecimais abaixo.

| Índice | Entrada | Saída | Dono |
| ---: | --- | --- | --- |
| 0 | `00000000` | `0e68b5d3` | `11080000` |
| 1 | `ffffffff` | `0e68b4d3` | `11080001` |
| 63 | `29466110` | `30fafd1d` | `1108003f` |
| 64 | `d6a1aeaf` | `3bf14c11` | `11080100` |
| 1.024 | `5e6cbaef` | `eb4d0c4d` | `11081000` |

## Propriedade e resultado

O [dono do contexto](<../../crates/driver/src/device/link/mod.rs>) e a transferência mantêm [máscaras de recursos](<../../crates/driver/src/device/probe/progress.rs>). Cada recurso admite uma aquisição e uma liberação nesta tentativa. Os valores em `created` e `closed` são somas de bits, não quantidades de objetos. `live` conta os bits adquiridos sem baixa positiva.

| Ordem | Recurso | Bit | Liberação e prova |
| ---: | --- | ---: | --- |
| 1 | Contexto próprio | 1 | Destruir por último e exigir ausência de contexto corrente e primário ativo |
| 2 | Módulo | 2 | Descartar os dois empréstimos de função antes de descarregar |
| 3 | Buffer completo | 4 | Consumir a base exata após terminar toda escrita e cópia |
| 4 | Fila privada | 8 | Destruir após os eventos e antes de liberar o buffer |
| 5 | Evento inicial | 16 | Destruir após o evento final |
| 6 | Evento final | 32 | Destruir primeiro após verificar a conclusão da fila |

`release` contém os códigos de drenagem extraordinária, destruição do evento final, destruição do evento inicial, destruição da fila e liberação do buffer. `fallback` distingue uma drenagem efetuada de uma etapa dispensada. Em erro, `cleanup` conserva os códigos de descarga do módulo, destruição do contexto e conferência de inatividade. Em falha da drenagem, `-2` registra liberação delegada ao encerramento do contexto. Essa liberação fica sem crédito na máscara. Nunca usar um recurso pendente ou dar baixa por suposição.

O [canal privado](<../../crates/driver/src/bin/hc-guard/linux.rs>) exige que cada resposta devolva o digest de 64 caracteres e as mesmas cinco palavras do pedido, inclusive operação, geometria e controle. O [cabeçalho v3](<../../crates/driver/src/device/link/wire.rs>) contém 24 palavras de 64 bits em ordem fixa. Antes de reservar memória de retorno no supervisor, conferir identidade, estados, tamanhos, códigos, máscaras e limites. Calcular o tamanho pelo pedido local. Um erro de protocolo deixa a situação dos recursos desconhecida. Manter a execução bloqueada.

## Inventário de operações inseguras

Conservar os inventários da [seleção](<native-device.md#inventário-de-operações-inseguras>), [carga](<native-module.md#inventário-de-operações-inseguras>) e [ABI](<native-abi.md#inventário-de-operações-inseguras>). As operações abaixo detalham as mudanças no [adaptador de execução](<../../crates/driver/src/device/bindings/context/execution.rs>) e no kernel.

| Operação | Precondições e verificação |
| --- | --- |
| Resolução e argumentos | `cuModuleGetFunction` resolve ambos os nomes estáticos e exige duas funções distintas do mesmo módulo. `cuFuncGetAttribute` exige versão 89 nas duas. Conferir as larguras e os offsets da função selecionada e exigir a igualdade do pedido no lançamento. Um vetor de 140 itens e o quadro de ABI têm ambos 2.368 bytes. A troca é proibida mesmo nessa colisão. |
| [Cópia de entrada](https://docs.nvidia.com/cuda/cuda-driver-api/api-sync-behavior.html) | Memória paginável do host pode devolver o controle antes do fim do DMA. Exigir `cuCtxSynchronize` após `cuMemcpyHtoD_v2` no contexto exclusivo antes de usar a fila independente. A cópia de volta usa `cuMemcpyDtoH_v2` após os dois sinais de conclusão. |
| [Fila](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__STREAM.html) | `cuStreamCreate` recebe uma saída exclusiva inicialmente nula e `CU_STREAM_NON_BLOCKING`. O mesmo identificador vivo é obrigatório em `cuEventRecord`, `cuLaunchKernel` e `cuStreamSynchronize`. Conferir o evento final e a fila em separado. `cuStreamDestroy_v2` recebe o identificador uma vez, com o empréstimo já encerrado. |
| [Execução](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__EXEC.html) | A configuração unidimensional é fixa em Y e Z. O host confere o tamanho real e o alinhamento da reserva e submete de 1 a 17 blocos. O frame permanece vivo até a sincronização. Se a confirmação falhar, exigir uma drenagem do contexto antes de reutilizar ou liberar. |
| [Registradores e acesso à memória](https://doc.rust-lang.org/nightly/core/arch/nvptx/index.html) | `_grid_dim_x`, `_block_dim_x`, `_block_idx_x` e `_thread_idx_x` vêm do dispositivo. Conferir os limites antes de formar o ponteiro para a linha. Uma leitura volátil e duas escritas voláteis de palavras alinhadas por thread ativa. Sem redução nem escrita compartilhada. |

Em falha, preservar o rastro completo, a primeira discrepância e o estado da liberação. Parar os consumidores e restaurar a última revisão integrada do driver, do módulo e do manifesto juntos. Retomar com admissão nova e repetir a matriz afetada. Estes ensaios medem o executor mínimo de diagnóstico. A qualificação de memória do simulador e os benchmarks de mundos permanecem nas respectivas etapas.
