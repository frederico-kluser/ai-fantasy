# Supervisão de uma carga nativa

[RIG-04](<../planning/prompts/RIG-04.md>) · [Orçamento de memória](<gpu-qualification.md#orçamento-verificável>) · [Recuperação](<gpu-qualification.md#recuo-e-recuperação>) · [Construção](<native-build.md>)

## O que está coberto

O [monitor Rust](<../../crates/driver/src/capacity/mod.rs>) administra uma tentativa por vez. Recebe contadores, tempos monotônicos e comandos. Uma leitura saudável isolada nunca inicia um trabalho. A ferramenta [hc-guard](<../../crates/driver/src/bin/hc-guard/main.rs>) demonstra o protocolo em processos ociosos com as duas operações abaixo e também supervisiona a [inspeção da GPU](<native-device.md>). Os três diagnósticos dispensam criação de contexto CUDA, execução de regras e gravação de campanha. A [carga de módulo](<native-module.md>) repete a inspeção, exige nova leitura e cria contexto somente no filho admitido. Na [sonda de ABI](<native-abi.md>) e no [despacho](<native-dispatch.md>), o filho exige outra leitura após pedir permissão para reservar o quadro em VRAM. A [sonda de memória](<native-memory.md>) calcula o pico antes de criar o filho e pede uma permissão por fase. A revisão 41 usada nos ensaios é uma referência lógica de teste.

A política de capacidade é independente das ferramentas do sistema. O coletor de referência requer Linux com cgroup v2 e PSI, `/usr/bin/df` e `/usr/bin/nvidia-smi`. O ensaio de parada requer ainda o gerenciador de usuário do systemd e `/usr/bin/systemd-run`. A CLI de desenvolvimento roda no host sem servidor ou janela. O primeiro coletor observa o ordinal NVIDIA zero da máquina de referência. O comando `inspect` da RIG-05 acompanha o seletor estável em cada amostra.

## Executar em repouso

Preparar a cadeia Rust e conferir a margem de RAM, disco e pressão antes de construir. Manter um supervisor independente durante as cargas de qualificação. Na raiz do projeto, compilar uma vez e executar os comandos separadamente.

```bash
cargo build --release --frozen -p hermeneutic-driver --bin hc-guard
guard="${CARGO_TARGET_DIR:-target}/release/hc-guard"
sha256sum "$guard"
"$guard" observe
"$guard" exercise
```

`observe` coleta cinco leituras sem criar trabalhador. `exercise` admite um filho ocioso por tentativa e injeta valores apenas na cópia entregue à política do monitor. A memória física da máquina nunca é preenchida para forçar um limiar. Interromper o ensaio ao primeiro erro. O destino de disco observado é o diretório atual.

## Ciclo de uma tentativa

1. Criar `Monitor::new` com o último identificador durável. `Order::Observe` estabelece a linha de base dos contadores. Uma amostra isolada ainda não mede o incremento de pressão. A leitura seguinte precisa começar após a decisão anterior.
2. Submeter `Order::Begin` com o pico adicional de todas as filas, incluindo auxiliares, cópias em voo e compromissos abortáveis. Abrir a carga somente ao receber `Admit`. O campo `attempt` identifica a nova tentativa. Uma autorização vale somente para o pedido que a produziu.
3. Antes de qualquer aumento, obter uma leitura nova e pedir `Grow` com o identificador da tentativa e os bytes adicionais. Somente `Reserve` autoriza esse aumento. O monitor soma todas as promessas até o encerramento. Por prudência, uma reserva já refletida no uso medido pode aparecer duas vezes. A contabilidade fina de arenas virá na etapa VRM.
4. Observar durante a execução. `Monitor` como resultado indica continuação sem crescimento. `Confirm` aceita a identificação de uma revisão já durável, estritamente posterior e pertencente à tentativa ativa. Nenhum caminho de erro atualiza a revisão. O comando registra um fato informado pelo componente de persistência. O monitor não atesta sozinho que houve escrita durável.
5. Em `Retreat`, fechar a fila e solicitar um corte íntegro. Em `Interrupt`, sinalizar o cancelamento de imediato. O registro da decisão precede o sinal e a liberação. Em `Refuse`, o pedido não produz efeito. Ao perder o sensor, passar `None` ao monitor. Reutilizar a última leitura é proibido.
6. Confirmar `released` somente após observar a saída do filho proprietário. Repetir a linha de base e a admissão explícita. Telemetria saudável por si só nunca retoma uma tentativa. Mensagens atrasadas da tentativa anterior permanecem sem efeito.

A lógica de decisão usa inteiros em bytes e microssegundos, aritmética verificada e histórico fixo. Não aloca no caminho de cancelamento. Os contadores do host e do grupo são independentes. A fila de pressão conserva até 256 pontos, inclusive a última leitura na borda esquerda ou anterior a ela. Um intervalo que cruza a borda pode provocar interrupção conservadora. Histórico cheio, contador decrescente ou leitura vencida fecham a admissão.

## Sensores e limites

| Medida | Leitura e controle |
| --- | --- |
| RAM | Converter `MemAvailable` em KiB para bytes segundo o [procfs do Linux](https://docs.kernel.org/filesystems/proc.html). Somente admitir quando a projeção permanecer acima de 10 GiB. Em 5 GiB disponíveis ou menos, interromper imediatamente. |
| RSS e páginas fixadas | Para supervisor e filho, usar o maior entre `VmRSS` e `memory.current` por grupo. Somar `VmLck` e `VmPin` de cada processo por prudência. Os picos de 4.096 e 256 MiB incluem os auxiliares declarados e mantêm a parcela fixada dentro do RSS. Contagens de cache ou páginas compartilhadas podem se sobrepor. O orçamento declarado deve cobrir memória de driver que o sistema não discrimine. |
| Pressão | Ler `full total` da [PSI do Linux](https://docs.kernel.org/accounting/psi.html) em `/proc/pressure/memory` e `memory.pressure` dos grupos. Um incremento de 50.000 µs em 250.000 µs em qualquer série ou indicação de OOM em `memory.events` interrompe a tentativa. |
| VRAM | Em `inspect`, `load`, `abi` e `dispatch`, usar o total e a memória livre em bytes da [NVML](<native-device.md#capacidade-e-folga>). Nos exercícios ociosos com a [consulta NVIDIA](https://docs.nvidia.com/deploy/nvidia-smi/index.html), reduzir em 1 MiB a disponibilidade informada e aumentar em 1 MiB o total para cobrir a resolução da saída. Cobrar como uso toda a diferença, inclusive de terceiros. Preservar 2.048 MiB livres, teto de 5.120 MiB e no máximo 16 MiB de buffers de sonda dentro desse total. |
| Disco | Usar `df -B1 --output=avail -- .`. Depois de arquivo, diário, retenção e troca atômica, manter pelo menos 10 GiB. |

## Isolamento, prazo e prova

O [leitor](<../../crates/driver/src/telemetry/reader.rs>) usa uma thread dedicada, canais limitados a uma mensagem, consulta externa limitada e uma janela de espera de até 175 ms. Com intervalo nominal de 100 ms, a espera máxima seguinte é 125 ms. Em `simulate`, [notificações de uma posição](<../architecture/adr/0092-private-jit-cache.md>) antecipam leituras quando chegam respostas ou pedidos de alocação. Em todos os modos o orçamento é calculado a partir do horário real da leitura anterior. O prazo do leitor deixa 25 ms de margem para o limite de 250 ms. Uma resposta perdida fecha esse leitor. Uma retomada depois de perda do canal exige um leitor novo e outra admissão.

O [supervisor](<../../crates/driver/src/bin/hc-guard/linux.rs>) cria o próprio binário em um [escopo transitório](https://man7.org/linux/man-pages/man1/systemd-run.1.html) com zero swap. O teto é 128 MiB em repouso e na inspeção ou 384 MiB no filho de carga dentro do pico combinado de 512 MiB. A sonda aceita somente um filho sem descendentes. Confere que o [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) é distinto, contém somente o PID esperado e tem os tetos configurados. O identificador é lido para conferir a medição. O único alvo de cancelamento é o `Child` ainda pertencente à tentativa. A parada normal fecha a entrada do filho. A crítica usa `Child::kill`. O supervisor espera pela saída por tempo limitado e falha em atraso. Nenhum comando aceita PID externo ou reinicia a placa.

Em `exercise`, a reserva conservadora de teste é de 512 MiB de RSS, 528 MiB de dispositivo incluindo 16 MiB de sonda e 1 MiB de disco. Nenhum desses volumes é materializado. As seis tentativas fazem recuo a 10 GiB, recuo a 6 GiB, cancelamento a 5 GiB, perda de leitura, pressão de 50 ms e pausa solicitada. A admissão limitada a 12 GiB e a injeção de pressão limitada a 15 GiB usam sempre o menor valor entre o sintético e o real. Falhas naturais durante a injeção invalidam o ensaio.

A série é pré-alocada e escrita na saída padrão após o encerramento. Cada linha inclui o contador bruto, o tipo de injeção, a decisão, a tentativa e a revisão segura. `signal_us` e `reaped_us` marcam o retorno do pedido de parada e a saída observada. Subtrair `at_us` da leitura saudável imediatamente anterior à injeção de cada um deles. Exigir no máximo 250.000 µs até o sinal e 500.000 µs até a liberação. Conferir a ordem das tentativas e que outro processo continua vivo. Sem kernel em voo, não existe duração física de GPU a atribuir a esse resultado.

Os testes de PR usam vetores, relógio lógico, filas locais e processos de leitura por pipe. O ensaio de máquina é separado e exige evidência do hardware. Um kernel ou driver bloqueado terá sua própria prova de resposta, liberação e reversão antes de ser aceito.

## Etapas da carga

Quando o trabalho pede autorizações, o relatório traz uma linha para cada resposta enviada, depois das amostras.

| Campo | Significado |
| --- | --- |
| `permit` | Ordem da autorização, a partir de 1. |
| `step` | Trabalho liberado. É o nome do módulo, ou `memory` para os buffers. |
| `request_us` | Chegada do pedido ao leitor do canal. |
| `sample_us` | Início da leitura que aprovou o pedido. |
| `grant_us` | Envio da autorização. |

A carga de uma etapa vai de `grant_us` até o `request_us` da linha seguinte. A espera pelos sensores vai de `request_us` até `grant_us`. O módulo principal carrega antes da primeira linha. `reply_us` marca a leitura do recibo pelo supervisor e inclui a amostra que ele antecipou. O tempo medido na placa continua no recibo. Sem `reply_us`, a última linha identifica a etapa que não terminou. Sem nenhuma linha, o módulo principal não terminou de carregar.

Um programa com vários módulos tem até 24 leituras por etapa e 72 depois da última autorização. Um pedido que chega durante a última leitura da etapa recebe uma leitura nova, descontada da etapa seguinte. Um pedido posterior é tardio e interrompe a tentativa. Um trabalho com uma única autorização tem um só orçamento de 24 leituras.
