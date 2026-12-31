# Interromper a publicação sob pressão de memória

[VRM-07](<../planning/prompts/VRM-07.md>) · [Publicação HCPR](<native-publication.md>) · [Limites](<gpu-qualification.md#recuo-e-recuperação>) · [Metal](<native-metal.md>)

## Plano e resultados esperados

O ensaio envia a mesma série de 64 comandos da VRM-05 em grupos de 64, 128 e 256 threads. Um único comando pode estar em voo. O processo pai conserva a identidade da última página confirmada. A confirmação de 39 muda a raiz de 0 para 1 e a revisão de 1 para 2. A partir de 43, o dispositivo prepara a página 2 para a revisão 3. Só a confirmação de 48 permite observá-la.

| Ensaio | Entrada controlada | Comandos enviados / confirmados | Última raiz e revisão | Condição de término |
| --- | --- | ---: | --- | --- |
| T1, caso 1 | Margem do dispositivo de 2 GiB menos um byte após 46 | 46 / 46 | 1 e 2 | Recusar 47 e observar saída do executor. |
| T2, caso 2 | Reter a resposta do evento 47 no adaptador | 47 / 46 | 1 e 2 | Observar o bloqueio, encerrar só o executor isolado e conferir seu estado de saída. |
| T3, caso 3 | RAM projetada a 10 GiB, um byte acima, um abaixo e um acima após 47 | 47 / 47 | 1 e 2 | As quatro leituras impedem 48. A primeira fixa o instante da parada. |
| Controle, caso 0 | Nova chamada com admissão completa | 64 / 64 | 2 e 3 | Conferir todos os comandos e as duas publicações no processo novo. |

Os valores injetados reduzem o orçamento visível ao supervisor. Os sensores reais continuam ativos. O M1 usa a margem de memória unificada dentro do limite recomendado pelo Metal. Nenhum ensaio ocupa a memória de outro processo para produzir o alerta.

## Quem confirma a revisão

O [supervisor comum](<../../crates/memory/src/pressure.rs>) numera os pedidos a partir de 1 e exige uma confirmação antes do próximo. A autorização de um envio nunca avança a revisão. O executor confere o resultado do dispositivo e o pai valida novamente as 64 palavras do evento com o [vetor independente](<../../crates/memory/src/publication.rs>). Só depois aceita o número da página e a revisão lida nela. Uma resposta fora de ordem, um erro de leitura, um quadro alterado ou uma amostra inválida interrompe a tentativa. A candidata morre com a sessão.

O diagnóstico identifica a revisão recuperável, o último evento confirmado e o trabalho perdido. A sonda não grava um mundo em disco. No controle, a chamada explícita parte do mesmo estado inicial para comparar a série inteira. A retomada de um arquivo persistente fica nas fichas de salvamento.

O [processo pai Metal](<../../crates/driver/src/device/metal/supervisor/pressure.rs>) usa um canal local com prazo de leitura. Verifica a identidade do filho, o estado da máquina e a memória do grupo enquanto aguarda uma resposta. Cada permissão de publicação corresponde a uma chamada de `commit`. Em T1 e T3, o filho recebe uma recusa antes desse ponto, libera os recursos e confirma a parada. Um encerramento sem a confirmação é uma falha. Em T2, o adaptador envia apenas o marcador de retenção após terminar o comando localmente. O pai exige silêncio no canal e observa a morte do filho por sinal. A GPU não recebe uma ordem de reinicialização.

## Como ler a cronologia

Os tempos em microssegundos pertencem ao supervisor daquela tentativa. Ficam fora do estado do mundo. Compare diferenças dentro da mesma linha.

| Campo | Significado |
| --- | --- |
| `sent`, `confirmed`, `pending` | Última autorização, último evento verificado e comandos sem confirmação no pai. |
| `root`, `revision` | Página e revisão da última confirmação reconhecida. |
| `grant_us`, `ack_us` | Última autorização e última confirmação. Em T2, referem-se aos eventos 47 e 46 respectivamente. |
| `max_us` | Maior intervalo observado entre uma autorização e a confirmação correspondente. |
| `stop_us`, `exit_us` | Pedido de parada e observação de término. A diferença mede a demora após o pedido. |
| `killed` | Indica o encerramento forçado confirmado pelo pai. |

Um comando tem limite de 100 ms e a saída após o pedido tem limite de 500 ms. O ensaio de travamento retém o reconhecimento no canal entre processos. O tempo de saída é o do processo observado. A liberação de toda a memória pelo driver exige medição específica na placa de referência.

## Reproduzir

No Mac com o [perfil instalado](<native-metal.md#execução-local>), execute `bash kernels/metal/check.sh`. Procure quatro linhas `Metal pressure` para cada largura. A última em cada grupo deve conter a revisão 3. Os 64 eventos dessa chamada devem coincidir com a prova de publicação anterior.

Para os testes independentes do dispositivo, use os comandos abaixo na raiz.

```bash
cargo test --frozen -p hermeneutic-memory --test pressure
cargo test --frozen -p hermeneutic-driver pressure
cargo test --frozen -p hermeneutic-driver publication
```

O [supervisor CUDA](<../../crates/driver/src/device/pressure/parent.rs>) mantém um leitor separado para que uma mensagem parcial não bloqueie a amostragem. O [executor](<../../crates/driver/src/device/pressure/wire.rs>) valida o cabeçalho `HCG7`, o resumo do módulo e a geometria. A reserva tem uma permissão própria. Cada evento exige uma permissão numerada e uma resposta de 256 bytes. A leitura de uma resposta parcial, a perda de uma confirmação e a ausência do fim do canal são erros. A série íntegra conserva o recibo de publicação. Uma interrupção entrega somente o diagnóstico do corte.

Na RTX, seguir a [preparação da placa](<native-memory.md#reproduzir-na-placa>) com o módulo revisado e o executável da mesma revisão. Em cada largura executar separadamente `"$guard" pressure "$proof/a" "$block" "$case"` para os casos 1, 2, 3 e 0, nessa ordem. Conservar também as leituras de memória antes e depois da carga. A forma `memory DIR 1 BLOCO --publication` usa o mesmo supervisor para o controle íntegro. Anexar as recusas e encerrar a sequência se algum resultado diferir do esperado.

Para a prova funcional, reproduzir a [preparação do simulador](<native-capacity.md#reproduzir>) até o sexto ensaio. Na mesma cópia descartável de compilação, aplicar o [adaptador de teste](<../evaluation/2026-12-30-vrm-07-harness.txt>) e construir o executável adicional.

```bash
git apply --check docs/evaluation/2026-12-30-vrm-07-harness.txt
git apply docs/evaluation/2026-12-30-vrm-07-harness.txt
cargo test --frozen -p hermeneutic-driver --bin hc-pressure
cargo build --frozen -p hermeneutic-driver --bin hc-pressure
```

A execução no simulador isolado usa o perfil de VRM-06, sem rede, com os executáveis e a árvore somente para leitura. Ajustar o prefixo de montagem para essa cópia. O adaptador testa a comunicação e os cortes da publicação. A telemetria física do perfil CUDA permanece para a sessão na RTX.

```bash
set -eu
export VGPU_GPU=nvidia/rtx4080 VGPU_VRAM_MB=8188 VGPU_SASS=0
bin=/trial/target/debug/hc-pressure
modules=/trial/kernels/probe/reviewed
for block in 64 128 256; do
  for trial in 1 2 3 0; do
    timeout 60 "$bin" "$modules" "$block" "$trial"
  done
done
```

Os controles negativos alteram uma cópia do relatório depois de conferir a tentativa inteira. Em 64 threads, repetir cada caso com uma opção por vez. Exigir código 1 e o nome da opção recusada. Uma falha anterior à alteração invalida o ensaio.

| Casos | Opções | Alteração isolada |
| --- | --- | --- |
| Todos | `--lost`, `--extra`, `--corrupt`, `--slow` | Omitir confirmação, inventar envio, alterar raiz ou exceder o tempo de comando. |
| 1, 2, 3 | `--late` | Atribuir ao processo saída um microssegundo além do prazo. |
| 2 | `--invented`, `--alive` | Inventar a confirmação 47 ou omitir o encerramento forçado. |
| 3 | `--reopened` | Conservar só a primeira recusa. |

## Matriz de quitação de VRM-07 no M1

Executar a [receita de capacidade](<native-capacity.md#matriz-de-quitação-de-vrm-06-no-m1>) com o registro de publicação ativo. A passagem supervisionada já inclui as quatro sessões de pressão em cada largura. Preservar as três recusas, as medições antes de cada confirmação e a chamada de controle em processo novo.

- T1 · Conferir no host a trava permanente. Nos três blocos reduzir a margem informada após 46, recusar o envio 47 e conservar a raiz 1, revisão 2.
- T2 · Confirmar no host a saída do processo isolado. Reter a resposta 47 no adaptador de cada bloco. Confrontar a amostra local do passo com a última confirmação no pai. Exigir o encerramento do filho e separar esse instante da liberação de memória pelo driver.
- T3 · Conferir no host o efeito das quatro leituras. Em cada bloco recusar o envio 48 também depois da recuperação de margem. Admitir outra chamada explícita com 64 confirmações e revisão final 3.

Cada T inclui um caso de host e três casos no M1. Na cronologia distinguir concessão, confirmação, pedido de parada e observação da saída. Limitar a 100 ms o intervalo por comando e a 500 ms o intervalo da parada à saída. Confrontar as doze sessões com a [conferência anterior](<../evaluation/2026-12-30-vrm-07-sim.md>) pelos campos lógicos. Os tempos físicos são específicos da execução.

Repetir os controles 1 a 89 da fila, os 14 controles de host das interrupções e as 22 alterações da tabela acima. Aplicar cada alteração separadamente à cópia integral do relatório observado na largura 64, depois de validá-lo com `Report::verify`. Exigir que a alteração seja recusada pelo mesmo verificador. Encerrar com a fábrica nula. A sessão de controle após cada grupo precisa reproduzir as 64 respostas de publicação sem reaproveitar o processo interrompido.
