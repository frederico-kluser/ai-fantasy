# Conferir a GPU antes de criar contexto

[RIG-05](<../planning/prompts/RIG-05.md>) · [Monitor e medições](<native-supervision.md>) · [Limites bloqueantes](<gpu-qualification.md#orçamento-verificável>) · [ADR 0090](<../architecture/adr/0090-native-gpu-engine.md>)

## Simulação na placa local

A [API comum](<native-metal.md>) seleciona Metal no macOS e CUDA no Linux. Em Linux, a biblioteca usa a placa NVIDIA compatível disponível para calcular os blocos de contador e executar as cinco regras de história da API comum. Para executar os demais programas em CUDA local, abra a mesma biblioteca com `Gpu::open_local_cuda`. Os modos de história, vila e cena continuam com os mesmos kernels, limites, dados de entrada e validação dos resultados.

A versão atual tem um conjunto de módulos revisado para capacidade de computação 8.9. O supervisor precisa encontrar um único adaptador elegível. Recusa inventário incompleto, identidade duplicada, nenhuma placa compatível ou ambiguidade. O processo isolado reconfirma a identidade, a arquitetura, a ausência de contexto, a memória e a geometria antes do trabalho. O nome comercial da placa local pode variar. Essa seleção mantém o [monitor de pressão](<native-supervision.md>) e requer as mesmas ferramentas de Linux. Falha de admissão encerra o pedido.

A execução local usa o comando privado `simulate-local`, aceita apenas lotes da biblioteca e identifica o perfil como `model=local-nvidia acceptance=false`. O protocolo de resposta distingue explicitamente os dois perfis. Uma resposta local nunca satisfaz a inspeção da RTX. Para reproduzir recibos e medir o perfil de referência, use `Gpu::open` e os comandos originais de inspeção, carga e diagnóstico. A qualificação de outros alvos de compilação exige novos ensaios.

## O que uma inspeção comprova

O comando `hc-guard inspect` confere a identidade da RTX 4070 Laptop em dois inventários, a arquitetura 8.9, a capacidade de memória e os limites por lançamento. O resultado é uma fotografia da tentativa. Cada abertura futura precisa repetir a seleção e a admissão imediatamente antes de criar contexto e reservar memória. Inspeção não carrega PTX, executa kernel, abre mundo ou autoriza uma alocação posterior.

Preparar a [cadeia de construção](<native-build.md#preparar-as-ferramentas>) e as [ferramentas Linux](<native-supervision.md#o-que-está-coberto>). O perfil físico exige o driver da NVIDIA instalado em `/usr/lib/libcuda.so.1`, a NVML em `/usr/lib/libnvidia-ml.so.1`, `/sys/class/drm`, cgroup v2 e systemd de usuário. O CI executa os controles com vetores e funções substitutas, sem exigir GPU nem carregar a biblioteca NVIDIA.

```bash
cargo test --frozen -p hermeneutic-driver
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
guard="${CARGO_TARGET_DIR:-target}/release/hc-guard"
sha256sum "$guard"
"$guard" inspect
```

Conferir o código de saída e todas as linhas. Esperar `Idle`, `Admit`, uma ou mais leituras `Monitor` e uma parada `Retreat(Requested)` com instante de saída do filho. Só depois pode aparecer a linha `model=RTX4070Laptop`. A leitura da VRAM e o total do driver estão em bytes. Tempos são microssegundos desde a criação do amostrador. Uma decisão crítica fecha a tentativa mesmo que o filho já tenha respondido.

## Seleção local e privacidade

1. O supervisor usa a [consulta de inventário NVIDIA](https://docs.nvidia.com/deploy/nvidia-smi/index.html) para obter modelo e UUID em memória. Uma única candidata exata permite a seleção automática. Duas candidatas exigem um seletor. Rejeitar identidades repetidas inclusive com nomes diferentes.
2. Para selecionar explicitamente, passar **uma linha** com o UUID completo por entrada padrão, em um pipe local ou arquivo privado fora do Git. Não usar argumento, variável de ambiente, histórico, log, relatório ou captura de tela para o identificador. `LocalId` tem depuração censurada. O formato é o prefixo `GPU-` e os grupos hexadecimais 8, 4, 4, 4 e 12 separados por hífens. Recusar zero, abreviação, segunda linha e qualquer outra entrada.
3. Em uma sessão NVML da thread de telemetria, enumerar os identificadores novamente a cada amostra e obter os contadores só da identidade escolhida. Se ela desaparecer ou for duplicada, a leitura inteira falha. O ordinal zero fica reservado aos exercícios ociosos de RIG-04.
4. Conferir o escopo exclusivo antes da entrega. O supervisor escreve em pipe privado o número da tentativa em oito bytes e o seletor em 16 bytes. O próprio filho confere o grupo, o pai, a tentativa, os tetos e a ausência de outro participante antes de consultar o driver.
5. No filho, enumerar novamente pelo [driver CUDA](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__DEVICE.html). Associar por identidade e modelo, repetir a seleção na lista invertida e exigir o mesmo resultado. O contador `intel` vem das entradas DRM `cardN` do fabricante Intel. A identificação como integrada foi conferida separadamente na máquina de referência. Intel nunca é candidata. O número do dispositivo CUDA é local à enumeração.
6. Validar os [atributos de dispositivo](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__TYPES.html) e a ausência de [contexto corrente](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__CTX.html) e de [primário ativo](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__PRIMARY__CTX.html) nesse processo antes e depois da leitura. O estado de outros clientes da placa não é alterado.
7. Ler uma resposta de 136 bytes, 17 palavras de 64 bits em ordem little-endian. [O protocolo local](<../../crates/driver/src/device/profile/wire.rs>) transporta um estado e números validados, sem copiar a memória bruta de uma estrutura. O supervisor revalida larguras, contagens, arquitetura, limites e orçamento. O leitor é independente e não espera o driver na thread do monitor. Após 24 ciclos pendentes sem resposta, cancelar o filho. Manter o prazo de observação de 250 ms mesmo durante a espera.
8. Após a parada supervisionada, exigir confirmação de encerramento da NVML em até 175 ms antes de publicar o perfil. Liberação com erro ou canal desconectado reprova a inspeção.

Na máquina com uma só NVIDIA, comparar os dois modos sem expor o identificador. Com várias placas, redirecionar para a entrada de `inspect --stdin` apenas o seletor privado já escolhido pelo operador. As duas seleções precisam preservar o perfil. Os contadores de memória podem variar.

```bash
set -o pipefail
nvidia-smi --query-gpu=uuid --format=csv,noheader,nounits | "$guard" inspect --stdin
```

Para o controle negativo, executar `CUDA_VISIBLE_DEVICES=-1 "$guard" inspect` em um processo novo. A saída esperada na máquina de referência é código 1 e `Device(NoDevice)`. O inventário de monitoramento continua disponível. O filho sem dispositivo CUDA visível deve encerrar sem publicar um perfil, escolher outra placa ou recorrer a simulação na CPU.

## Capacidade e folga

O modelo é `NVIDIA GeForce RTX 4070 Laptop GPU`. Exigir arquitetura 8.9, possibilidade de bloco de 256 × 1 × 1, dimensões de grade positivas, warp de 32, memória compartilhada e multiprocessadores presentes. Registrar todos os máximos. Conferir novamente a geometria e o consumo específico de cada kernel quando ele existir.

O [total CUDA](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__DEVICE.html) e o total da memória de vídeo informado por `nvidia-smi` podem divergir. A inspeção lê diretamente [os contadores v2 da NVML](https://docs.nvidia.com/deploy/nvml-api/620/api/structnvmlMemory__v2__t.html) em bytes. O uso cobrado é a diferença entre total e livre, incluindo memória reservada. Conferir a versão e exigir que a reserva e o uso caibam individualmente nessa diferença. Os exercícios ociosos que usam a saída em MiB do utilitário continuam com o [arredondamento conservador](<native-supervision.md#sensores-e-limites>).

```text
livre_conservadora = min(livre_nvml, max(0, total_cuda - uso_cobrado))
cuda_free_min = mínimo de livre_conservadora em toda a tentativa
mínimo_para_sonda = (512 + 16 + 2048) × 1048576
```

Falhar se o total CUDA ou `cuda_free_min` ficar abaixo do mínimo. Esse cálculo pode cobrar a mesma reserva duas vezes. É uma escolha conservadora. A margem de 2.048 MiB e os outros limites do monitor continuam cumulativos. A estimativa da sonda inclui 512 MiB para contexto e módulos e 16 MiB para buffers. O comando `inspect` termina antes de criar esses recursos. A [carga supervisionada](<native-module.md>) repete o perfil no próprio filho e renova a medição antes do contexto. Mesmo depois de admitida, toda alocação continua falível.

## Inventário de operações inseguras

A única exceção de produção desta etapa está em [bindings.rs](<../../crates/driver/src/device/bindings.rs>). O pacote do driver nega `unsafe` por padrão, exige justificativa do bloco e mantém a exceção restrita ao módulo de ligação e ao [submódulo da NVML](<../../crates/driver/src/device/bindings/nvml.rs>). Os demais pacotes preservam `forbid`. Sem nova dependência Cargo. A biblioteca do sistema e sua ABI Linux x86-64 são parte da base de confiança.

| Fronteira | Contrato de posse e validade | Controle |
| --- | --- | --- |
| [dlopen e dlclose](https://man7.org/linux/man-pages/man3/dlopen.3.html) | Caminho de sistema fixo e terminado em NUL, resolução imediata, identificador não nulo de dono único. O objeto não é enviado entre threads e sobrevive à última chamada. | Biblioteca ausente, abertura real e término do processo isolado. |
| [dlsym](https://man7.org/linux/man-pages/man3/dlsym.3.html) e conversão do endereço | Tabela fechada com cada nome e assinatura C juntos. Exigir endereço não nulo antes da conversão. Nenhum ponteiro sai do adaptador. | Biblioteca incompleta, tabela física completa e consulta por cada entrada. |
| [cuInit](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__INITIALIZE.html), versão, contagem e dispositivo | Flags zero. Saídas `int` alinhadas, locais, exclusivas e inicializadas. Conferir o status antes dos valores. Converter o ordinal sem truncar. Recusar contagem conjunta acima de 128 antes de reservar a lista. | Versão vazia, zero dispositivos, ordinal excessivo e status de falha. |
| Nome e UUID v2 | Vetor de 128 bytes inicializado, comprimento exato e busca limitada pelo terminador. `CUuuid` com representação C de 16 bytes. | Identidade não escrita, inválida, repetida, ausente e ordem invertida. |
| Atributos e total v2 | Tags 1 a 8, 10, 16, 75 e 76. Saídas `int` e `size_t` distintas com conversões verificadas. Ponteiros só durante a chamada síncrona. | Limites zerados, bloco curto, arquitetura, warp e capacidade incompatíveis. |
| Contexto corrente e estado primário | Saídas separadas para ponteiro opaco, flags e indicador de atividade. Sem desreferenciar o contexto e sem retê-lo. | Consulta negada, contexto ativo simulado e dupla consulta física. |
| [Sessão NVML](https://docs.nvidia.com/deploy/nvml-api/620/api/group__nvmlInitializationAndCleanup.html) | Parear `nvmlInit_v2` e `nvmlShutdown` uma única vez na mesma thread. Liberar a biblioteca depois que a sessão sair. | Inicialização física, liberação confirmada, erro e canal interrompido. |
| [Contagem, dispositivo, UUID e memória NVML](https://docs.nvidia.com/deploy/nvml-api/620/api/group__nvmlDeviceQueries.html) | Contagem sem sinal, ponteiro opaco, vetor inicializado de 128 bytes e registro C v2 de 40 bytes alinhado a 8. Inicializar inclusive o espaço de alinhamento. A [definição de versão](https://github.com/NVIDIA/go-nvml/blob/main/pkg/nvml/nvml.h) combina tamanho e versão no byte superior. | Limite de 128, identidade ausente ou duplicada, offsets de 8, 16, 24 e 32, versão incorreta e carga impossível. |

Os [testes de telemetria](<../../crates/driver/src/device/tests/meter.rs>) conferem tamanho, deslocamentos, reserva, contagens e identidade na NVML. Os [testes da ligação](<../../crates/driver/src/device/tests/bindings.rs>) usam funções locais sem acesso aos ponteiros. Os [vetores do perfil](<../../crates/driver/src/device/tests/profile.rs>) exercitam atributos e respostas. Os [testes de supervisão](<../../crates/driver/src/bin/hc-guard/tests/inspect.rs>) cobrem perda de amostra, atraso e falha de comunicação. Uma resposta vazia ou sem isolamento não valida o hardware.

## Diagnósticos e retomada

| Sinal | Conduta |
| --- | --- |
| `NoDevice`, `Unavailable` ou `MissingSymbol` | Conferir visibilidade, instalação do driver e símbolos exigidos, respectivamente. |
| `Permission` | Conferir o acesso do usuário ao dispositivo e ao inventário. |
| `Ambiguous`, `Duplicate`, `UnknownSelector` ou `InvalidSelector` | Selecionar uma única placa conhecida e corrigir a fonte do inventário. |
| `Model`, `Capability` ou `Limits` | Corrigir a plataforma ou a geometria sem substituir a GPU autorizada. |
| `Memory`, `Headroom` ou `Gate` | Conferir o orçamento, a primeira decisão de parada e as amostras. Liberar recursos próprios. |
| `Inventory`, `Protocol`, `Context`, `Driver` ou perda da supervisão | Descartar a resposta, confirmar o encerramento do processo, investigar a causa e exigir nova admissão. |

Não existe revisão de mundo nesta inspeção. O marcador `safe=0` é exclusivo desse diagnóstico. Um erro interrompe a qualificação e preserva o último recibo válido.
