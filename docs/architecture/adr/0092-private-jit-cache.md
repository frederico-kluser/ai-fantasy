# ADR 0092 — Reaproveitar a compilação da GPU entre lotes do mesmo cliente

- **Estado** — proposto em 23/12/2026 para a conversão do legado.
- **Vínculos** — [cena residente](<0091-resident-scene.md>), [carga a frio](<../../engineering/native-module.md>) e [supervisão](<../../engineering/native-supervision.md>).

## Contexto

O diário de duas cenas leva uma fração de segundo de trabalho na placa. Compilar novamente o PTX de cada módulo em cada processo consome a maior parte do tempo de resposta. Precisamos distinguir compilação, espera por permissão e execução. Conservar um contexto CUDA após uma falha também conservaria recursos cuja liberação precisa ser comprovada.

## Decisão

O padrão da biblioteca, os comandos de qualificação e o teste de carga de RIG continuam com o cache desligado. O usuário local pode chamar `Gpu::with_jit_cache` para reutilizar a compilação somente entre submissões desse cliente. O [cliente](<../../../crates/engine/src/runner/mod.rs>) exige uma pasta de trabalho confiável do próprio usuário, sem escrita por terceiros, no volume monitorado. Cria uma subpasta vazia com acesso `0700` e mantém um descritor aberto. Se o nome já existir, a criação falha.

O [supervisor](<../../../crates/driver/src/bin/hc-guard/simulate.rs>) só aceita a opção em `simulate`. Ele recebe o número do descritor do pai direto, verifica proprietário, modo, nome, dispositivo e identidade da pasta no Linux. A reserva inclui mais 128 MiB de disco, para o cache de 64 MiB e uma cópia de trabalho. O valor passado ao driver é uma configuração de cache, sem garantia de quota de sistema de arquivos. O monitor continua verificando espaço livre. As [variáveis de compilação da NVIDIA](https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/environment-variables.html) só mudam no ambiente do processo supervisionado. A qualificação ignora um cache herdado.

Cada lote relê e valida as imagens, cria um processo com limite próprio, abre um contexto e pede permissão para cada reserva. Na simulação, inclusive ao carregar um único módulo, a chegada de um pedido antecipa a leitura dos sensores. Quando o trabalhador responde à identificação da placa ou termina a transferência, o leitor de respostas também acorda o monitor. A notificação de uma posição pode ser agrupada ou perdida sem mudar a resposta. Só os canais de dados entregam o perfil e o recibo. Recebê-los antecipa a leitura obrigatória antes de ativar ou liberar a carga. As sondas de qualificação conservam a cadência original. A espera pelo pedido termina no próximo instante de amostragem ou antes, em até 100 ms nominais. Só uma leitura nova e aprovada permite responder. O supervisor consulta a resposta uma última vez após a leitura final aprovada, sem esperar outra amostra. O pedido de uma nova etapa passa pela mesma consulta. Se já chegou, recebe uma leitura nova, descontada da etapa seguinte. Se não chegou, a tentativa termina. Uma leitura ausente ou reprovada interrompe a execução mesmo quando a resposta já chegou. O número máximo de leituras por etapa, o histórico de pressão, a interrupção por falha e a confirmação de liberação continuam obrigatórios.

## Consequências

O [cache](<../../../crates/driver/src/cache.rs>) armazena código de máquina gerado pelo driver. Nenhuma decisão, entrada ou memória de personagem é gravada ali pela biblioteca. Um novo cliente começa com outra pasta. O encerramento normal tenta remover apenas a pasta de identidade confirmada. Se o processo morrer abruptamente, o sistema de arquivos recusar a remoção ou a identidade mudar, podem restar arquivos. Não há varredura de pastas antigas. O usuário controla o diretório pai e os demais processos da conta. Evitar uso concorrente ou alteração externa dessa pasta.

O custo de criar processo, medir a capacidade, validar as imagens e transferir o diário continua presente. O [ensaio](<../../../crates/engine/examples/check_cache.rs>) compara uma chamada fria, a primeira compilação privada e cinco chamadas seguintes sobre as mesmas entradas. A igualdade integral dos diários, a limpeza local e o tempo por fase devem ser verificados separadamente. A [medição local](<../../engineering/native-migration.md#compilação-privada-entre-lotes>) não qualifica por si só o desempenho do mundo ou de outra placa.
