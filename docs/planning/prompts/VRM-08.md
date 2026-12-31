# VRM-08 — Auditar memória e sincronização do dispositivo

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 016 de 136.
- **Pré-requisito** — [VRM-07](<VRM-07.md>) integrada e comprovada.
- **Branch** — `test/vrm-08-qualify-memory-safety`.
- **Título do PR** — `test(vrm): qualify memory safety`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Kernels de sonda, entradas negativas isoladas e conjunto correto equivalente.
- **Entrega** — Laudos separados por ferramenta, mapa de escritores globais e balanço de alocações do host.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Executar as sondas pequenas com as quatro ferramentas do Compute Sanitizer em rodadas separadas. Acrescentar sentinelas por coluna, detecção de escritas concorrentes globais por proprietário e contagem de recursos do host. Registrar as limitações de cada ferramenta.

## Testes obrigatórios

1. Usar cópias negativas descartáveis para detectar acesso fora da faixa e leitura sem inicialização.
2. Exercitar barreira e memória compartilhada com bloco parcial e validar a detecção de erro induzido.
3. Repetir a suíte correta em duas formas de bloco e comparar saídas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Cada controle negativo aciona o detector previsto. A suíte correta registra zero erro, perigo de corrida ou leitura não inicializada.
- [x] Zero recursos vazados e todas as escritas globais atribuídas a uma única redução ou proprietário válido.
- [x] As verificações negativas estão isoladas do pacote distribuível e os erros induzidos nunca contam como sucesso da carga original.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-08-gpu.md>) · [PR 209](https://github.com/frederico-kluser/ai-fantasy/pull/209)

Arquivar versões, comandos, códigos de saída e relatórios completos. Falta de ferramenta ou de cobertura bloqueia a qualificação.

**Bloqueio.** Qualquer pendência em `VRM-08` impede [DET-01](<DET-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.

Essa é a sequência do acervo. No [DAG ativo](<../../../ROADMAP.md#dag>) a dependência de VRM-08 se aplica a RIT-01 e seus descendentes.

## O que já foi feito

Em 30/12/2026, a revisão c379061 liberou VRM-08 após sete conferências. Plano anterior à execução dos testes.

1. T1 usa 0, 1, 31, 32, 33, capacidade e excesso de uma linha. Conferir as fronteiras das colunas, a propriedade de cada saída e o balanço dos recursos do host. Em cópias de teste isoladas, os controles de faixa e inicialização devem acionar respectivamente memcheck e initcheck. A entrada íntegra não pode produzir diagnóstico.
2. T2 identifica dono ausente, repetido, estrangeiro ou concorrente, inclusive na última linha de bloco parcial. O teste isolado na placa deve distinguir conflito de memória compartilhada em racecheck e sincronização inválida em synccheck. Não induzir espera infinita nem executar kernels negativos no motor distribuído.
3. T3 usa a sequência íntegra de publicação de 64 comandos e os ensaios de memória em blocos de 64, 128 e 256. Verificar guardas e marcas de propriedade, comparar as saídas lógicas e recusar relatório incompleto. Exigir em cada detector a prova do seu próprio controle negativo antes de aceitar qualquer relatório limpo.

Na revisão local `fee909c`, o [inventário e registro das tentativas](<../../evaluation/2026-12-30-vrm-08-status.md>) documenta a falta de Compute Sanitizer e de uma GPU NVIDIA acessível. Passaram 15 ensaios de escritores e sentinelas, 12 de recursos do host, um teste do estado de validação do pipeline e dez do comparador. O M1 confirmou 66 pipelines instrumentados nas três larguras. A execução comum e a instrumentada concordaram com a referência. A desativação intencional da camada gerou a recusa prevista.

Na revisão `5605d49`, a [coleta no M1](<../../evaluation/2026-12-30-vrm-08-status.md>) verificou cinco pares de controles no último grupo parcial em blocos de 64, 128 e 256. O rastreador conferiu 12.351 escritas HCVM. As três injeções de duplicação foram detectadas em todas as linhas do índice.

Em 31/12/2026 o [recibo](<../../evaluation/2026-12-31-vrm-08-gpu.md>) concluiu a auditoria no perfil Metal do Apple M1 após a quitação de VRM-04 a VRM-07. O [protocolo por plataforma](<../../engineering/multiplatform-qualification.md>) aceita os diagnósticos próprios deste perfil.

## O que falta

A confirmação da fila na revisão integrada cabe a `cargo xtask roadmap next`. Para uma medição adicional em CUDA, usar a [receita da NVIDIA](<../../evaluation/2026-12-30-vrm-08-status.md#retomar-na-nvidia>). A comparação entre plataformas permanece em POR-01.
