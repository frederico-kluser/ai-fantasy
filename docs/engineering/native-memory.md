# Custo de memória de um lote

[VRM-01](<../planning/prompts/VRM-01.md>) · [Orçamento da máquina](<gpu-qualification.md#orçamento-verificável>) · [Admissão](<native-supervision.md>) · [Despacho](<native-dispatch.md>) · [Módulo](<native-module.md>)

O pacote [`hermeneutic-memory`](<../../crates/memory/src/lib.rs>) converte a descrição de um lote em bytes antes da primeira reserva. Um plano declara todos os buffers, com linhas, colunas, finalidade, cópias simultâneas e fases de vida. O cálculo soma o que está vivo em cada fase e compara o total com os tetos do protocolo e com uma leitura da máquina. A recusa informa a fase, o teto, os bytes que faltam e o maior perfil admissível. O pedido original permanece como foi feito.

A [sonda de memória](<../../kernels/memory/mod.rs>) executa na placa o menor lote que mantém duas revisões. Ela existe para confrontar a previsão com a medição. O driver toma fases, buffers e tamanhos do mesmo [plano](<../../crates/memory/src/probe.rs>) que o supervisor avalia. Uma reserva ausente do plano não tem como ser feita pela sonda.

## Como o custo é calculado

1. **Linhas.** Somar as linhas fixas ao produto das unidades pedidas pelas linhas de cada unidade. Uma coluna aceita até 4.294.967.295 linhas, o alcance do índice de 32 bits do dispositivo.
2. **Colunas.** Colocar cada coluna no próximo múltiplo do seu alinhamento. Recusar largura zero, alinhamento que não seja potência de dois e largura que não seja múltipla do alinhamento. Completar o fim do buffer até o alinhamento mais exigente.
3. **Reservas.** Arredondar cada reserva para 2 MiB na placa e para páginas de 4 KiB no host. A folga aparece separada dos campos.
4. **Fases.** Somar os buffers vivos multiplicados pelas cópias simultâneas. VRAM, RAM fixada e RAM comum têm somas próprias. O pico é o maior valor de cada tipo entre as fases.

Todos os produtos e somas são verificados em 64 bits. Um estouro produz `Overflow` e um índice longo demais produz `Index`. Nenhum dos dois chega a virar um tamanho menor.

### Desenho conferido à mão

O desenho abaixo tem três colunas desalinhadas, `u8`, `u64` e `u16`, com cinco linhas. O [teste](<../../crates/memory/tests/layout.rs>) compara cada posição com ele. O fim do intervalo é exclusivo.

| Bytes | Conteúdo |
| --- | --- |
| 0 a 5 | `tag`, cinco elementos de um byte |
| 5 a 8 | Três bytes de alinhamento |
| 8 a 48 | `epoch`, cinco elementos de oito bytes |
| 48 a 58 | `level`, cinco elementos de dois bytes |
| 58 a 64 | Seis bytes finais, até o múltiplo de oito |

## Tetos e recusa

Os [valores de referência](<../../crates/memory/src/admission.rs>) repetem o protocolo. O monitor de capacidade usa as mesmas constantes. A comparação é feita em todas as fases e devolve todos os tetos excedidos, com a fase que mais pede de cada um.

| Teto | O que é comparado | Limite |
| --- | --- | --- |
| `Device` | VRAM já em uso pelo trabalho, contexto e buffers | 5.120 MiB |
| `Headroom` | VRAM livre da placa depois do pico | 2.048 MiB no mínimo |
| `Buffers` | Buffers próprios, sem o contexto | 16 MiB nas sondas |
| `Rss` | RAM do grupo, incluindo a fixada | 4.096 MiB |
| `Pinned` | RAM fixada | 256 MiB |
| `Ram` | `MemAvailable` depois do pico | Acima de 10 GiB |

O custo do contexto e dos módulos entra em uma parcela separada, `context`. A sonda usa a previsão de 512 MiB do protocolo e mostra ao lado o valor medido. Com 400 MiB do processo e 6.100 MiB livres, a conta aceita 4.052 MiB adicionais e recusa 4.053 MiB. Os [testes de admissão](<../../crates/memory/tests/admission.rs>) repetem o caso com um único byte a mais em cada teto.

O maior perfil sai de uma busca binária sobre o mesmo cálculo. As posições das colunas e o tamanho já arredondado de cada reserva nunca diminuem quando o número de unidades cresce. Por isso os tamanhos aceitos formam um intervalo contínuo a partir de zero.

## Buffers da sonda

| Buffer | Memória | Linhas e tipo | Fases |
| --- | --- | --- | --- |
| `root` | VRAM | 28 palavras `u32` | Todas |
| `published` | VRAM | Três colunas por linha | `upload` a `step`. Com leitor, até `publish` |
| `index` | VRAM | Um `u32` por linha | `index` e `step` |
| `next` | VRAM | Três colunas por linha | `step` a `download` |
| `scratch` | VRAM | Um `u64` por linha | `step` |
| `queue` | VRAM | Três colunas por linha | `step` a `download`, somente com leitor |
| `staging` | RAM | Três colunas por linha | `upload` |
| `reply` | RAM, duas cópias | 13 leituras `u64`, `next` e `queue` | `download` |

O leitor conserva a revisão antiga por uma fase a mais, porque a cópia para a fila só começa depois do passo. O retorno existe duas vezes na RAM, no executor que o envia e no supervisor que o recebe. As três colunas são as do desenho anterior.

| Linhas | Leitor | `upload` | `index` | `step` | `publish` | `download` |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 a 190.649 | Não | 4 | 6 | 10 | 4 | 4 |
| 381.300 | Não | 6 | 8 | 16 | 6 | 6 |
| 1 a 190.649 | Sim | 4 | 6 | 12 | 8 | 6 |

Os valores estão em MiB de VRAM. Os maiores perfis são 381.300 linhas sem leitor e 190.649 com leitor. Uma linha a mais pede 20 MiB no primeiro caso e 18 MiB no segundo, acima dos 16 MiB permitidos.

## Calcular sem a placa

```bash
cargo xtask memory 4096
cargo xtask memory 4096 --reader
```

A ferramenta aplica somente os tetos fixos, porque não tem sensores. Cada linha `buffer=` traz finalidade, fases, cópias, bytes e folga. Cada linha `field=` traz a posição de uma coluna, os bytes de alinhamento antes dela e o tamanho dela. Seguem os totais por fase, o pico e o maior perfil. O código 0 indica um lote dentro dos tetos, 1 indica recusa e 2 indica sintaxe inválida. O supervisor repete a admissão com a leitura do momento.

## Reproduzir na placa

No Apple M1 use a [coleta de memória unificada](<native-metal-memory.md>). A sequência abaixo corresponde a CUDA em Linux.

Na revisão exata, preparar o [ambiente nativo](<native-build.md>), a [inspeção](<native-device.md>) e as duas construções da [receita de carga](<native-module.md#receita>). Conservar `proof` e `guard` da receita no mesmo shell. Usar o monitor externo e uma única carga por vez. Em máquinas com mais de uma placa elegível, usar a [seleção privada](<native-device.md#seleção-local-e-privacidade>) com `--stdin` ao fim de cada comando.

```bash
set -eu
out=$(mktemp -d)
for reader in "" --reader; do
  last=381300
  if test -n "$reader"; then last=190649; fi
  for n in 1 31 32 33 4096 65536 "$last"; do
    for b in 64 128 256; do
      "$guard" memory "$proof/a" "$n" "$b" $reader >"$out/memory$reader-$n-$b"
    done
  done
  for n in 0 "$((last + 1))"; do
    rc=0
    "$guard" memory "$proof/a" "$n" 64 $reader >"$out/refused$reader-$n" 2>&1 || rc=$?
    test "$rc" = 1
  done
done
```

São 42 medições e quatro recusas. Cada comando lê a máquina uma vez, calcula o preço e recusa antes de criar o executor. Se o lote couber, admite um filho e um contexto. As cinco fases pedem cinco autorizações. O supervisor responde a cada uma depois de uma nova amostra da NVML, com os buffers da fase anterior ainda vivos.

Em cada medição, exigir o seguinte.

- `observed` até `predicted` em todas as fases, com as linhas `phase=` e `field=` do mesmo cálculo.
- `created=63 closed=63 live=0`, `release=[0, 0, 0, 0, 0]` e `confirmed=true`. O campo `launches` vale 2 sem leitor e 3 com leitor.
- Um rastro `permit=` para cada fase, de `upload` a `download`, com a amostra posterior ao pedido.
- Uma linha `baseline` com a memória livre antes da primeira reserva e depois da última liberação, na mesma sessão. A diferença mostra o que o driver conservou.

Nas recusas com linhas demais, exigir a frase com fase, teto, bytes que faltam e maior perfil, sem nenhuma amostra posterior de trabalho. Zero linhas falha antes da leitura.

## O que cada leitura prova

| Leitura | Origem | Alcance e limite |
| --- | --- | --- |
| `observed` | `cuMemGetInfo_v2` no executor, com a fase viva | Diferença em relação à leitura anterior à primeira reserva. Acima do preço, o ensaio termina com `Peak` e a posição da fase. A tabela é impressa antes da recusa. |
| Amostras do monitor | NVML no supervisor | VRAM total do processo, com contexto e módulos. Servem para conferir a parcela `context` e a margem da placa. |
| `context_free` e `module_free` | Executor, antes e depois da carga do módulo | Custo do módulo dentro do contexto. |
| `released` | Executor, depois da última liberação | Acima da primeira leitura, outro programa liberou memória e pode ter escondido o mesmo valor do nosso consumo. O ensaio termina com `Baseline` e é inconclusivo. |
| `rss` | `/proc` no executor | Inclui o driver e o compilador do driver, muito maiores que as cópias da sonda. É informativa por fase e limitada pelo teto do grupo. |

As cópias na RAM têm uma prova separada. Um [teste](<../../crates/driver/src/device/probe/tests/execution/phases.rs>) conta os bytes reservados pela thread do executor em cada chamada ao driver. Com 4.096 linhas a revisão ocupa onze páginas exatas, sem folga que esconda uma cópia. As estruturas que descrevem o plano ocupam poucas centenas de bytes, vivem apenas durante o cálculo e pertencem à parcela do processo.

Se um pico exceder o preço, manter o teto e parar a série. Identificar a fase e a reserva responsável, incluir no plano o buffer ou a granularidade que faltava e repetir a matriz inteira. O plano corrigido passa a valer para o supervisor e para o executor ao mesmo tempo.

## Kernel e oráculo

A entrada `hc_memory_v1` recebe o endereço do registro raiz e a contagem de linhas. O [registro](<../../crates/schema/src/memory.rs>) tem 28 palavras little-endian. As seis primeiras são a assinatura `HCVM`, a versão 1, a operação, as linhas, as threads por bloco e uma palavra zero. Seguem onze endereços de coluna, com a palavra baixa antes da alta. Uma coluna que não está viva tem endereço zero. Registro ou geometria divergente encerra a thread antes de qualquer acesso a uma coluna.

| Operação | Efeito na linha `i` de `n` |
| --- | --- |
| `Index` | Gravar em `index` a permutação inversa, `n − 1 − i` |
| `Step` | Ler a linha publicada `s = index[i]` e gravar a próxima revisão por meio de `scratch` |
| `Read` | Copiar a revisão publicada para `queue` |

Na revisão nova, `tag` é o valor lido com XOR dos sete bits baixos de `i`. `level` é a soma de `level` e `tag` lidos. `epoch` gira treze bits à esquerda, soma `s` e recebe XOR com o dono físico da linha, composto por largura do bloco, bloco e thread. Assim cada linha comprova a leitura pelo índice, a passagem pelo temporário e a thread que a escreveu. O [verificador](<../../crates/driver/src/device/probe/memory.rs>) recalcula tudo no host. Confere também se os intervalos de alinhamento conservam o preenchimento `0xd3` aplicado a cada reserva.

## Inventário de operações inseguras

Somar este inventário aos de [módulo](<native-module.md#inventário-de-operações-inseguras>), [ABI](<native-abi.md#inventário-de-operações-inseguras>) e [despacho](<native-dispatch.md#inventário-de-operações-inseguras>). A novidade são as [reservas secundárias](<../../crates/driver/src/device/bindings/context/execution/slots.rs>).

| Operação | Precondições e verificação |
| --- | --- |
| [Reserva e preenchimento](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__MEM.html) | Cada posição do plano aceita uma reserva por vez, com o tamanho calculado pela própria sonda. `cuMemsetD8_v2` cobre a extensão inteira antes do uso. O contexto é sincronizado antes de cada lançamento, de cada leitura da memória livre e de cada liberação que tenha uma cópia pendente. |
| Escrita e leitura | Exigir reserva viva e comprimento idêntico ao da fatia do host. A leitura só ocorre depois da confirmação do último lançamento. |
| Endereços no registro raiz | Compostos no momento do envio a partir das reservas vivas. Os endereços nunca saem do adaptador, nem em erro ou relatório. |
| Liberação | Retirar a base do conjunto antes de chamar `cuMemFree_v2`. Uma falha em qualquer fase libera o que restou depois da drenagem. O primeiro código de erro é conservado. |
| [Kernel](<../../kernels/memory/mod.rs>) | Leituras e escritas voláteis de elementos alinhados. Cada thread escreve somente a própria linha. Um índice fora do intervalo deixa o preenchimento intacto, para que o host encontre a falha. Sem barreiras, atômicos ou reduções. |
| [Medidor de RAM](<../../crates/driver/src/device/probe/tests/heap.rs>) | Somente nos testes. O alocador repassa cada pedido ao sistema sem alterá-lo e soma os bytes por thread. |

## Controles e recuperação

Os testes de host recusam uma linha além do maior perfil, dimensões que excedem o tipo, a falta de um único byte de margem na placa e um sensor perdido, sempre com zero executores criados. Provocam uma falha em cada chamada do driver, uma por vez, e exigem o nome da etapa, nenhum buffer vivo e nenhuma liberação com cópia pendente. Recusam ainda um pico acima do preço, uma linha de base que subiu, cada campo alterado e cada byte de alinhamento tocado.

Uma falha na placa conserva o rastro e a primeira diferença. Parar os consumidores, restaurar juntos o driver, o módulo e o manifesto da última revisão integrada e repetir a matriz depois da correção. Estes ensaios medem buffers individuais. As arenas, as gerações e a retomada têm as próprias fichas a partir de [VRM-02](<../planning/prompts/VRM-02.md>).
