# ADR 0091 — Manter uma cena na GPU por várias decisões

- **Estado** — proposto em 23/12/2026 para a migração do legado. Revisão do responsável pelo código pendente.
- **Vínculos** — [motor nativo](<0090-native-gpu-engine.md>), [reprodução](<0017-determinism-replay-and-forced-paths.md>), [perspectiva](<0023-perspective-and-report-source.md>) e [limites operacionais](<../../engineering/gpu-qualification.md>).

## Contexto

Os testes de uma regra podem começar em um estado produzido no passado. Essa técnica localiza erros, mas deixa uma lacuna. Um motor pode acertar cada amostra e perder o próximo sorteio ao encadear as regras. O teste de trajetória precisa iniciar com um único estado, aplicar as entradas e comparar o resultado de cada decisão observável. Uma mudança de rota pode introduzir esperas, encerrar a cena ou exigir vários ticks.

Os módulos existentes são unidades de revisão e compilação. Uma execução isolada para cada um exigiria transferir muitas vezes o elenco, a memória e os eventos. Um kernel único reunindo todas as regras perderia o isolamento das fases, dificultaria a revisão dos módulos e impediria o supervisor de observar conclusões entre etapas de um roteiro longo.

## Decisão

Um [controlador Rust no dispositivo](<../../../kernels/src/play/mod.rs>) dirige uma sequência limitada de kernels sobre a mesma alocação. Cada bloco possui uma cena. O controlador guarda os dois espaços de montagem do estado, os fluxos e as saídas provisórias. Ele monta os argumentos, escolhe a próxima operação, confere a resposta e decide quando finalizar. Cada comando usa um registro interno com bordas próprias. O controlador apaga o espaço temporário e publica o recibo no final.

A CPU lê somente uma palavra de controle por bloco entre rodadas. O [organizador de lançamentos](<../../../crates/driver/src/device/probe/dispatch/schedule.rs>) agrupa pedidos iguais. A [lista fechada](<../../../crates/schema/src/program.rs>) restringe os módulos e a geometria. A máscara identifica as linhas ativas, inclusive quando uma cena já concluiu e outras ainda avançam. O programa, as funções e os ponteiros são internos. Nenhum deles vem dos dados do usuário.

A unidade de atomicidade semântica é o roteiro de uma cena. Uma entrada rejeitada invalida o roteiro daquele bloco. Erro de transporte, conclusão não confirmada, excesso de tempo ou de memória descartam o lote. Em todos os casos a última revisão entregue ao consumidor permanece imutável. Uma confirmação do dispositivo não grava um arquivo.

O transporte básico é privado do controlador da aplicação. O contrato de diagnóstico inclui a requisição original e pode conter segredos do mundo. A resposta de perspectiva seleciona exclusivamente as informações do observador. Uma aplicação só deve entregar os campos autorizados e precisa validar quem tem direito de pedir cada perspectiva.

## Consequências e custos

- Uma chamada admite até oito cenas com até 64 entradas cada. O teto da alocação é 16 MiB. Há uma cópia para o dispositivo, consultas curtas de controle e uma cópia do resultado completo. A residência termina ao fechar o lote.
- Cada módulo auxiliar pede uma leitura de memória nova antes de ser carregado. O trabalhador verifica a memória da placa, os símbolos, o alvo e a assinatura. A instância externa continua monitorando inclusive durante compilação e espera. A fila permite uma única execução pendente. Cada lançamento precisa cumprir os dois limites de 100 ms, medidos no host e na GPU.
- O ingresso em um processo novo e a compilação de vários módulos têm custo. Registrar separadamente tempo total, soma dos intervalos de GPU, maior intervalo e uso de recursos. Medir antes de introduzir cache de código, sessões persistentes ou fusão de kernels.
- Se o registro exceder a capacidade, o cliente pode diminuir o trecho entre confirmações. Diminuir a quantidade de personagens ou omitir causas alteraria a simulação. Esperas, sorteios forçados e respostas pendentes devem atravessar os cortes.

## Prova e limites

Os [vetores de cenas](<../../../eval/native/play.txt>) incluem trajetórias de controle misto, decisões automáticas, encerramentos, perspectiva, falha após passos válidos e estouro da área de saída. Repetir com blocos de 64, 128 e 256 threads, ordens físicas distintas e rotação de operações. Verificar o resultado integral, o espaço temporário vazio e a ausência de recursos vivos.

A [fila de qualificação](<../../../ROADMAP.md>) continua separada. As evidências da conversão não certificam persistência multianual, desempenho de formação do mundo nem entrega da API estável.
