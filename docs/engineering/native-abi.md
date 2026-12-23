# Prova do contrato binário na GPU

[RIG-07](<../planning/prompts/RIG-07.md>) · [Construção do módulo](<native-module.md>) · [Supervisor](<native-supervision.md>) · [Protocolo](<gpu-qualification.md>)

A entrada `hc_abi_v1` recebe o endereço de uma alocação exclusiva da placa e uma contagem `u32`. O Rust do dispositivo informa a própria interpretação do layout, lê cada campo e grava o resultado na linha correspondente. O programa de diagnóstico exige igualdade de todos os bytes e identifica a primeira diferença. O ensaio termina antes de qualquer regra ou publicação de estado.

## Reproduzir

Usar a [receita do módulo](<native-module.md#receita>) na revisão a conferir, incluindo as duas construções e a carga sem lançamento. Manter o supervisor externo, uma única carga ativa e as variáveis `proof` e `guard` da receita. Verificar admissão antes de cada execução. Em máquinas com mais de uma placa elegível, usar [seleção privada](<native-device.md#seleção-local-e-privacidade>) com `--stdin` ao fim de cada comando.

```bash
set -eu
for n in 0 1 31 32 33; do
  for block in 64 128 256; do
    for pattern in zero max alternating mixed; do
      "$guard" abi "$proof/a" "$n" "$block" "$pattern"
    done
  done
done
```

Cada comando abre uma tentativa isolada. Os 12 lotes vazios devem terminar sem permissão de reserva, alocação de quadro, leitura de retorno ou lançamento. Nos demais 48, conferir a linha `reservation_sample_us` contra uma amostra `Monitor` posterior ao pedido. O filho verifica os dois parâmetros, recebe a autorização de uso único e mede novamente a memória livre da GPU. Exigir 2.064 MiB livres no contexto, além das margens do monitor. Só então reservar 2.368 bytes e enviar a cópia integral.

Conferir o SHA-256 do PTX e a entrada da sonda na linha `diagnostic`. Em lote ativo, exigir `submitted=true`, `confirmed=true` e um único lançamento. Os eventos delimitam a operação na placa em nanossegundos arredondados para cima. O intervalo no host em microssegundos vai da primeira marca até a espera de conclusão. Cada medida admite até 100 ms. Guardar também a duração do processo inteiro, que inclui admissão e encerramento. A linha `readback` contém a cópia original completa em hexadecimal, inclusive nos controles de alteração. A confirmação final exige encerramento verificado, `live=0` e saída 0. `domain=0` vale para toda a prova.

## Contrato v1

Os [tipos compartilhados](<../../crates/schema/src/probe.rs>) usam a [representação C de Rust](https://doc.rust-lang.org/stable/reference/type-layout.html) e ordem little-endian. O [catálogo independente](<../../crates/driver/src/device/probe/mod.rs>) fixa 32 palavras `u32`. O compilador do host e o do dispositivo calculam tamanhos, alinhamentos e offsets a partir dos próprios tipos. Ambas as medições devem coincidir com o catálogo. Cada posição abaixo começa em zero, em bytes, e o fim do intervalo é exclusivo.

| Faixa no quadro | Conteúdo | Escritor permitido na GPU |
| --- | --- | --- |
| 0 a 64 | Sentinela inicial | Nenhum |
| 64 a 192 | 32 palavras do layout | Thread zero |
| 192 a 1.248 | 33 registros de entrada | Nenhum |
| 1.248 a 2.304 | 33 registros de saída | Thread de mesmo índice, somente nos campos ativos |
| 2.304 a 2.368 | Sentinela final | Nenhum |

O quadro e cada registro exigem alinhamento 8. O passo entre registros é 32. O primeiro grupo de palavras do layout contém a assinatura `HCAB`, versão 1 e ordem `0x04030201`. Seguem tamanhos e alinhamentos de registro e capacidade, offsets de todos os membros, larguras dos inteiros, tamanho e alinhamento do quadro, cinco offsets do quadro e limite 33.

| Offset no registro | Tipo ou bytes | Semântica no ensaio |
| --- | --- | --- |
| 0 | `u8` | Etiqueta livre, igual ao primeiro byte de carga útil |
| 1 | Um byte | Lacuna preservada |
| 2, 4, 8 | `u16`, `u32`, `u64` | Nível, valor e época |
| 16, 18 | Dois `u16` | Par aninhado, alinhamento 2, tamanho 4 |
| 20, 24 | `i32`, `u32` | Variação e índice de teste. O índice nunca endereça memória |
| 28 | `u16` | Na saída, `(largura_do_bloco << 6) \| thread` |
| 30 | Dois bytes | Lacuna final preservada |

O [codificador](<../../crates/driver/src/device/probe/bytes.rs>) começa com `(115 + 113 × posição) mod 256` em cada byte. Nos 26 bytes de carga útil da linha `i`, usar zero, máximo de cada tipo ou pares `55 aa` hexadecimais. Em `mixed`, usar `(i + 13 × j) mod 256` nos primeiros 18 bytes, `i − 2³¹` e `0x01234567 XOR i` nos dois inteiros finais. Antes do envio, gravar em cada byte de saída ativo o complemento do valor esperado, inclusive no dono. A ausência de escrita precisa ser detectável. Confirmar novamente todos os bytes imutáveis, inclusive a entrada, seus espaços reservados e as linhas além do comprimento.

O [despacho supervisionado](<native-dispatch.md#propriedade-e-resultado>) também usa este protocolo. O comando privado transmite cinco inteiros `u32` em ordem explícita. Conferir versão, operação, comprimento, bloco e padrão antes de atribuir tipos. A resposta leva códigos numéricos e comprimento limitado a 64 KiB. O host nunca transfere a representação de uma enumeração ou um ponteiro de sua memória como dado da sonda. O dono da linha é obtido dos [registradores físicos do NVPTX](https://doc.rust-lang.org/nightly/core/arch/nvptx/index.html). Há um único bloco e no máximo 33 threads ativas.

## Controles negativos e recuperação

Executar separadamente os comandos abaixo. Cada controle deve terminar com código 1, sem `load=ok`, e indicar `Control` junto à diferença prevista. Conferir o retorno original íntegro antes da alteração. O teste muda um único bit em uma cópia no host depois de liberar os recursos da placa. Uma divergência preexistente aparece como `Original` e invalida a medição.

```bash
for field in version offset size alignment order prefix suffix gap1 gap2 input owner field unused; do
  n=33
  if test "$field" = unused; then n=32; fi
  rc=0
  "$guard" abi "$proof/b" "$n" 256 mixed --inject "$field" || rc=$?
  test "$rc" = 1 || exit 1
done
```

| Controle | Primeira diferença prevista |
| --- | --- |
| version, offset, size, alignment, order | Palavras 1, 11, 3, 4 e 2 da tabela, com o mesmo tamanho de quadro |
| prefix, suffix, gap1, gap2 | Bytes 0, 2.367, 1.249 e 1.279 |
| input, owner, field, unused | Bytes 192, 1.276, 1.256 e 2.272 |

Recusar ainda contagens 34 e 4.294.967.295, bloco 32, parâmetro malformado, comando de alteração sem byte elegível e seletor vazio. Uma imagem antiga com `hc_probe_v1` falha antes da seleção. Uma GPU oculta com `CUDA_VISIBLE_DEVICES=-1` bloqueia a execução da imagem válida. Os [testes de controle](<../../crates/driver/src/device/probe/tests/mod.rs>) invertem individualmente os 2.368 bytes e simulam falhas de reserva, submissão, espera e destruição. Diante de uma diferença real, suspender toda a versão, conservar o primeiro rastro e retornar ao par anterior de binário e módulo. Repetir com uma nova admissão após a correção.

## Inventário de operações inseguras

Somar este inventário aos de [módulo](<native-module.md#inventário-de-operações-inseguras>) e [dispositivo](<native-device.md#inventário-de-operações-inseguras>). O [adaptador de execução](<../../crates/driver/src/device/bindings/context/execution.rs>) carrega os símbolos pela tabela tipada. A [transferência](<../../crates/driver/src/device/probe/dispatch.rs>) possui os recursos de uma única tentativa na mesma thread do contexto.

| Operação | Precondições e verificação |
| --- | --- |
| [Entrada e argumentos CUDA](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__EXEC.html) | `cuFuncLoad` prepara a função viva. `cuFuncGetParamCount` e `cuFuncGetParamInfo` exigem duas posições, 0 e 8, de larguras 8 e 4. `cuLaunchKernel` recebe dois argumentos locais vivos até o retorno, sem memória compartilhada dinâmica. Só os valores de endereço de dispositivo e comprimento chegam à função. |
| [Reserva e cópias](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__MEM.html) | `cuMemAlloc_v2` recebe tamanho fixo. Verificar endereço não nulo, alinhamento, fim representável e tamanho idêntico antes de usar. `cuMemcpyHtoD_v2` e `cuMemcpyDtoH_v2` recebem fatias integrais inicializadas. Confirmar o envio por `cuCtxSynchronize` antes do lançamento. Só baixar após concluir. `cuMemFree_v2` consome a base uma única vez. |
| [Eventos](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__EVENT.html) | `cuEventCreate` cria início e fim com sincronização bloqueante e medição ativa. `cuEventRecord` usa a [fila privada do lançamento](<native-dispatch.md#inventário-de-operações-inseguras>). Exigir `cuEventSynchronize` e `cuStreamSynchronize` no fim e `cuEventElapsedTime_v2` finito e não negativo. `cuEventDestroy_v2` consome o fim antes do início. |
| [Drenagem](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__CTX.html) | Após erro com atividade pendente, exigir `cuCtxSynchronize` antes da liberação. Na incerteza, delegar os recursos em voo ao encerramento do contexto, registrar `-2` nas liberações adiadas e reprovar. Conservar o primeiro erro e cada resultado de limpeza. |
| [Kernel](<../../kernels/probe/abi.rs>) | Exportação única. Filtrar limite e thread antes de calcular endereços. Escrita volátil da tabela pela thread zero. Leituras e escritas voláteis escalares em registros disjuntos com campos inicializados e alinhados. As threads excedentes encerram sem acesso. |

As sondas qualificam somente os vetores fixos desta versão. A etapa de segurança de memória do roteiro tem sua própria matriz com ferramentas de diagnóstico. Um resultado correto aqui não estabelece desempenho ou segurança de uma simulação.
